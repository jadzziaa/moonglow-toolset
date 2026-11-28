//! What an area's objects play at run time, for a game client: each keyed
//! object's own [`Player`] (`mg_preview::play`) and the pose it was drawn
//! in, held by the caller beside the area and its scene, as the particle
//! simulations are ([`crate::SimKey`]). The area's values
//! ([`crate::AreaModel`]) stay what is saved; nothing here is.
//!
//! A client gives the objects it lists a key of its own
//! ([`crate::AreaObject::key`], an [`ObjectKey`]), [`Live::add`]s each as
//! it is listed (its idle runs on its own clock from then: two creatures
//! listed apart stay apart, as in the game client), asks what each plays
//! ([`Live::play`] and the rest), and each frame steps the time
//! ([`crate::AreaScene::step`], which says what ended and what events
//! were crossed) and draws ([`crate::AreaScene::scene_live`]). An object
//! with no key, or not added, is drawn as the area view draws it: in its
//! idle, at [`crate::View::time`].
//!
//! ```no_run
//! # fn frame(gpu: &mg_render::Gpu, game: &mg_rules::GameData) {
//! use mg_area::{AreaModel, AreaScene, Live, Notice, ObjectKey, View};
//! use mg_preview::play::{Mode, Play, Then};
//! # let mut area: AreaModel = unimplemented!();
//! let scene = AreaScene::new(gpu, game, &area);
//! let mut live = Live::default();
//! let door = ObjectKey(7); // the server's id for it, as `area.objects[i].key`
//! live.add(door);
//! live.play(door, Play::new("opening1", Mode::Once(Then::Hold)));
//! for notice in scene.step(&area, &mut live, 1.0 / 60.0) {
//!     if let Notice::Ended { object, .. } = notice {
//!         // Opened: it now stands open, its idle `opened1`.
//!         let i = area.position_of(object).unwrap();
//!         area.objects[i].set_state(1);
//!         // (`scene.update_objects(gpu, game, &area, &[i])`: its look anew.)
//!         live.stop(object);
//!     }
//! }
//! let drawn = scene.scene_live(&area, &View::of(&area), &live);
//! # }
//! ```

use std::collections::BTreeMap;

use mg_preview::compose::Pose;
use mg_preview::play::{Heard, Play, Player};

/// A caller's key for an object of an area (a game client's: the
/// server's object id), kept on the object ([`crate::AreaObject::key`])
/// and by what runs for it: its playback ([`Live`]) and its particles
/// ([`crate::SimKey`]). It stays with the object as others before it are
/// added or taken out, where its place in the area's objects moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectKey(pub u64);

/// What happened as [`crate::AreaScene::step`] moved the time on, in the
/// order it happened (object by object, in the order of their keys).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Notice {
    /// An animation played once came to its end, and what its
    /// [`mg_preview::play::Then`] says took over. `animation` is the name
    /// asked ([`Play::animation`]), not the one played for it.
    Ended { object: ObjectKey, animation: String },
    /// The playing animation's time crossed one of its model's events
    /// (`event 0.5 hit`): each time it does, a loop's at each round. Of
    /// the idle, its `animation` is the idle's name.
    Event { object: ObjectKey, animation: String, name: String },
}

impl Notice {
    /// The object it is of.
    pub fn object(&self) -> ObjectKey {
        match self {
            Notice::Ended { object, .. } | Notice::Event { object, .. } => *object,
        }
    }

    pub(crate) fn of(object: ObjectKey, heard: Heard) -> Notice {
        match heard {
            Heard::Ended { animation } => Notice::Ended { object, animation },
            Heard::Event { animation, name } => Notice::Event { object, animation, name },
        }
    }
}

/// The objects playing at run time, by key ([`crate::live`]).
#[derive(Debug, Default)]
pub struct Live {
    pub(crate) objects: BTreeMap<ObjectKey, Entry>,
}

/// One object's playback and the pose it was drawn in.
#[derive(Debug, Default)]
pub(crate) struct Entry {
    pub(crate) player: Player,
    /// [`Player::changes`] as last stepped: when it moves, a blend starts
    /// from the pose drawn then.
    pub(crate) changes: u64,
    /// The pose a blend runs from.
    pub(crate) from: Option<Pose>,
    /// The pose of the last step, and what it was made of.
    pub(crate) drawn: Option<Drawn>,
}

/// A pose made by a step, of a look.
#[derive(Debug)]
pub(crate) struct Drawn {
    /// The look's address ([`crate::AreaScene`]'s shown models): a pose of
    /// another look (the object re-dressed since) is not drawn.
    pub(crate) look: usize,
    pub(crate) pose: Pose,
    /// The animation played (after the object's replacements) and the
    /// time in it: what the meshes' state, its lights and its emitters
    /// take.
    pub(crate) animation: Option<String>,
    pub(crate) time: f32,
}

impl Live {
    /// Starts object `key`'s own clock at 0, standing in its idle: called
    /// as the caller lists it. Added again, it starts again.
    pub fn add(&mut self, key: ObjectKey) {
        self.objects.insert(key, Entry::default());
    }

    /// Forgets object `key`: taken out of the area, or drawn as the area
    /// view draws it from then on.
    pub fn forget(&mut self, key: ObjectKey) {
        self.objects.remove(&key);
    }

    /// Whether object `key` was added.
    pub fn contains(&self, key: ObjectKey) -> bool {
        self.objects.contains_key(&key)
    }

    /// How many objects were added.
    pub fn len(&self) -> usize {
        self.objects.len()
    }

    /// Whether none was.
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }

    /// The keys added, in order.
    pub fn keys(&self) -> impl Iterator<Item = ObjectKey> + '_ {
        self.objects.keys().copied()
    }

    fn entry(&mut self, key: ObjectKey) -> &mut Player {
        &mut self.objects.entry(key).or_default().player
    }

    /// Plays `play` on object `key` from its start, in place of what plays
    /// and of what was queued, blended from the pose drawn over its
    /// `transtime` ([`Player::play`]). The name is the stock one: the
    /// object's `AnimationReplace` is applied as it is played, and a
    /// creature model's `c` name stands in for one it lacks (`crun` for
    /// `run`: [`mg_preview::compose::Composed::play_name`]). An object not
    /// added is added first.
    pub fn play(&mut self, key: ObjectKey, play: Play) {
        self.entry(key).play(play);
    }

    /// Plays `play` on object `key` after what plays ([`Player::queue`]).
    pub fn queue(&mut self, key: ObjectKey, play: Play) {
        self.entry(key).queue(play);
    }

    /// Object `key` back to its idle, blended over its `transtime`
    /// ([`Player::stop`]).
    pub fn stop(&mut self, key: ObjectKey) {
        self.entry(key).stop();
    }

    /// The speed of what object `key` plays now ([`Player::set_speed`]).
    pub fn set_speed(&mut self, key: ObjectKey, speed: f32) {
        self.entry(key).set_speed(speed);
    }

    /// Holds object `key` still, or lets it go on ([`Player::pause`]).
    pub fn pause(&mut self, key: ObjectKey, paused: bool) {
        self.entry(key).pause(paused);
    }

    /// What object `key` plays from its start again ([`Player::restart`]).
    pub fn restart(&mut self, key: ObjectKey) {
        self.entry(key).restart();
    }

    /// Object `key`'s player: what it plays, the time in it, what is
    /// queued.
    pub fn player(&self, key: ObjectKey) -> Option<&Player> {
        self.objects.get(&key).map(|e| &e.player)
    }

    /// The animation object `key` plays and the time in it (as asked:
    /// [`Play::animation`]); `None` while its idle plays, or it was not
    /// added.
    pub fn playing(&self, key: ObjectKey) -> Option<(&str, f32)> {
        self.player(key)?.now()
    }

    /// What object `key` plays as it was asked ([`Player::current`]):
    /// `None` while its idle plays, or it was not added.
    pub fn current(&self, key: ObjectKey) -> Option<&Play> {
        self.player(key)?.current()
    }

    /// The pose object `key` was drawn in at the last step, if it was of
    /// the look at `look`.
    pub(crate) fn drawn(&self, key: ObjectKey, look: usize) -> Option<&Drawn> {
        self.objects.get(&key)?.drawn.as_ref().filter(|d| d.look == look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_preview::play::{Mode, Then};

    #[test]
    fn play_adds_and_forget_takes_out() {
        let mut live = Live::default();
        assert!(live.is_empty());
        live.play(ObjectKey(3), Play::new("walk", Mode::Loop));
        live.add(ObjectKey(1));
        assert_eq!(live.keys().collect::<Vec<_>>(), [ObjectKey(1), ObjectKey(3)]);
        assert_eq!(live.playing(ObjectKey(3)), Some(("walk", 0.0)));
        assert_eq!(live.current(ObjectKey(3)).map(|p| &p.mode), Some(&Mode::Loop));
        assert_eq!(live.playing(ObjectKey(1)), None);
        live.queue(ObjectKey(3), Play::new("run", Mode::Once(Then::Idle)));
        assert_eq!(live.player(ObjectKey(3)).unwrap().queued().count(), 1);
        live.stop(ObjectKey(3));
        assert_eq!(live.playing(ObjectKey(3)), None);
        live.forget(ObjectKey(3));
        assert!(!live.contains(ObjectKey(3)));
        assert_eq!(live.len(), 1);
    }

    #[test]
    fn a_notice_is_of_its_object() {
        let n = Notice::of(ObjectKey(9), Heard::Ended { animation: "open".into() });
        assert_eq!(n, Notice::Ended { object: ObjectKey(9), animation: "open".into() });
        assert_eq!(n.object(), ObjectKey(9));
    }
}
