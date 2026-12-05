//! What an object plays, and when: the animation, how it plays (looped, or
//! once and then what), its speed, what is queued after it, the end of a
//! one-shot and the model's events as its time crosses them, and the
//! blend from one animation into the next over the new one's `transtime`.
//!
//! A [`Player`] is plain state, with no GPU and no clock of its own: the
//! caller steps it by the time that passed ([`Player::step`]), so the same
//! steps give the same poses. It knows animations only through the
//! caller's lookup (a model and its supermodels: `Composed::animation` in
//! the `render` feature), and nothing of the object's idle but that
//! lookup's answer for `None`. What it plays is posed by the caller:
//! `Composed::sample` of [`Player::animation`] (or the idle) at
//! [`Player::time`], blended from the pose last drawn while
//! [`Player::blend_weight`] says so (`Composed::blend`). The area scene's
//! run-time state and Moonglow Viewer's stage hold one per object
//! (`docs/animated-objects-proposal.md`).
//!
//! What was not read in the game and is chosen here: an object back in its
//! idle starts it from its beginning; a blend's time is the caller's time,
//! not the animation's (its speed does not hasten it); a loop with
//! something queued after it plays its cycle out first; an animation the
//! model lacks plays as one of no length, played once, and looped keeps
//! its time running (its parts may have one of the name: an invisible
//! creature's base carrying a cat, whose own `cpause1` plays on the
//! area view's clock), taken back by [`REBASE`] seconds each time it
//! reaches as many, so that a time kept for days stays as fine as an
//! hour's. A caller whose look's parts have the animation the base lacks
//! gives the part's (`Composed::timed_by`), and the loop comes round
//! where the part's does.

use std::collections::VecDeque;

use mg_mdl::Animation;

/// How far a loop the look lacks keeps its time running before it is
/// taken back to 0 (seconds: an hour): a time kept in an `f32` loses a
/// hundredth of a second's grain past a day. A loop the look has comes
/// round at its length.
pub const REBASE: f32 = 3600.0;

/// How many whole rounds of a loop one step hears the events of, at
/// most: a loop far shorter than the step (a hak's model can give any
/// length above zero) would otherwise repeat its events without end.
/// It is far above what a real loop and a long step come to (a loop of
/// a second stepped by a quarter of an hour is 900 rounds, and each
/// event of each is heard: `mg-area`'s `a_time_kept_for_days_stays_fine`).
const LOOP_ROUNDS_HEARD: usize = 4096;

/// What follows an animation played once ([`Mode::Once`]).
#[derive(Debug, Clone, PartialEq)]
pub enum Then {
    /// It plays again, round and round.
    Loop,
    /// Its last frame is held: the dead, a door left open.
    Hold,
    /// The animation named, looped (at the same speed).
    Next(String),
    /// The object's idle.
    Idle,
}

/// How an animation plays.
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    /// Round and round.
    Loop,
    /// Once, then what [`Then`] says (unless something is queued:
    /// [`Player::queue`]).
    Once(Then),
}

/// An animation to play ([`Player::play`], [`Player::queue`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Play {
    /// Its name, as the model or one of its supermodels has it (case is
    /// ignored).
    pub animation: String,
    pub mode: Mode,
    /// How fast it plays: 1 as made; at 2 it takes half its length.
    pub speed: f32,
    /// Where in it it starts (seconds).
    pub start: f32,
}

impl Play {
    /// `animation` played in `mode`, as made, from its start.
    pub fn new(animation: impl Into<String>, mode: Mode) -> Play {
        Play { animation: animation.into(), mode, speed: 1.0, start: 0.0 }
    }
}

/// What a step heard ([`Player::step`]), in the order it happened.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// An animation played once came to its end, or a loop gave way to what
    /// was queued after it: heard once, as what follows takes over.
    Ended { animation: String },
    /// The playing animation's time crossed one of its model's events
    /// (`event` in the model: a footstep, a blow), heard each time it is
    /// crossed, a loop's every round.
    Event { animation: String, name: String },
}

/// What plays now.
#[derive(Debug, Clone, PartialEq)]
struct Playing {
    /// `None`: the object's idle, looped.
    play: Option<Play>,
    /// Seconds into it.
    time: f32,
    /// Played once and held at its end: nothing more to hear.
    held: bool,
    /// Not stepped yet since it started: an event at its start is heard.
    fresh: bool,
}

impl Playing {
    fn idle() -> Playing {
        Playing { play: None, time: 0.0, held: false, fresh: true }
    }

    fn of(play: Play) -> Playing {
        let time = play.start.max(0.0);
        Playing { play: Some(play), time, held: false, fresh: true }
    }

    fn name(&self) -> Option<&str> {
        self.play.as_ref().map(|p| p.animation.as_str())
    }
}

/// A blend into what plays from the pose drawn before it changed.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Blend {
    /// Seconds since the change.
    elapsed: f32,
    /// The new animation's `transtime`, looked up at the next step.
    length: Option<f32>,
}

/// What one object plays and where it is in it ([`crate::play`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    now: Playing,
    /// The idle's speed (1 unless set while it plays).
    idle_speed: f32,
    queue: VecDeque<Play>,
    paused: bool,
    blend: Option<Blend>,
    changes: u64,
}

impl Default for Player {
    fn default() -> Player {
        Player::new()
    }
}

impl Player {
    /// A player standing in the object's idle, from its start.
    pub fn new() -> Player {
        Player {
            now: Playing::idle(),
            idle_speed: 1.0,
            queue: VecDeque::new(),
            paused: false,
            blend: None,
            changes: 0,
        }
    }

    /// Plays `play` from its start, in place of what plays and of what was
    /// queued, blended from the pose drawn now over its `transtime`.
    pub fn play(&mut self, play: Play) {
        self.queue.clear();
        self.change_to(Playing::of(play));
    }

    /// Plays `play` after what plays: at once if the idle plays, at the end
    /// of a one-shot (before its [`Then`]), at the end of a loop's round;
    /// after anything queued before it.
    pub fn queue(&mut self, play: Play) {
        self.queue.push_back(play);
    }

    /// Back to the object's idle, from its start, blended over the idle's
    /// `transtime`; what was queued is dropped.
    pub fn stop(&mut self) {
        self.queue.clear();
        self.change_to(Playing::idle());
    }

    /// The speed of what plays now (1: as made; 0 stands it still).
    pub fn set_speed(&mut self, speed: f32) {
        let speed = if speed.is_finite() { speed.max(0.0) } else { 1.0 };
        match &mut self.now.play {
            Some(p) => p.speed = speed,
            None => self.idle_speed = speed,
        }
    }

    /// What plays now from its start again (where its [`Play::start`]
    /// said), with no blend.
    pub fn restart(&mut self) {
        self.now.time = self.now.play.as_ref().map_or(0.0, |p| p.start.max(0.0));
        self.now.held = false;
        self.now.fresh = true;
    }

    /// Holds everything still (`true`): the time, the queue, a blend.
    pub fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Whether it is paused.
    pub fn paused(&self) -> bool {
        self.paused
    }

    /// Whether what plays was played once and holds its end
    /// ([`Then::Hold`]), nothing queued after it: a visual effect's model
    /// that has played out.
    pub fn held(&self) -> bool {
        self.now.held && self.queue.is_empty()
    }

    /// The animation playing and the time in it; `None` while the
    /// object's idle plays.
    pub fn now(&self) -> Option<(&str, f32)> {
        self.now.name().map(|n| (n, self.now.time))
    }

    /// What plays as it was asked (its mode and speed): `None` while the
    /// object's idle plays. A caller asked again for what plays already
    /// may leave it be, as a loop goes on where it is.
    pub fn current(&self) -> Option<&Play> {
        self.now.play.as_ref()
    }

    /// The animation playing (`None`: the object's idle).
    pub fn animation(&self) -> Option<&str> {
        self.now.name()
    }

    /// Seconds into what plays, the idle's too: the time to pose it at.
    pub fn time(&self) -> f32 {
        self.now.time
    }

    /// What is queued, first first.
    pub fn queued(&self) -> impl Iterator<Item = &Play> {
        self.queue.iter()
    }

    /// While a blend into what plays runs, how far it is (0 to 1, the new
    /// pose's weight against the pose drawn when it changed); `None` once
    /// it has run its course, or if the new animation's `transtime` is 0
    /// (or not looked up yet: a step does).
    pub fn blend_weight(&self) -> Option<f32> {
        let b = self.blend?;
        let length = b.length.filter(|l| *l > 0.0)?;
        (b.elapsed < length).then(|| (b.elapsed / length).max(0.0))
    }

    /// How many times what plays has changed (a play, a stop, a one-shot's
    /// end giving way): when it moves, the caller keeps the pose it drew
    /// last as the blend's start.
    pub fn changes(&self) -> u64 {
        self.changes
    }

    fn change_to(&mut self, now: Playing) {
        self.now = now;
        self.blend = Some(Blend { elapsed: 0.0, length: None });
        self.changes += 1;
    }

    /// Moves on by `dt` seconds of the caller's time (scaled by what
    /// plays' speed), the events crossed and the one-shots ended pushed
    /// onto `heard` in the order they happened. `find` looks an animation
    /// up by name in the model and its supermodels, `None` being the
    /// object's idle: an animation it does not find plays as one of no
    /// length (a one-shot of it ends at once).
    pub fn step<'a>(
        &mut self,
        dt: f32,
        find: &dyn Fn(Option<&str>) -> Option<&'a Animation>,
        heard: &mut Vec<Heard>,
    ) {
        if self.paused {
            return;
        }
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        // (The caller's time left in this step, and since the last change
        // within it.)
        let mut left = dt;
        let mut changed_at: Option<f32> = None;
        // (Each round plays what plays until it ends or the step does: a
        // queue of one-shots the model lacks ends with the queue.)
        for _ in 0..self.queue.len() + 4 {
            match self.advance(&mut left, find, heard) {
                Advanced::Done => break,
                Advanced::Again => {}
                Advanced::Changed => changed_at = Some(left),
            }
        }
        match (&mut self.blend, changed_at) {
            (Some(b), Some(since)) => *b = Blend { elapsed: since, length: None },
            (Some(b), None) => b.elapsed += dt,
            _ => {}
        }
        if let Some(b) = &mut self.blend {
            if b.length.is_none() {
                b.length = Some(find(self.now.name()).map_or(0.0, |a| a.transtime.max(0.0)));
            }
            if b.length.is_some_and(|l| b.elapsed >= l) {
                self.blend = None;
            }
        }
    }

    /// Plays what plays for up to `left` seconds of the caller's time; if
    /// it gives way to something else, `left` is the time after that.
    fn advance<'a>(
        &mut self,
        left: &mut f32,
        find: &dyn Fn(Option<&str>) -> Option<&'a Animation>,
        heard: &mut Vec<Heard>,
    ) -> Advanced {
        // The idle, and a one-shot held at its end, give way at once to
        // what is queued.
        if (self.now.play.is_none() || self.now.held)
            && let Some(next) = self.queue.pop_front()
        {
            self.change_to(Playing::of(next));
            return Advanced::Changed;
        }
        if self.now.held {
            return Advanced::Done;
        }
        let asked = self.now.name().map(str::to_string);
        let a = find(asked.as_deref());
        let length = a.map_or(0.0, |a| a.length.max(0.0));
        let speed = self.now.play.as_ref().map_or(self.idle_speed, |p| p.speed.max(0.0));
        let fresh = std::mem::replace(&mut self.now.fresh, false);
        // (Events are heard by the name asked, the idle's by its own.)
        let hear = |from: f32, to: f32, inclusive: bool, heard: &mut Vec<Heard>| {
            if let Some(a) = a {
                events(a, asked.as_deref().unwrap_or(&a.name), from, to, inclusive, heard);
            }
        };
        let from = self.now.time;
        let to = from + *left * speed;
        let once = matches!(self.now.play.as_ref().map(|p| &p.mode), Some(Mode::Once(_)));
        if !once {
            // A loop, the idle's too: round and round, an event heard at
            // each crossing; with something queued, to the end of its round.
            if length <= 0.0 {
                if !self.queue.is_empty() {
                    return self.give_way(left, *left * speed, speed, heard);
                }
                // (Its time runs on, for parts that have one of the name,
                // taken back by an hour once it reaches one.)
                self.now.time = if to >= REBASE { to % REBASE } else { to };
                *left = 0.0;
                return Advanced::Done;
            }
            if !self.queue.is_empty() && to >= length {
                hear(from, length, fresh, heard);
                return self.give_way(left, to - length, speed, heard);
            }
            let (mut start, mut inclusive, mut end) = (from, fresh, to);
            if end >= length {
                hear(start, length, inclusive, heard);
                // (The whole rounds after it in one sum, `%` being exact:
                // the events of a few of them heard. An endless time, from
                // an endless speed, comes to the start.)
                let over = end - length;
                end = if over.is_finite() { over % length } else { 0.0 };
                let rounds = ((over - end) / length).round();
                for _ in 0..(rounds.min(LOOP_ROUNDS_HEARD as f32) as usize) {
                    hear(0.0, length, true, heard);
                }
                (start, inclusive) = (0.0, true);
            }
            hear(start, end, inclusive, heard);
            self.now.time = end;
            return Advanced::Done;
        }
        if to < length {
            hear(from, to, fresh, heard);
            self.now.time = to;
            return Advanced::Done;
        }
        hear(from, length, fresh, heard);
        self.now.time = length;
        self.give_way(left, to - length, speed, heard)
    }

    /// What plays has come to its end, `over` of its own time ago: heard
    /// (unless it is the idle), then what is queued, or its [`Then`],
    /// takes over.
    fn give_way(
        &mut self,
        left: &mut f32,
        over: f32,
        speed: f32,
        heard: &mut Vec<Heard>,
    ) -> Advanced {
        *left = if speed > 0.0 { (over / speed).max(0.0) } else { 0.0 };
        let Some(play) = self.now.play.clone() else { return Advanced::Done };
        heard.push(Heard::Ended { animation: play.animation.clone() });
        if let Some(next) = self.queue.pop_front() {
            self.change_to(Playing::of(next));
            return Advanced::Changed;
        }
        match play.mode {
            Mode::Loop => Advanced::Done,
            Mode::Once(Then::Loop) => {
                // (The same animation round and round from its start: no
                // change, no blend.)
                self.now = Playing::of(Play { mode: Mode::Loop, start: 0.0, ..play });
                Advanced::Again
            }
            Mode::Once(Then::Hold) => {
                self.now.held = true;
                Advanced::Done
            }
            Mode::Once(Then::Next(next)) => {
                let next = Play { animation: next, mode: Mode::Loop, start: 0.0, ..play };
                self.change_to(Playing::of(next));
                Advanced::Changed
            }
            Mode::Once(Then::Idle) => {
                self.change_to(Playing::idle());
                Advanced::Changed
            }
        }
    }
}

/// What a round of [`Player::step`] came to.
enum Advanced {
    /// The step's time is spent.
    Done,
    /// The same animation goes on (a one-shot turned to a loop).
    Again,
    /// Something else plays now, from the time left.
    Changed,
}

/// Pushes the events of `a` (named `name`) whose times are in `from..=to`
/// (`from` itself only if `inclusive`), in time order.
fn events(a: &Animation, name: &str, from: f32, to: f32, inclusive: bool, heard: &mut Vec<Heard>) {
    let mut crossed: Vec<&(f32, String)> = (a.events.iter())
        .filter(|(t, _)| (*t > from || (inclusive && *t >= from)) && *t <= to)
        .collect();
    crossed.sort_by(|x, y| x.0.total_cmp(&y.0));
    heard.extend(
        crossed
            .into_iter()
            .map(|(_, n)| Heard::Event { animation: name.to_string(), name: n.clone() }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model's animations: `walk` (1 s, events at 0.25 `step_l` and
    /// 0.75 `step_r`, transtime 0.25), `wave` (2 s, an event `hi` at 1),
    /// `die` (0.5 s, an event `thud` at its very end), `pause1` the idle
    /// (4 s, transtime 0.5, an event `blink` at 0).
    fn model() -> Vec<Animation> {
        let anim = |name: &str, length: f32, transtime: f32, events: &[(f32, &str)]| Animation {
            name: name.into(),
            length,
            transtime,
            events: events.iter().map(|(t, n)| (*t, n.to_string())).collect(),
            ..Default::default()
        };
        vec![
            anim("walk", 1.0, 0.25, &[(0.75, "step_r"), (0.25, "step_l")]),
            anim("wave", 2.0, 0.0, &[(1.0, "hi")]),
            anim("die", 0.5, 0.125, &[(0.5, "thud")]),
            anim("pause1", 4.0, 0.5, &[(0.0, "blink")]),
        ]
    }

    /// Steps `p` by `dt` in [`model`], `None` being `pause1`; what it heard.
    fn step(p: &mut Player, anims: &[Animation], dt: f32) -> Vec<Heard> {
        let find = |n: Option<&str>| {
            let n = n.unwrap_or("pause1");
            anims.iter().find(|a| a.name.eq_ignore_ascii_case(n))
        };
        let mut heard = Vec::new();
        p.step(dt, &find, &mut heard);
        heard
    }

    fn event(animation: &str, name: &str) -> Heard {
        Heard::Event { animation: animation.into(), name: name.into() }
    }

    fn ended(animation: &str) -> Heard {
        Heard::Ended { animation: animation.into() }
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn a_new_player_stands_in_the_idle_and_hears_its_events() {
        let anims = model();
        let mut p = Player::new();
        assert_eq!((p.now(), p.animation(), p.time()), (None, None, 0.0));
        // (The idle's event at its start, heard by the idle's own name.)
        assert_eq!(step(&mut p, &anims, 1.0), [event("pause1", "blink")]);
        assert!(close(p.time(), 1.0));
        assert_eq!(step(&mut p, &anims, 2.0), []);
        // Round again: heard at the wrap.
        assert_eq!(step(&mut p, &anims, 1.5), [event("pause1", "blink")]);
        assert!(close(p.time(), 0.5));
        assert_eq!(p.changes(), 0);
    }

    #[test]
    fn a_loop_goes_round_hearing_each_crossing_at_its_speed() {
        let anims = model();
        let mut p = Player::new();
        p.play(Play { speed: 2.0, ..Play::new("WALK", Mode::Loop) });
        // 0.375 s at 2: 0.75 of the walk, both steps, in time order.
        assert_eq!(step(&mut p, &anims, 0.375), [event("WALK", "step_l"), event("WALK", "step_r")]);
        assert_eq!(p.now(), Some(("WALK", 0.75)));
        // Over several rounds in one long step: every crossing heard.
        let heard = step(&mut p, &anims, 1.25);
        let names: Vec<_> = heard
            .iter()
            .map(|h| match h {
                Heard::Event { name, .. } => name.as_str(),
                Heard::Ended { .. } => "ended",
            })
            .collect();
        // (From 0.75 to 3.25: two whole rounds and a quarter.)
        assert_eq!(names, ["step_l", "step_r", "step_l", "step_r", "step_l"]);
        assert!(close(p.time(), 0.25), "{}", p.time());
    }

    /// A loop far shorter than a step (a hak's model can give any length
    /// above zero) goes round in one sum, not one pass a round, and its
    /// events are heard for a few rounds, not for every one.
    #[test]
    fn a_tiny_loop_ends_its_step_and_hears_a_few_rounds() {
        let (send, got) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let anims = vec![Animation {
                name: "pause1".into(),
                length: 1e-10,
                events: vec![(0.0, "blink".into())],
                ..Default::default()
            }];
            let mut p = Player::new();
            let heard = step(&mut p, &anims, 0.1);
            let _ = send.send((heard.len(), p.time()));
        });
        let (heard, time) = got
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("a step of a tiny loop never ended");
        assert!((1..=LOOP_ROUNDS_HEARD + 2).contains(&heard), "{heard}");
        assert!((0.0..1e-10).contains(&time), "{time}");
    }

    #[test]
    fn split_steps_give_what_one_step_gives() {
        let anims = model();
        let run = |steps: &[f32]| {
            let mut p = Player::new();
            p.play(Play::new("walk", Mode::Once(Then::Next("wave".into()))));
            let mut heard = Vec::new();
            for &dt in steps {
                heard.extend(step(&mut p, &anims, dt));
            }
            (p.now().map(|(n, t)| (n.to_string(), t)), p.blend_weight(), heard)
        };
        assert_eq!(run(&[0.5, 0.5]), run(&[1.0]));
        assert_eq!(run(&[0.25, 0.5, 0.375, 0.125]), run(&[1.25]));
        assert_eq!(run(&[0.625, 0.625, 1.0]), run(&[2.25]));
    }

    #[test]
    fn once_then_hold_ends_once_exactly_at_the_length() {
        let anims = model();
        let mut p = Player::new();
        p.play(Play::new("die", Mode::Once(Then::Hold)));
        assert_eq!(step(&mut p, &anims, 0.25), []);
        // Exactly at its length: its last event, then its end, once.
        assert_eq!(step(&mut p, &anims, 0.25), [event("die", "thud"), ended("die")]);
        assert_eq!(p.now(), Some(("die", 0.5)));
        assert_eq!(step(&mut p, &anims, 3.0), []);
        assert_eq!(p.now(), Some(("die", 0.5)), "held at its last frame");
        // Restarted, it plays again.
        p.restart();
        assert_eq!(step(&mut p, &anims, 0.75), [event("die", "thud"), ended("die")]);
    }

    #[test]
    fn once_then_loop_next_or_idle() {
        let anims = model();
        // Then loop: the same animation round again, no change, no blend.
        let mut p = Player::new();
        p.play(Play::new("walk", Mode::Once(Then::Loop)));
        let changes = p.changes();
        let heard = step(&mut p, &anims, 1.25);
        assert_eq!(
            heard,
            [
                event("walk", "step_l"),
                event("walk", "step_r"),
                ended("walk"),
                event("walk", "step_l")
            ]
        );
        assert_eq!(p.now(), Some(("walk", 0.25)));
        assert_eq!(p.changes(), changes);
        assert_eq!(step(&mut p, &anims, 1.0).iter().filter(|h| **h == ended("walk")).count(), 0);
        // Then the next, looped at the same speed, from the time left over.
        let mut p = Player::new();
        p.play(Play { speed: 0.5, ..Play::new("die", Mode::Once(Then::Next("walk".into()))) });
        let heard = step(&mut p, &anims, 1.5);
        assert_eq!(heard, [event("die", "thud"), ended("die"), event("walk", "step_l")]);
        assert_eq!(p.now(), Some(("walk", 0.25)));
        assert_eq!(p.queued().count(), 0);
        // Then the idle, from its start.
        let mut p = Player::new();
        p.play(Play::new("die", Mode::Once(Then::Idle)));
        assert_eq!(
            step(&mut p, &anims, 0.75),
            [event("die", "thud"), ended("die"), event("pause1", "blink")]
        );
        assert_eq!((p.animation(), p.time()), (None, 0.25));
    }

    #[test]
    fn the_queue_plays_after_a_one_shot_before_its_then_and_after_a_loop_s_round() {
        let anims = model();
        let mut p = Player::new();
        p.play(Play::new("die", Mode::Once(Then::Idle)));
        p.queue(Play::new("wave", Mode::Once(Then::Hold)));
        p.queue(Play::new("walk", Mode::Loop));
        let heard = step(&mut p, &anims, 3.0);
        assert_eq!(
            heard,
            [
                event("die", "thud"),
                ended("die"),
                event("wave", "hi"),
                ended("wave"),
                event("walk", "step_l")
            ]
        );
        assert_eq!(p.now(), Some(("walk", 0.5)));
        // A loop with something queued plays its round out.
        p.queue(Play::new("wave", Mode::Loop));
        assert_eq!(step(&mut p, &anims, 0.25), [event("walk", "step_r")]);
        assert_eq!(p.animation(), Some("walk"));
        assert_eq!(step(&mut p, &anims, 0.5), [ended("walk")]);
        assert_eq!(p.now(), Some(("wave", 0.25)));
        // The idle gives way at once.
        let mut p = Player::new();
        p.queue(Play::new("walk", Mode::Loop));
        assert_eq!(step(&mut p, &anims, 0.5), [event("walk", "step_l")]);
        // And a held one-shot.
        let mut p = Player::new();
        p.play(Play::new("die", Mode::Once(Then::Hold)));
        step(&mut p, &anims, 1.0);
        p.queue(Play::new("walk", Mode::Loop));
        assert_eq!(step(&mut p, &anims, 0.5), [event("walk", "step_l")]);
        // A play drops the queue.
        p.queue(Play::new("wave", Mode::Loop));
        p.play(Play::new("die", Mode::Once(Then::Hold)));
        assert_eq!(p.queued().count(), 0);
    }

    #[test]
    fn an_animation_the_model_lacks_ends_at_once() {
        let anims = model();
        let mut p = Player::new();
        p.play(Play::new("nothing", Mode::Once(Then::Next("walk".into()))));
        assert_eq!(step(&mut p, &anims, 0.5), [ended("nothing"), event("walk", "step_l")]);
        assert_eq!(p.now(), Some(("walk", 0.5)));
        // Looped, its time runs on (for parts that have one of the name).
        p.play(Play::new("nothing", Mode::Loop));
        assert_eq!(step(&mut p, &anims, 0.5), []);
        assert_eq!(p.now(), Some(("nothing", 0.5)));
    }

    /// A loop the model lacks, kept running for three days, is taken back
    /// by an hour each time it reaches one: its time as fine as an hour's.
    #[test]
    fn a_loop_the_model_lacks_is_taken_back_by_an_hour() {
        let anims = model();
        let mut p = Player::new();
        p.play(Play::new("nothing", Mode::Loop));
        for _ in 0..288 {
            assert_eq!(step(&mut p, &anims, 900.25), []);
            assert!(p.time() < REBASE);
        }
        // (288 quarter hours and a quarter second: 72 hours and 72 s.)
        assert_eq!(p.now(), Some(("nothing", 72.0)));
    }

    #[test]
    fn a_change_blends_over_the_new_animation_s_transtime() {
        let anims = model();
        let mut p = Player::new();
        assert_eq!(p.blend_weight(), None);
        let before = p.changes();
        p.play(Play::new("walk", Mode::Loop));
        assert_eq!(p.changes(), before + 1);
        // (Its transtime, 0.25, looked up at the step.)
        step(&mut p, &anims, 0.0625);
        assert!(p.blend_weight().is_some_and(|f| close(f, 0.25)), "{:?}", p.blend_weight());
        step(&mut p, &anims, 0.125);
        assert!(p.blend_weight().is_some_and(|f| close(f, 0.75)));
        // Its speed does not hasten the blend.
        p.set_speed(4.0);
        step(&mut p, &anims, 0.0625);
        assert_eq!(p.blend_weight(), None, "done at the transtime");
        // No transtime, no blend.
        p.play(Play::new("wave", Mode::Loop));
        step(&mut p, &anims, 0.01);
        assert_eq!(p.blend_weight(), None);
        // A change within a step: the blend counts from it (die ends 0.5
        // into a 0.75 step: 0.25 into the idle's transtime of 0.5).
        p.play(Play::new("die", Mode::Once(Then::Idle)));
        let changes = p.changes();
        step(&mut p, &anims, 0.75);
        assert_eq!(p.changes(), changes + 1);
        assert!(p.blend_weight().is_some_and(|f| close(f, 0.5)), "{:?}", p.blend_weight());
        // Back to the idle by a stop: over the idle's transtime.
        p.play(Play::new("walk", Mode::Loop));
        step(&mut p, &anims, 1.0);
        p.stop();
        step(&mut p, &anims, 0.125);
        assert!(p.blend_weight().is_some_and(|f| close(f, 0.25)));
        assert_eq!(p.animation(), None);
    }

    #[test]
    fn paused_nothing_moves_and_speed_scales_the_time() {
        let anims = model();
        let mut p = Player::new();
        p.play(Play::new("wave", Mode::Once(Then::Hold)));
        p.pause(true);
        assert!(p.paused());
        assert_eq!(step(&mut p, &anims, 5.0), []);
        assert_eq!(p.now(), Some(("wave", 0.0)));
        p.pause(false);
        p.set_speed(0.5);
        step(&mut p, &anims, 1.0);
        assert_eq!(p.now(), Some(("wave", 0.5)));
        p.set_speed(0.0);
        step(&mut p, &anims, 1.0);
        assert_eq!(p.now(), Some(("wave", 0.5)));
        p.set_speed(f32::NAN);
        step(&mut p, &anims, 0.5);
        assert_eq!(p.now(), Some(("wave", 1.0)));
        // A start of its own.
        p.play(Play { start: 0.9, ..Play::new("wave", Mode::Loop) });
        assert_eq!(step(&mut p, &anims, 0.25), [event("wave", "hi")]);
        p.restart();
        assert_eq!(p.now(), Some(("wave", 0.9)));
    }
}
