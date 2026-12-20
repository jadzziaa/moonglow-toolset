//! The images of one source of textures that several names read: MTRs that
//! name one `texture0`, and that image's own name. Each is read and
//! uploaded once while a texture of it is kept ([`Pictures`]), by the frame
//! and the threads that read textures apart alike.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use super::{Picture, Role};

/// What an image on the GPU is known by: all that decides its texels and
/// what is said of them beside the source, whose own table this is in.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct PictureKey {
    /// What the source reads ([`crate::Assets::image_name`]).
    image: String,
    /// Read for a picture, which alone may be compressed
    /// ([`Role::compressed`]): a map of the same image is kept as stored.
    picture: bool,
    /// How the device had textures uploaded ([`crate::Gpu::texture_limit`],
    /// [`crate::Gpu::compresses_read_textures`]): either may be changed
    /// while textures are kept.
    limit: Option<u32>,
    compresses: bool,
}

impl PictureKey {
    pub(super) fn new(gpu: &crate::Gpu, image: String, role: Role) -> PictureKey {
        PictureKey {
            image,
            picture: role == Role::Picture,
            limit: gpu.texture_limit(),
            compresses: gpu.compresses_read_textures(),
        }
    }
}

/// One image's place: what was read of it, while a texture still holds it.
/// Locked while it is read, so that who else asks for it then waits for it
/// and takes the same.
type Place = Arc<Mutex<Weak<Picture>>>;

/// The images read of one source, held weakly: the textures kept hold them
/// ([`super::Cache`]), and one that none holds is read again.
#[derive(Debug, Default)]
pub(super) struct Pictures(Mutex<HashMap<PictureKey, Place>>);

impl Pictures {
    /// The image `key`, as a texture holds it; else as `read` reads it
    /// (`None`, one that can't be read, is not kept: each name asks for
    /// itself, and its failure is noted under its own name).
    pub(super) fn get_or_read(
        &self,
        key: PictureKey,
        read: impl FnOnce() -> Option<Arc<Picture>>,
    ) -> Option<Arc<Picture>> {
        let place = locked(&self.0).entry(key).or_default().clone();
        let mut held = locked(&place);
        if let Some(picture) = held.upgrade() {
            return Some(picture);
        }
        let picture = read()?;
        *held = Arc::downgrade(&picture);
        Some(picture)
    }

    /// Lets go of the places of images no texture holds any more and nobody
    /// is reading.
    pub(super) fn prune(&self) {
        // (A place is only taken with the table locked, so one held by the
        // table alone stays so here, and nobody has it locked.)
        locked(&self.0)
            .retain(|_, place| Arc::strong_count(place) > 1 || locked(place).strong_count() > 0);
    }
}

/// `of` locked, whatever became of who held it before: a texture that broke
/// what read it ([`crate::guard::guarded`]) leaves its place as it was.
fn locked<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_read_neither_blocks_the_next_reader_nor_pins_the_name() {
        let table = Pictures::default();
        let key = PictureKey { image: "bad".into(), picture: true, limit: None, compresses: false };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            table.get_or_read(key.clone(), || panic!("bad image"))
        }));
        assert!(result.is_err());
        let mut called = false;
        table.get_or_read(key, || {
            called = true;
            None
        });
        assert!(called);
        assert_eq!(locked(&table.0).len(), 1);
        table.prune();
        assert!(locked(&table.0).is_empty());
    }
}
