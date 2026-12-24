use std::io;
use std::os::raw::*;
use std::path::{Path, PathBuf};
use std::str::Utf8Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use percent_encoding::percent_decode;
use x11rb::protocol::xproto::{self, ConnectionExt};

use super::atoms::AtomName::None as DndNone;
use super::atoms::*;
use super::{util, CookieResultExt, X11Error, XConnection};

#[derive(Debug, Clone, Copy)]
pub enum DndState {
    Accepted,
    Rejected,
}

#[derive(Debug)]
pub enum DndDataParseError {
    EmptyData,
    InvalidUtf8(#[allow(dead_code)] Utf8Error),
    HostnameSpecified(#[allow(dead_code)] String),
    UnexpectedProtocol(#[allow(dead_code)] String),
    UnresolvablePath(#[allow(dead_code)] io::Error),
}

impl From<Utf8Error> for DndDataParseError {
    fn from(e: Utf8Error) -> Self {
        DndDataParseError::InvalidUtf8(e)
    }
}

impl From<io::Error> for DndDataParseError {
    fn from(e: io::Error) -> Self {
        DndDataParseError::UnresolvablePath(e)
    }
}

// A canceled selection can arrive during another drag. Timestamps can be
// identical (even CurrentTime), and the reply data lives on the window.
// Do not reuse the property until its SelectionNotify arrives.
#[derive(Debug, Default)]
pub(super) struct FileRequests(Vec<(xproto::Atom, Option<xproto::Timestamp>)>);

impl FileRequests {
    fn reserve(&mut self, conn: &XConnection, time: xproto::Timestamp) -> Option<xproto::Atom> {
        if let Some((property, stamp)) = self.0.iter_mut().find(|(_, t)| t.is_none()) {
            *stamp = Some(time);
            return Some(*property);
        }

        // Keep the usual property for the first request. Allocate another
        // only on overlap. Bound server atoms even if sources never reply.
        let property = match self.0.len() {
            0 => conn.atoms()[XdndSelection],
            n @ 1..=31 => {
                conn.xcb_connection()
                    .intern_atom(false, format!("_WINIT_XDND_{n}").as_bytes())
                    .ok()?
                    .reply()
                    .ok()?
                    .atom
            }
            _ => return None,
        };
        self.0.push((property, Some(time)));
        Some(property)
    }

    // None means this event is unrelated. Only a known property can
    // be read or deleted. An unsuccessful conversion has property None.
    pub(super) fn received(
        &mut self,
        property: xproto::Atom,
        time: xproto::Timestamp,
        current: Option<xproto::Atom>,
    ) -> Option<bool> {
        if property == 0 && self.0.iter().filter(|(_, t)| *t == Some(time)).count() > 1 {
            // Cannot tell which request failed. Do not reuse either slot
            // until its reply arrives with an unambiguous property.
            return Some(self.0.iter().any(|&(p, t)| Some(p) == current && t == Some(time)));
        }
        let (p, stamp) = self
            .0
            .iter_mut()
            .find(|(p, t)| *t == Some(time) && (property == 0 || property == *p))?;
        *stamp = None;
        Some(Some(*p) == current)
    }
}

#[test]
fn only_the_current_file_list_matches_when_a_canceled_drag_has_the_same_time() {
    let mut requests = FileRequests(vec![(5, Some(0)), (9, Some(0))]);
    assert_eq!(requests.received(11, 0, Some(9)), None);
    assert_eq!(requests.received(9, 80, Some(9)), None);
    assert_eq!(requests.received(5, 0, Some(9)), Some(false));
    assert_eq!(requests.received(9, 0, Some(9)), Some(true));
    assert_eq!(requests.received(9, 0, Some(9)), None);
    let mut ambiguous = FileRequests(vec![(5, Some(0)), (9, Some(0))]);
    assert_eq!(ambiguous.received(0, 0, Some(9)), Some(true)); // no files
    assert_eq!(ambiguous.received(5, 0, None), Some(false));
    assert_eq!(ambiguous.received(9, 0, None), Some(false));
}

pub struct Dnd {
    xconn: Arc<XConnection>,
    // Populated by XdndEnter event handler
    pub version: Option<c_long>,
    pub type_list: Option<Vec<xproto::Atom>>,
    pub windows: Option<(xproto::Window, xproto::Window)>, // source, destination
    recheck: Option<Instant>,
    // XdndDrop can precede the reply to our one selection request.
    pub requested: Option<xproto::Atom>,
    pub dropped: bool,
    pub paths: Option<Vec<PathBuf>>,
}

impl Dnd {
    pub fn new(xconn: Arc<XConnection>) -> Result<Self, X11Error> {
        Ok(Dnd {
            xconn,
            version: None,
            type_list: None,
            windows: None,
            recheck: None,
            requested: None,
            dropped: false,
            paths: None,
        })
    }

    pub fn reset(&mut self) {
        self.version = None;
        self.type_list = None;
        self.windows = None;
        self.recheck = None;
        self.requested = None;
        self.dropped = false;
        self.paths = None;
    }

    // The source can be waiting for our status while the next message is
    // already in the shared X queue, with nothing left to wake the socket.
    // Check the queue once more after this exchange, even in an idle window.
    pub(super) fn expect_message(&mut self) {
        self.recheck = Some(Instant::now() + Duration::from_millis(75));
    }

    pub(super) fn check_in(&self, now: Instant) -> Option<Duration> {
        self.recheck?.checked_duration_since(now)
    }

    pub unsafe fn send_status(
        &self,
        this_window: xproto::Window,
        target_window: xproto::Window,
        state: DndState,
    ) -> Result<(), X11Error> {
        let atoms = self.xconn.atoms();
        let (accepted, action) = match state {
            // Bit 1 asks the source to keep sending positions within the window.
            DndState::Accepted => (3, atoms[XdndActionPrivate]),
            DndState::Rejected => (0, atoms[DndNone]),
        };
        self.xconn
            .send_client_msg(target_window, target_window, atoms[XdndStatus] as _, None, [
                this_window,
                accepted,
                0,
                0,
                action as _,
            ])?
            .ignore_error();

        Ok(())
    }

    pub unsafe fn send_finished(
        &self,
        this_window: xproto::Window,
        target_window: xproto::Window,
        state: DndState,
    ) -> Result<(), X11Error> {
        let atoms = self.xconn.atoms();
        let (accepted, action) = match state {
            DndState::Accepted => (1, atoms[XdndActionPrivate]),
            DndState::Rejected => (0, atoms[DndNone]),
        };
        self.xconn
            .send_client_msg(target_window, target_window, atoms[XdndFinished] as _, None, [
                this_window,
                accepted,
                action as _,
                0,
                0,
            ])?
            .ignore_error();

        Ok(())
    }

    pub unsafe fn get_type_list(
        &self,
        source_window: xproto::Window,
    ) -> Result<Vec<xproto::Atom>, util::GetPropertyError> {
        let atoms = self.xconn.atoms();
        self.xconn.get_property(
            source_window,
            atoms[XdndTypeList],
            xproto::Atom::from(xproto::AtomEnum::ATOM),
        )
    }

    pub(super) fn convert_selection(
        &self,
        window: xproto::Window,
        time: xproto::Timestamp,
        requests: &mut FileRequests,
    ) -> Option<xproto::Atom> {
        let atoms = self.xconn.atoms();
        let property = requests.reserve(&self.xconn, time)?;
        self.xconn
            .xcb_connection()
            .convert_selection(window, atoms[XdndSelection], atoms[TextUriList], property, time)
            .expect_then_ignore_error("Failed to send XdndSelection event");
        Some(property)
    }

    pub(super) fn read_data(
        &self,
        window: xproto::Window,
        property: xproto::Atom,
    ) -> Option<Vec<c_uchar>> {
        self.xconn.get_property(window, property, self.xconn.atoms()[TextUriList]).ok()
    }

    pub fn parse_data(&self, data: &mut [c_uchar]) -> Result<Vec<PathBuf>, DndDataParseError> {
        if !data.is_empty() {
            let mut path_list = Vec::new();
            let decoded = percent_decode(data).decode_utf8()?.into_owned();
            for uri in decoded.split("\r\n").filter(|u| !u.is_empty()) {
                // The format is specified as protocol://host/path
                // However, it's typically simply protocol:///path
                let path_str = if uri.starts_with("file://") {
                    let path_str = uri.replace("file://", "");
                    if !path_str.starts_with('/') {
                        // A hostname is specified
                        // Supporting this case is beyond the scope of my mental health
                        return Err(DndDataParseError::HostnameSpecified(path_str));
                    }
                    path_str
                } else {
                    // Only the file protocol is supported
                    return Err(DndDataParseError::UnexpectedProtocol(uri.to_owned()));
                };

                let path = Path::new(&path_str).canonicalize()?;
                path_list.push(path);
            }
            Ok(path_list)
        } else {
            Err(DndDataParseError::EmptyData)
        }
    }
}
