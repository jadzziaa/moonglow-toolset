//! Meshes' vertices and indices in a few large buffers, so that a frame's
//! draws bind them once and each draw names its own by where it starts.
//!
//! A large area's picture is tens of thousands of draws of different
//! meshes. With a vertex and an index buffer of each mesh's own, every draw
//! bound both, and wgpu's work for binding them (the buffers looked up,
//! their use tracked and merged, their initialized ranges checked, and the
//! driver's binding) was a third of the frame's time on the processor.
//! Meshes now lie in chunks: a draw binds a chunk's vertices where the draw
//! before was of another chunk, and draws its indices from its first, its
//! vertices counted from its base.
//!
//! A chunk is made when the meshes don't fit those made before, as large
//! as those together up to [`MAX_VERTICES`] (and the device's largest
//! buffer): a model viewer's few meshes take a small one, a large area's
//! millions of vertices a few of the largest (draws of other chunks in a
//! row bind theirs, so few and large is what counts). Growing as large as
//! all before without a cap, the last chunk of a large area was mostly
//! room (The Domains of Dread's woods held 370 MB of chunks, the last
//! 184). A mesh larger than that has a chunk of its own. What a dropped
//! mesh held is free again for the meshes that come after, and a chunk
//! whose meshes are all dropped is dropped with them.
//! Skinned meshes lie in chunks of their own, with a third buffer of their
//! bones and weights at the same places as their vertices.
//!
//! The indices lie apart, in chunks of their own that grow the same way to
//! sixteen times as many ([`MAX_INDICES`]): an area's indices lie in one
//! or a few, so that a draw of another vertex chunk binds a vertex buffer
//! alone, mostly (The Domains of Dread's woods seen whole with the game's
//! shaders changed vertex chunk 12,946 times a frame, each binding an
//! index buffer too; those binds were 0.0 to 0.35 ms of its encoding).
//!
//! An area's meshes lie together, in the order they were put
//! ([`MeshesTogether`], held while an area's scene is made): they go to
//! room for what is left of them and, where a chunk is made, to one of
//! about their size (the scene's estimate, up to the largest); and
//! a mesh goes where the one before it of its kind went, if it fits there,
//! else to the first chunk it fits. The game's solid draws of a material
//! are drawn in the order of their meshes' first draws (`game::sort`,
//! which keeps that order for coplanar meshes), which is the order they
//! were put: so they bind few chunks. The first area put in the small
//! chunks a device begins with lay across five of them and its draws
//! bound another chunk's vertices 1,768 times a frame, where the same
//! tiles made after two others, in one large chunk, bound them 3 times;
//! put together, each binds 3.

use std::sync::{Arc, Mutex, Weak};

use crate::Gpu;
use crate::model::{SkinVertex, Vertex};

/// The first chunk's vertices; each chunk made after has as many as those
/// before it together, up to [`MAX_VERTICES`] and the device's largest
/// buffer.
const FIRST_VERTICES: u32 = 1 << 14;
/// The largest chunk's vertices: 38 MiB of them.
const MAX_VERTICES: u32 = 1 << 19;
/// The first chunk's indices, grown as the vertices' are.
const FIRST_INDICES: u32 = 1 << 16;
/// The largest chunk's indices: 32 MiB of them, the indices of a few
/// million vertices (an area's, mostly).
const MAX_INDICES: u32 = 1 << 23;

/// Ranges free in a chunk's buffer (start, length), in order and apart.
#[derive(Debug, Default)]
struct Free(Vec<(u32, u32)>);

impl Free {
    #[cfg(test)]
    fn take_in_n(&mut self, n: u32) -> Option<u32> {
        self.take_in(n, n)
    }

    /// Takes `n` from the first free range of at least `room` (and `n`):
    /// where they begin.
    fn take_in(&mut self, n: u32, room: u32) -> Option<u32> {
        let at = self.0.iter().position(|&(_, len)| len >= n.max(room))?;
        let (start, len) = self.0[at];
        if len == n {
            self.0.remove(at);
        } else {
            self.0[at] = (start + n, len - n);
        }
        Some(start)
    }

    /// Gives `n` from `start` back, joined to the free ranges either side.
    fn give(&mut self, start: u32, n: u32) {
        if n == 0 {
            return;
        }
        let at = self.0.partition_point(|&(s, _)| s < start);
        let joins_before = at > 0 && {
            let (s, len) = self.0[at - 1];
            s + len == start
        };
        let joins_after = self.0.get(at).is_some_and(|&(s, _)| start + n == s);
        match (joins_before, joins_after) {
            (true, true) => {
                let (_, after) = self.0.remove(at);
                self.0[at - 1].1 += n + after;
            }
            (true, false) => self.0[at - 1].1 += n,
            (false, true) => self.0[at] = (start, self.0[at].1 + n),
            (false, false) => self.0.insert(at, (start, n)),
        }
    }
}

/// Where meshes of one kind go: the chunks made, by number, and the one
/// the last mesh went to ([`Shelf::put`]).
#[derive(Debug)]
struct Shelf<C> {
    live: Vec<Weak<C>>,
    /// The chunk the mesh put last went to.
    last: Option<Weak<C>>,
}

impl<C> Default for Shelf<C> {
    fn default() -> Self {
        Shelf { live: Vec::new(), last: None }
    }
}

/// A chunk's room ([`Shelf`]).
trait Room {
    fn free(&self) -> &Mutex<Free>;
    /// How many vertices (or indices) it holds.
    fn size(&self) -> u32;
}

impl<C: Room> Shelf<C> {
    /// Takes `n` in the chunk the last mesh went to, else in the first
    /// with a free range of `room` (and `n`): the chunk and where they
    /// begin. `None` where none has (a chunk is then made, by
    /// [`Shelf::made`]).
    fn take(&mut self, n: u32, room: u32) -> Option<(Arc<C>, u32)> {
        self.live.retain(|c| c.strong_count() > 0);
        let take =
            |c: &Arc<C>, room| c.free().lock().unwrap_or_else(|e| e.into_inner()).take_in(n, room);
        if let Some(c) = self.last.as_ref().and_then(Weak::upgrade)
            && let Some(at) = take(&c, n)
        {
            return Some((c, at));
        }
        let (at, c) = (self.live.iter().filter_map(Weak::upgrade))
            .find_map(|c| Some((take(&c, room)?, c)))?;
        self.last = Some(Arc::downgrade(&c));
        Some((c, at))
    }

    /// Meshes put together begin ([`MeshPool::together`]): not where the
    /// last mesh went (a model viewer's chunk's last room, say).
    fn begin(&mut self) {
        self.last = None;
    }

    /// The size of a chunk made now for `n`: as large as those before it
    /// together, at least `first`, at most `most`, and at least `n`.
    fn size_for(&self, n: u32, first: u32, most: u32) -> u32 {
        let before: u32 = (self.live.iter().filter_map(Weak::upgrade))
            .map(|c| c.size())
            .fold(0, u32::saturating_add);
        before.clamp(first, most.max(first)).max(n)
    }

    /// Takes `n` ([`Shelf::take`]), or a chunk made by `make` of the size
    /// it is given ([`Shelf::size_for`]), whose first `n` it takes: the
    /// chunk and where they begin. The next mesh goes there too.
    fn put(
        &mut self,
        n: u32,
        room: u32,
        (first, most): (u32, u32),
        make: impl FnOnce(u32) -> C,
    ) -> (Arc<C>, u32) {
        if let Some(found) = self.take(n, room) {
            return found;
        }
        let size = self.size_for(n, first, most);
        let c = Arc::new(make(size));
        c.free().lock().unwrap_or_else(|e| e.into_inner()).0 = vec![(n, size - n)];
        self.live.push(Arc::downgrade(&c));
        self.last = Some(Arc::downgrade(&c));
        (c, 0)
    }

    fn chunks(&self) -> impl Iterator<Item = Arc<C>> + '_ {
        self.live.iter().filter_map(Weak::upgrade)
    }
}

/// A chunk's vertices and what is free in them.
#[derive(Debug)]
pub(crate) struct Chunk {
    /// A number of its own among the chunks made: a draw binds the chunk's
    /// vertices where the draw before was of another.
    pub(crate) id: u64,
    pub(crate) vertices: wgpu::Buffer,
    /// A skinned chunk's bones and weights, at its vertices' places.
    pub(crate) skin: Option<wgpu::Buffer>,
    /// How many vertices it holds.
    size: u32,
    free: Mutex<Free>,
}

/// A chunk's indices and what is free in them.
#[derive(Debug)]
pub(crate) struct IndexChunk {
    /// A number of its own among the chunks made (vertex chunks' and
    /// these): a draw binds its indices where the draw before was of
    /// another.
    pub(crate) id: u64,
    pub(crate) indices: wgpu::Buffer,
    size: u32,
    free: Mutex<Free>,
}

impl Room for Chunk {
    fn free(&self) -> &Mutex<Free> {
        &self.free
    }
    fn size(&self) -> u32 {
        self.size
    }
}

impl Room for IndexChunk {
    fn free(&self) -> &Mutex<Free> {
        &self.free
    }
    fn size(&self) -> u32 {
        self.size
    }
}

/// Where a mesh lies in its chunks; given back as it is dropped.
#[derive(Debug)]
pub(crate) struct Slot {
    pub(crate) chunk: Arc<Chunk>,
    pub(crate) index_chunk: Arc<IndexChunk>,
    pub(crate) base_vertex: u32,
    pub(crate) vertex_count: u32,
    pub(crate) first_index: u32,
    pub(crate) index_count: u32,
}

impl Drop for Slot {
    fn drop(&mut self) {
        let (vertices, indices) = (&self.chunk.free, &self.index_chunk.free);
        vertices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .give(self.base_vertex, self.vertex_count);
        indices.lock().unwrap_or_else(|e| e.into_inner()).give(self.first_index, self.index_count);
    }
}

/// The chunks of a device's meshes.
#[derive(Debug, Default)]
pub(crate) struct MeshPool {
    chunks: Mutex<Chunks>,
    /// How many [`MeshesTogether`] are held.
    together: std::sync::atomic::AtomicUsize,
}

/// While held, the meshes put through its device are one lot (an area's,
/// as its scene is made: `Gpu::meshes_together`): they go to chunks with
/// room for what the lot expects still, of about that size where one is
/// made (a power of two, up to the largest), not to the room left in
/// small ones. Where the meshes before went, the lot's go
/// after them, so an area's meshes lie in as few chunks as they fill,
/// in the order they were put (and the game's solid draws, in that
/// order within a material, bind few chunks).
#[derive(Debug)]
#[must_use = "the meshes are put together while it is held"]
pub struct MeshesTogether(Arc<MeshPool>);

impl Drop for MeshesTogether {
    fn drop(&mut self) {
        self.0.together.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// What a device's meshes take of its memory ([`crate::Gpu::mesh_memory`]):
/// the chunks' buffers, and how much of them the meshes kept use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MeshMemory {
    /// The chunks of vertices and of indices.
    pub chunks: usize,
    /// Bytes the chunks' buffers take (vertices, indices, skins).
    pub held: u64,
    /// Bytes of them the meshes use.
    pub used: u64,
}

#[derive(Debug, Default)]
struct Chunks {
    /// Chunks of vertices (`[rigid, skinned]`) while any of their meshes
    /// is kept.
    vertices: [Shelf<Chunk>; 2],
    indices: Shelf<IndexChunk>,
    made: u64,
    /// The vertices and indices of rigid meshes the lot being put
    /// together expects still ([`MeshPool::together`]).
    left: (u64, u64),
}

fn buffer(gpu: &Gpu, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size.max(16),
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn free_of(free: &Mutex<Free>) -> u64 {
    let f = free.lock().unwrap_or_else(|e| e.into_inner());
    f.0.iter().map(|&(_, n)| u64::from(n)).sum()
}

impl MeshPool {
    /// The meshes put from now until it is dropped are one lot
    /// ([`MeshesTogether`]), of about `vertices` and `indices` in rigid
    /// meshes.
    pub(crate) fn together(self: &Arc<Self>, vertices: u64, indices: u64) -> MeshesTogether {
        let mut chunks = self.chunks.lock().unwrap_or_else(|e| e.into_inner());
        if self.together.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 0 {
            for shelf in &mut chunks.vertices {
                shelf.begin();
            }
            chunks.indices.begin();
            chunks.left = (0, 0);
        }
        chunks.left.0 += vertices;
        chunks.left.1 += indices;
        MeshesTogether(self.clone())
    }

    /// What the chunks take, and what of them is used.
    pub(crate) fn memory(&self) -> MeshMemory {
        let chunks = self.chunks.lock().unwrap_or_else(|e| e.into_inner());
        let mut m = MeshMemory::default();
        for chunk in chunks.vertices.iter().flat_map(Shelf::chunks) {
            let vertex = std::mem::size_of::<Vertex>() as u64
                + if chunk.skin.is_some() { std::mem::size_of::<SkinVertex>() as u64 } else { 0 };
            let size = u64::from(chunk.size);
            m.chunks += 1;
            m.held += size * vertex;
            m.used += (size - free_of(&chunk.free)) * vertex;
        }
        for chunk in chunks.indices.chunks() {
            let size = u64::from(chunk.size);
            m.chunks += 1;
            m.held += size * 4;
            m.used += (size - free_of(&chunk.free)) * 4;
        }
        m
    }

    /// Puts a mesh's vertices and indices (and a skinned one's bones and
    /// weights, one for each vertex) into chunks with room for them.
    pub(crate) fn put(
        &self,
        gpu: &Gpu,
        vertices: &[Vertex],
        indices: &[u32],
        skin: Option<&[SkinVertex]>,
    ) -> Slot {
        let (nv, ni) = (vertices.len() as u32, indices.len() as u32);
        let skinned = skin.is_some();
        let stride = std::mem::size_of::<Vertex>() as u64;
        let largest = gpu.device.limits().max_buffer_size;
        let debug = std::env::var_os("MG_POOL_DEBUG").is_some();
        let together = self.together.load(std::sync::atomic::Ordering::Relaxed) > 0;
        let vertex_fits = u32::try_from(largest / stride).unwrap_or(u32::MAX).min(MAX_VERTICES);
        let index_fits = u32::try_from(largest / 4).unwrap_or(u32::MAX).min(MAX_INDICES);
        let mut chunks = self.chunks.lock().unwrap_or_else(|e| e.into_inner());
        let Chunks { vertices: shelves, indices: index_shelf, made, left } = &mut *chunks;
        // (Put together, a rigid mesh goes to room for what is left of its
        // lot (all of it, up to the largest chunk), and a chunk made is of
        // the size of what is left, a power of two, at most the largest:
        // an area's meshes in one chunk of about their size, not split
        // between the room another left and a chunk of their own.)
        let lot = |left: u64, n: u32, fits: u32, first: u32| {
            let n = u64::from(n);
            let size = (left.max(n) * 5 / 4).next_power_of_two().max(u64::from(first));
            let size = u32::try_from(size).unwrap_or(u32::MAX).min(fits);
            let room = u32::try_from(left.max(n)).unwrap_or(u32::MAX).min(fits);
            (room, (size, size))
        };
        let ((vertex_room, vertex_sizes), (index_room, index_sizes)) = match together && !skinned {
            true => (
                lot(left.0, nv, vertex_fits, FIRST_VERTICES),
                lot(left.1, ni, index_fits, FIRST_INDICES),
            ),
            // (As large as those of its kind together, within the device's
            // largest buffer; a chunk of its own for a mesh too large for
            // one.)
            false => ((0, (FIRST_VERTICES, vertex_fits)), (0, (FIRST_INDICES, index_fits))),
        };
        if together && !skinned {
            *left = (left.0.saturating_sub(u64::from(nv)), left.1.saturating_sub(u64::from(ni)));
        }
        let shelf = &mut shelves[usize::from(skinned)];
        let (chunk, base_vertex) = shelf.put(nv, vertex_room, vertex_sizes, |size| {
            *made += 1;
            if debug {
                eprintln!("pool: chunk {made} of {size} vertices, skinned {skinned}");
            }
            let label = format!("meshes {made}");
            Chunk {
                id: *made,
                vertices: buffer(gpu, &label, u64::from(size) * stride, wgpu::BufferUsages::VERTEX),
                skin: skinned.then(|| {
                    let stride = std::mem::size_of::<SkinVertex>() as u64;
                    buffer(gpu, &label, u64::from(size) * stride, wgpu::BufferUsages::VERTEX)
                }),
                size,
                free: Mutex::default(),
            }
        });
        let (index_chunk, first_index) = index_shelf.put(ni, index_room, index_sizes, |size| {
            *made += 1;
            if debug {
                eprintln!("pool: chunk {made} of {size} indices");
            }
            let label = format!("mesh indices {made}");
            IndexChunk {
                id: *made,
                indices: buffer(gpu, &label, u64::from(size) * 4, wgpu::BufferUsages::INDEX),
                size,
                free: Mutex::default(),
            }
        });
        drop(chunks);
        let write = |buffer: &wgpu::Buffer, at: u64, bytes: &[u8]| {
            if !bytes.is_empty() {
                gpu.queue.write_buffer(buffer, at, bytes);
            }
        };
        write(&chunk.vertices, u64::from(base_vertex) * stride, bytemuck::cast_slice(vertices));
        write(&index_chunk.indices, u64::from(first_index) * 4, bytemuck::cast_slice(indices));
        if let (Some(buffer), Some(skin)) = (&chunk.skin, skin) {
            let skin_size = std::mem::size_of::<SkinVertex>() as u64;
            write(buffer, u64::from(base_vertex) * skin_size, bytemuck::cast_slice(skin));
        }
        Slot { chunk, index_chunk, base_vertex, vertex_count: nv, first_index, index_count: ni }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{FIRST_VERTICES, Free, MAX_VERTICES, Room, Shelf};

    /// A chunk without buffers: its number, size and room.
    struct Fake {
        id: usize,
        size: u32,
        free: Mutex<Free>,
    }

    impl Room for Fake {
        fn free(&self) -> &Mutex<Free> {
            &self.free
        }
        fn size(&self) -> u32 {
            self.size
        }
    }

    /// Puts meshes of `sizes` (vertices) on `shelf`, as `MeshPool::put`
    /// does (`together`: as an area's, `first_fit`: in the first chunk
    /// they fit, as before 28 November 2026): the chunk each went to and
    /// where.
    fn put_all(
        shelf: &mut Shelf<Fake>,
        sizes: &[u32],
        together: bool,
        first_fit: bool,
    ) -> Vec<(Arc<Fake>, u32)> {
        let made = std::cell::Cell::new(shelf.live.len());
        let room = if together { MAX_VERTICES / 8 } else { 0 };
        let first = if together { MAX_VERTICES } else { FIRST_VERTICES };
        sizes
            .iter()
            .map(|&n| {
                if first_fit {
                    shelf.begin();
                }
                shelf.put(n, room, (first, MAX_VERTICES), |size| {
                    made.set(made.get() + 1);
                    Fake { id: made.get(), size, free: Mutex::default() }
                })
            })
            .collect()
    }

    /// How often a mesh lies in another chunk than the one put before it:
    /// what a material's draws, in the order their meshes came, bind.
    fn changes(put: &[(Arc<Fake>, u32)]) -> usize {
        put.windows(2).filter(|w| w[0].0.id != w[1].0.id).count()
    }

    /// An area's meshes: sizes of 30 to 6,000 vertices in no order, about
    /// 1.8 million in all.
    fn area_sizes() -> Vec<u32> {
        let mut x = 12_345u32;
        (0..600)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                30 + (x >> 8) % 5_970
            })
            .collect()
    }

    /// Meshes put one after another go where the one before went while
    /// they fit: a chunk's room left behind is not gone back to for each
    /// small mesh after a large one moved on. Put in the first chunk they
    /// fit, the same meshes went back and forth.
    #[test]
    fn meshes_put_in_turn_lie_together() {
        let sizes = area_sizes();
        let mut shelf = Shelf::default();
        let put = put_all(&mut shelf, &sizes, false, false);
        let chunks = shelf.chunks().count();
        assert!(changes(&put) <= 2 * chunks, "{} changes in {chunks} chunks", changes(&put));
        let mut before = Shelf::default();
        let first_fit = put_all(&mut before, &sizes, false, true);
        // (12 changes in 9 chunks; first fit, 56.)
        assert!(changes(&first_fit) > 3 * changes(&put), "{}", changes(&first_fit));
    }

    /// An area's meshes, put together, go to a chunk of the largest size
    /// in turn, not to the room left in a small one made before (a model
    /// viewer's): 1.8 million vertices in four chunks, changing three times.
    #[test]
    fn meshes_put_together_lie_in_as_few_chunks_as_they_fill() {
        let mut shelf = Shelf::default();
        let viewer = put_all(&mut shelf, &[15_000], false, false);
        assert_eq!(viewer[0].0.size, FIRST_VERTICES);
        shelf.begin();
        let area = put_all(&mut shelf, &area_sizes(), true, false);
        assert!(area.iter().all(|(c, _)| c.id != viewer[0].0.id && c.size == MAX_VERTICES));
        assert_eq!(changes(&area), 3);
        // Its first half's room given back (an area closed), the next
        // area's meshes take it, in its two chunks: none made.
        for ((c, at), n) in area.iter().zip(area_sizes()).take(300) {
            c.free.lock().unwrap().give(*at, n);
        }
        let before = shelf.chunks().count();
        shelf.begin();
        let next = put_all(&mut shelf, &area_sizes()[..300], true, false);
        assert_eq!(shelf.chunks().count(), before);
        assert_eq!(changes(&next), 1);
    }

    #[test]
    fn free_ranges_are_taken_first_fit_and_given_back_joined() {
        let mut f = Free(vec![(0, 100)]);
        assert_eq!(f.take_in_n(30), Some(0));
        assert_eq!(f.take_in_n(30), Some(30));
        assert_eq!(f.take_in_n(50), None);
        assert_eq!(f.take_in_n(40), Some(60));
        assert_eq!(f.0, []);
        f.give(30, 30);
        assert_eq!(f.0, [(30, 30)]);
        f.give(0, 30);
        assert_eq!(f.0, [(0, 60)]);
        f.give(80, 20);
        assert_eq!(f.0, [(0, 60), (80, 20)]);
        f.give(60, 20);
        assert_eq!(f.0, [(0, 100)]);
        // Nothing to give.
        f.give(5, 0);
        assert_eq!(f.0, [(0, 100)]);
    }
}
