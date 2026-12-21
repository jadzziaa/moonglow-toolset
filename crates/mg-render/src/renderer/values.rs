//! The instances' material values, numbered for the game shaders' uniform
//! templates. Equal values share a number however they are held.
//!
//! A set was found by comparing it with every set numbered so far, for
//! every instance with values of every frame: an area of two thousand
//! tinted placeables in fifty colorways came to fifty thousand
//! comparisons a frame. It is found by where its `Arc` points (an object's
//! values are made once and handed over each frame), then by a hash of
//! its contents.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use mg_image::mtr::{MaterialValue, Param};

/// How many places are kept past four a set before they are forgotten
/// (those of sets let go of since: found again by their contents).
const PLACES_KEPT: usize = 4096;

/// Keep values across neighboring views without keeping every edit until
/// the next resource reload. Only sets drawn in the last interval survive.
const SWEEP_EVERY: u8 = 8;

/// The sets of material values numbered, from 1 (0: none).
#[derive(Debug, Default)]
pub(super) struct ValueSets {
    sets: Vec<Option<Arc<[MaterialValue]>>>,
    used: Vec<bool>,
    free: Vec<u32>,
    frames: u8,
    /// A set's number by where its `Arc` points.
    by_place: crate::game::Fast<usize, u32>,
    /// The numbers of the sets of a hash.
    by_hash: HashMap<u64, Vec<u32>>,
    /// How many sets were compared, value for value (tests).
    #[cfg(test)]
    pub(super) compared: std::cell::Cell<usize>,
}

fn hash_of(values: &[MaterialValue]) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    for v in values {
        (&v.material, &v.name).hash(&mut h);
        match &v.value {
            Param::Int(i) => i.hash(&mut h),
            Param::Float(f) => f.iter().for_each(|x| x.to_bits().hash(&mut h)),
        }
    }
    h.finish()
}

impl ValueSets {
    /// The number of `values` (0: none): the same for the same values.
    pub(super) fn id(&mut self, values: &Arc<[MaterialValue]>) -> u32 {
        if values.is_empty() {
            return 0;
        }
        let place = Arc::as_ptr(values) as *const () as usize;
        // (Where it points, if what is numbered there is still it: the
        // place of a set let go of may be another's now.)
        if let Some(&id) = self.by_place.get(&place)
            && self.same(id, values)
        {
            self.used[id as usize - 1] = true;
            return id;
        }
        let hash = hash_of(values);
        let id = match self
            .by_hash
            .get(&hash)
            .and_then(|known| known.iter().copied().find(|&id| self.same(id, values)))
        {
            Some(id) => id,
            None => {
                let id = if let Some(id) = self.free.pop() {
                    self.sets[id as usize - 1] = Some(values.clone());
                    id
                } else {
                    self.sets.push(Some(values.clone()));
                    self.used.push(false);
                    self.sets.len() as u32
                };
                self.by_hash.entry(hash).or_default().push(id);
                id
            }
        };
        if self.by_place.len() > 4 * self.sets.len() + PLACES_KEPT {
            self.by_place.clear();
        }
        self.by_place.insert(place, id);
        self.used[id as usize - 1] = true;
        id
    }

    /// Whether the set numbered `id` is `values`: the same `Arc`, or the
    /// same values.
    fn same(&self, id: u32, values: &Arc<[MaterialValue]>) -> bool {
        let Some(set) = self.get(id) else { return false };
        if Arc::ptr_eq(set, values) {
            return true;
        }
        #[cfg(test)]
        {
            self.compared.set(self.compared.get() + 1);
        }
        set == values
    }

    /// The set numbered `id`.
    pub(super) fn get(&self, id: u32) -> Option<&Arc<[MaterialValue]>> {
        self.sets.get(id.checked_sub(1)? as usize)?.as_ref()
    }

    /// Before another scene is drawn, release superseded values. If any
    /// numbers were freed, drop their templates before reusing the numbers.
    pub(super) fn begin_frame(&mut self) -> bool {
        if self.by_hash.is_empty() {
            return false;
        }
        self.frames += 1;
        if self.frames < SWEEP_EVERY {
            return false;
        }
        self.frames = 0;
        let before = self.free.len();
        for (i, (set, used)) in self.sets.iter_mut().zip(&mut self.used).enumerate() {
            if !std::mem::take(used) && set.take().is_some() {
                self.free.push(i as u32 + 1);
            }
        }
        if self.free.len() == before {
            return false;
        }
        let alive = |id: u32| self.sets[id as usize - 1].is_some();
        self.by_place.retain(|_, id| alive(*id));
        self.by_hash.retain(|_, ids| {
            ids.retain(|&id| alive(id));
            !ids.is_empty()
        });
        true
    }

    /// Forgets every set: numbered anew (with what is kept by the numbers).
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.sets.len() - self.free.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(n: usize) -> Arc<[MaterialValue]> {
        let tint = |name: &str, x: f32| MaterialValue {
            material: None,
            name: name.into(),
            value: Param::Float(vec![x, 0.5, 0.25, 1.0]),
        };
        Arc::from(vec![tint("mgTint1", n as f32), tint("mgTint2", 1.0)])
    }

    /// A busy preview changes every frame beside an unchanged area.
    /// Even with the earlier edits held elsewhere the renderer reuses
    /// their numbers, keeping the area's numbers stable between visits.
    #[test]
    fn old_edits_release_their_places_while_active_values_keep_theirs() {
        let mut sets = ValueSets::default();
        let stable = set(0);
        let id = sets.id(&stable);
        let limit = 1 + 2 * usize::from(SWEEP_EVERY);
        let edits: Vec<_> = (1..=4096).map(set).collect();
        for (i, edit) in edits.iter().enumerate() {
            sets.begin_frame();
            if i % 3 == 0 {
                assert_eq!(sets.id(&stable), id);
            }
            let changed = sets.id(edit);
            assert_ne!(changed, id);
            assert_eq!(sets.get(changed), Some(edit));
            assert!(sets.sets.len() <= limit);
            assert!(sets.by_place.len() <= limit);
            assert!(sets.by_hash.len() <= limit);
        }
        for _ in 0..2 * SWEEP_EVERY {
            sets.begin_frame();
        }
        assert_eq!(sets.len(), 0);
        assert!(sets.by_hash.is_empty() && sets.by_place.is_empty());
        assert!(edits.iter().all(|edit| Arc::strong_count(edit) == 1));
    }

    /// A set has one number however it is held, found without comparing
    /// it with the others: by where it points, then by its contents' hash
    /// (of a thousand sets numbered, the last was compared with the 999
    /// before it for every instance of every frame).
    #[test]
    fn a_set_s_number_is_found_without_comparing_it_with_every_other() {
        let mut sets = ValueSets::default();
        assert_eq!(sets.id(&Arc::from(Vec::new())), 0, "no values: none");
        let all: Vec<Arc<[MaterialValue]>> = (0..1000).map(set).collect();
        let ids: Vec<u32> = all.iter().map(|s| sets.id(s)).collect();
        assert_eq!(ids, (1..=1000).collect::<Vec<u32>>());
        assert_eq!(sets.len(), 1000);
        // (None of the same hash among them: nothing compared.)
        assert!(sets.compared.get() <= 4, "{} compared as they were numbered", sets.compared.get());
        // The same `Arc` again: by where it points, nothing compared.
        sets.compared.set(0);
        assert_eq!(sets.id(&all[999]), 1000);
        assert_eq!(sets.id(&all[0]), 1);
        assert_eq!(sets.compared.get(), 0);
        // The same values held elsewhere (another placeable of the same
        // colorway): compared once, with the set of its hash; then by
        // where it points, and once to see that it is still that set.
        let other = set(999);
        assert_eq!(sets.id(&other), 1000);
        assert_eq!(sets.compared.get(), 1);
        assert_eq!(sets.id(&other), 1000);
        assert_eq!(sets.compared.get(), 2);
        assert_eq!(sets.len(), 1000, "no set added");
        assert_eq!(sets.get(1000), Some(&all[999]));
        assert_eq!((sets.get(0), sets.get(1001)), (None, None));
        // Values that differ in one number, or in what they are set on.
        let mut near = set(7).to_vec();
        near[1].material = Some("m_cloth".into());
        assert_eq!(sets.id(&Arc::from(near)), 1001);
        // Forgotten: numbered anew.
        sets.clear();
        assert_eq!((sets.len(), sets.id(&all[500])), (0, 1));
    }
}
