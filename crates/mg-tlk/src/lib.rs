//! TLK V3.0 talk tables: `dialog.tlk` (and `dialogf.tlk`, the feminine
//! variants some languages ship) and modules' custom talk tables.
//!
//! [`Tlk`] holds every entry (text as bytes in the language's codepage) and
//! writes the layout the game ships: header, entry table, strings in entry
//! order.

pub mod csv;
pub mod diff;
pub mod json;

use mg_core::bin::{BinError, CopyBudget, Reader, WriteLe, slice};
use mg_core::{Language, ResRef, StrRef};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TlkError {
    #[error("not a TLK V3.0 file")]
    NotTlk,
    #[error("truncated or corrupt TLK: {0}")]
    Bin(#[from] BinError),
    #[error("the table is larger than 4 GiB")]
    TooLarge,
}

/// Entry flag: the entry has text.
pub const FLAG_TEXT: u32 = 0x1;
/// Entry flag: the entry has a sound resref.
pub const FLAG_SOUND: u32 = 0x2;
/// Entry flag: the entry has a sound length.
pub const FLAG_SOUND_LENGTH: u32 = 0x4;

/// One talk-table row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TlkEntry {
    pub flags: u32,
    pub text: Vec<u8>,
    /// Up to 16 bytes; kept raw because shipped tables contain junk here:
    /// the field without the NULs at its end, bytes after a NUL within
    /// it too (the sound's name is [`TlkEntry::sound_name`]).
    pub sound: Vec<u8>,
    /// Unused by the game; kept for round trips.
    pub volume_variance: u32,
    /// Unused by the game; kept for round trips.
    pub pitch_variance: u32,
    pub sound_length: f32,
}

impl TlkEntry {
    /// The sound's name as the game reads it: the field up to its first
    /// NUL.
    pub fn sound_name(&self) -> &[u8] {
        mg_core::bin::before_nul(&self.sound)
    }

    /// An entry with text only.
    pub fn text(text: impl Into<Vec<u8>>) -> TlkEntry {
        TlkEntry { flags: FLAG_TEXT, text: text.into(), ..Default::default() }
    }

    /// The sound resref, if the entry has a valid one.
    pub fn sound_resref(&self) -> Option<ResRef> {
        let name = self.sound_name();
        if self.flags & FLAG_SOUND == 0 || name.is_empty() {
            return None;
        }
        ResRef::from_bytes(name).ok()
    }
}

/// A talk table.
#[derive(Debug, Clone, PartialEq)]
pub struct Tlk {
    pub language: Language,
    pub entries: Vec<TlkEntry>,
}

impl Tlk {
    pub fn new(language: Language) -> Tlk {
        Tlk { language, entries: Vec::new() }
    }

    fn header(data: &[u8]) -> Result<(Reader<'_>, Language, usize, usize), TlkError> {
        let mut r = Reader::new(data);
        if r.bytes(8)? != b"TLK V3.0" {
            return Err(TlkError::NotTlk);
        }
        let language = Language(r.u32()?);
        let count = r.u32_usize()?;
        let strings_offset = r.u32_usize()?;
        slice(data, 20, count.saturating_mul(40))?;
        Ok((r, language, count, strings_offset))
    }

    /// Bytes in the entries and their contents, before allocating either.
    /// A text named by several entries counts once for each copy.
    pub fn read_size(data: &[u8]) -> Result<usize, TlkError> {
        let (mut r, _, count, strings_offset) = Self::header(data)?;
        let mut bytes = size_of::<TlkEntry>().saturating_mul(count);
        for _ in 0..count {
            r.bytes(4)?; // flags
            bytes = bytes.saturating_add(r.fixed_bytes(16)?.len());
            r.bytes(8)?; // volume and pitch
            let offset = r.u32_usize()?;
            let size = r.u32_usize()?;
            if size > 0 {
                slice(data, strings_offset.saturating_add(offset), size)?;
                bytes = bytes.saturating_add(size);
            }
            r.bytes(4)?; // sound length
        }
        Ok(bytes)
    }

    pub fn read(data: &[u8]) -> Result<Tlk, TlkError> {
        let (mut r, language, count, strings_offset) = Self::header(data)?;
        // Entries may all point at the same (large) text.
        let mut budget = CopyBudget::for_input(data.len());
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            let flags = r.u32()?;
            let sound = r.fixed_bytes(16)?.to_vec();
            let volume_variance = r.u32()?;
            let pitch_variance = r.u32()?;
            let offset = r.u32_usize()?;
            let size = r.u32_usize()?;
            let sound_length = r.f32()?;
            // The game reads text only when the flag is set; some shipped
            // entries have stale offsets otherwise.
            let text = if size > 0 {
                let text = slice(data, strings_offset.saturating_add(offset), size)?;
                budget.charge(size)?;
                text.to_vec()
            } else {
                Vec::new()
            };
            entries.push(TlkEntry {
                flags,
                text,
                sound,
                volume_variance,
                pitch_variance,
                sound_length,
            });
        }
        Ok(Tlk { language, entries })
    }

    /// The entry for a row (ignores the custom-table flag bit; see
    /// [`StrRef::index`]).
    pub fn get(&self, strref: StrRef) -> Option<&TlkEntry> {
        if strref.is_none() {
            return None;
        }
        self.entries.get(strref.index() as usize)
    }

    /// The text of a row, decoded with the table's codepage. Empty when the
    /// row has no text.
    pub fn text(&self, strref: StrRef) -> Option<String> {
        let e = self.get(strref)?;
        (e.flags & FLAG_TEXT != 0).then(|| self.language.codepage().decode(&e.text).into_owned())
    }

    /// [`text`](Self::text) where `game` is the game's codepage: a module's
    /// own table (`encoding.2da`) reads the talk tables too.
    pub fn text_in(&self, strref: StrRef, game: mg_core::Codepage) -> Option<String> {
        let e = self.get(strref)?;
        let codepage = game.for_language(self.language);
        (e.flags & FLAG_TEXT != 0).then(|| codepage.decode(&e.text).into_owned())
    }

    /// Serializes: header, entry table, then the strings in entry order.
    pub fn to_bytes(&self) -> Result<Vec<u8>, TlkError> {
        self.write(false)
    }

    /// [`to_bytes`](Self::to_bytes) as neverwinter.nim's `nwn_tlk` (and so
    /// nasher) writes the table: an entry with no text but flags (a
    /// sound) points where the next text would start, not at 0. The game
    /// never reads it.
    pub fn to_bytes_as_nwn_tlk(&self) -> Result<Vec<u8>, TlkError> {
        self.write(true)
    }

    /// Size of the file [`Self::to_bytes`] would write.
    pub fn write_size(&self) -> Result<usize, TlkError> {
        let header = 20usize.saturating_add(self.entries.len().saturating_mul(40));
        let total = self.entries.iter().fold(header, |n, e| n.saturating_add(e.text.len()));
        if u32::try_from(total).is_err() {
            return Err(TlkError::TooLarge);
        }
        Ok(total)
    }

    fn write(&self, nwn_tlk: bool) -> Result<Vec<u8>, TlkError> {
        let total = self.write_size()?;
        let n = self.entries.len();
        let strings_offset = 20 + n * 40;
        let mut out = Vec::with_capacity(total);
        out.put_bytes(b"TLK V3.0");
        out.put_u32(self.language.0);
        out.put_u32_usize(n);
        out.put_u32_usize(strings_offset);
        let mut offset = 0usize;
        for e in &self.entries {
            out.put_u32(e.flags);
            out.put_fixed(&e.sound[..e.sound.len().min(16)], 16);
            out.put_u32(e.volume_variance);
            out.put_u32(e.pitch_variance);
            // Shipped tables disagree on what empty entries point at (0 or the
            // running offset); the game never reads it.
            let points = !e.text.is_empty() || (nwn_tlk && e.flags != 0);
            out.put_u32_usize(if points { offset } else { 0 });
            out.put_u32_usize(e.text.len());
            out.put_f32(e.sound_length);
            offset += e.text.len();
        }
        for e in &self.entries {
            out.put_bytes(&e.text);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sound field with bytes after a NUL (`ab\0cd`, a tool that
    /// didn't clear its buffer) is written back byte for byte, and its
    /// JSON has the NUL, as `nwn_tlk`'s has; the sound's name is `ab`.
    #[test]
    fn a_sound_s_bytes_after_a_nul_are_kept() {
        let mut t = Tlk::new(Language::ENGLISH);
        t.entries.push(TlkEntry {
            flags: FLAG_TEXT | FLAG_SOUND,
            text: b"x".to_vec(),
            sound: b"vs_hello".to_vec(),
            ..Default::default()
        });
        let mut bytes = t.to_bytes().unwrap();
        bytes[24..40].copy_from_slice(b"ab\0cd\0\0\0\0\0\0\0\0\0\0\0");
        let read = Tlk::read(&bytes).unwrap();
        assert_eq!(Tlk::read_size(&bytes).unwrap(), size_of::<TlkEntry>() + 5 + 1);
        assert_eq!(read.write_size().unwrap(), bytes.len());
        for end in 0..bytes.len() {
            assert!(Tlk::read_size(&bytes[..end]).is_err());
        }
        let mut bad = bytes.clone();
        bad[52..56].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Tlk::read_size(&bad).unwrap_err(), Tlk::read(&bad).unwrap_err());
        assert_eq!(
            (&read.entries[0].sound[..], read.entries[0].sound_name()),
            (&b"ab\0cd"[..], &b"ab"[..])
        );
        assert_eq!(read.entries[0].sound_resref().as_ref().and_then(ResRef::as_str), Some("ab"));
        let mut muted = read.entries[0].clone();
        muted.sound[0] = 0;
        assert_eq!(muted.sound_resref(), None);
        muted.sound[0] = b'a';
        muted.flags = 0;
        assert_eq!(muted.sound_resref(), None);
        assert_eq!(read.to_bytes().unwrap(), bytes);
        let json = json::to_json(&read, json::JsonStyle::default());
        assert!(String::from_utf8(json.clone()).unwrap().contains(r#""sound":"ab\u0000cd""#));
        let back = json::from_json(&json, mg_core::Codepage::WINDOWS_1252).unwrap();
        assert_eq!(back.entries[0].sound, read.entries[0].sound);
    }

    #[test]
    fn round_trip() {
        let mut t = Tlk::new(Language::POLISH);
        t.entries.push(TlkEntry::text("Bad Strref"));
        t.entries.push(TlkEntry::default());
        t.entries.push(TlkEntry {
            flags: FLAG_TEXT | FLAG_SOUND | FLAG_SOUND_LENGTH,
            text: vec![0xa3, b'o', b'd', 0x9f],
            sound: b"vs_hello".to_vec(),
            sound_length: 1.5,
            ..Default::default()
        });
        let bytes = t.to_bytes().unwrap();
        let back = Tlk::read(&bytes).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.text(StrRef(2)).as_deref(), Some("Łodź"));
        assert_eq!(back.text(StrRef::custom(0)).as_deref(), Some("Bad Strref"));
        assert_eq!(back.text(StrRef(1)), None);
        assert_eq!(back.get(StrRef(2)).unwrap().sound_resref().unwrap().as_str(), Some("vs_hello"));
        assert!(back.get(StrRef::NONE).is_none());
    }

    #[test]
    fn truncated_input_is_an_error_not_a_panic() {
        let mut t = Tlk::new(Language::ENGLISH);
        t.entries.push(TlkEntry::text("abc"));
        let bytes = t.to_bytes().unwrap();
        for len in 0..bytes.len() {
            assert!(Tlk::read(&bytes[..len]).is_err());
        }
    }

    /// Entries that all point at one large text would copy it once each:
    /// a table of 1 MiB asking for 200 MiB stops at the copy budget.
    #[test]
    fn entries_sharing_one_large_text_hit_the_copy_limit() {
        let table = |entries: usize| {
            let big = 1usize << 20;
            let mut t = Tlk::new(Language::ENGLISH);
            t.entries.push(TlkEntry::text(vec![b'x'; big]));
            t.entries.extend((1..entries).map(|_| TlkEntry::text("")));
            let mut bytes = t.to_bytes().unwrap();
            for i in 1..entries {
                let size_at = 20 + i * 40 + 32;
                bytes[size_at..size_at + 4].copy_from_slice(&(big as u32).to_le_bytes());
            }
            bytes
        };
        let t = Tlk::read(&table(3)).unwrap();
        assert_eq!(t.entries[2].text.len(), 1 << 20);
        let err = Tlk::read(&table(200)).unwrap_err();
        assert!(matches!(err, TlkError::Bin(BinError::CopyLimit { .. })), "{err}");
    }
}
