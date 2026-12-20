---
type: Proposal
title: 'Animated objects in the area scene: a proposal'
description: How mg-area's AreaScene could play each object's own animation for a game client (Moonglow Client's request) - the cut between crates (a GPU-free player and the visual effects' rows in mg-preview, a per-object pose with transitions on Composed, the run-time state held by the caller beside the scene and keyed by a key of the caller's), one section for each of the eight capabilities asked with its API sketch and cost, how the run-time state relates to the saved AnimationState, the viewer's part, the migration of today's idle animation, the tests and client comparisons, risks, open questions and milestones after 5.5.0; and dangly meshes swung in Composed by the rule read on the client's test strips (in the toolset, the model and blueprint previews only; the area view swings none).
tags: [proposal, animation, mg-area, mg-preview, mg-render, moonglow-client, moonglow-viewer, visual-effects]
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:30:23Z }
sources:
  - id: request
    resource: '~/Projects/moonglow-client, branch main at b6d7bbb: docs/research/stage-for-a-client.md, the section "Draft request for Moonglow Toolset" (a draft Finding, read at the client''s pin v5.4.0)'
    title: 'Moonglow Client: the viewer''s stage for a client driven by server updates'
  - id: area-scene
    resource: crates/mg-area/src/scene.rs, lib.rs, values.rs and walk.rs at develop 321a1ef2
    title: The area scene, its objects and the values API
  - id: compose
    resource: crates/mg-preview/src/compose.rs, object.rs and lib.rs at develop 321a1ef2
    title: Previews composed and posed (Composed), and the placeable's and door's idle from AnimationState
  - id: render
    resource: crates/mg-render/src/anim.rs, scene.rs (Instance), renderer.rs (bones from Instance::pose), particles.rs, dangly.rs, reach.rs (Frustum) at develop 321a1ef2
    title: The renderer's animation primitives, instances, skinning and particles
  - id: dangly-readings
    resource: crates/mg-corpus-tests/tests/client_render/dangly.rs (reading_dangly_strips, reading_dangly_limits, reading_dangly_on_a_walker, reading_dangly_stock_walkers), run 2026-11-28 on 89.8193.37
    title: The client's dangly meshes read
  - id: mgv-stage
    resource: '~/Projects/moonglow-viewer at b81b03e (on toolset tag v5.4.0): crates/mgv-stage/src/lib.rs, actor.rs, vfx.rs, subject.rs; crates/mgv-library/src/lib.rs'
    title: Moonglow Viewer's stage
  - id: area-view
    resource: crates/mg-ui/src/area_view.rs at develop 321a1ef2 (View built per frame, view.time += dt)
    title: How the area view animates objects now
  - id: frames
    resource: research/notes_frames.md
    title: 'Frames at 144 a second: the budget (6.94 ms) and the area scene''s recorded cost'
  - id: values-note
    resource: .agdb/knowledge/an-areas-model-from-values-the-scenes-objects-followed-witho.md
    title: 'agdb note: an area''s model from values; the scene''s objects followed without a rebuild'
  - id: torch-note
    resource: .agdb/knowledge/an-items-light-is-the-creatures-effect-at-headconjure-0-0-75.md
    title: 'agdb note: the torch arm (torchl) layered over the base and the worn parts'
  - id: emitters-note
    resource: .agdb/knowledge/parts-emitters-tails-wings-held-items-chunk-size.md and heeds-armourer-against-the-client-tiles-emitters-run-ahead.md
    title: 'agdb notes: parts'' emitter keys; emitters run ahead when new'
  - id: door-model
    resource: mgv info t_door01 (genericdoors.2da row 0), the installed game, 2026-11-27
    title: 'A stock door''s animations: opening1, closing1, opening2 and others'
---

# Animated objects in the area scene: a proposal

Moonglow Client asked for creatures, doors and placeables in an
`AreaScene` that animate as a server tells them.[^request] It asked for
eight capabilities. The cut between crates is ours to decide. This
proposal answers each of the eight, says where each part lives, and gives
an order to build it in after 5.5.0. M0 (the measures and the client's
readings) and M1 (the player and the pose) are built: see
[Built so far](#built-so-far-m0-and-m1-2026-11-28). M2 (the objects
live in the area) is built too: see
[M2 as built](#m2-as-built-live-in-the-area-2026-11-28). M3 (the cost)
is built: see [M3 as built](#m3-as-built-the-cost-2026-11-28).

**Marks.** *Read* means read in the code at develop `321a1ef2` (the
viewer at `b81b03e`). *Inferred* means reasoned from the code but not run.
*Unmeasured* means a cost nobody has timed yet. The client's finding was
read at its pin, `v5.4.0`. Between `v5.4.0` and `321a1ef2`, mg-area gained
the Player's light (`player_light.rs`, and `View::player` in scene.rs);
mg-preview and mg-render's `anim.rs` did not change
(`git diff --stat v5.4.0 321a1ef2`).

## Summary: the cut

**Accepted by the owner, 2026-11-27, not yet built** (the build comes
after 5.5.0). The owner's rulings: the viewer poses previews through
`Composed` (question 1), and the player and effects live in mg-preview
(question 2).

- **The player** (what plays, in which mode, time, speed, queue, the
  one-shot's end and the model's events) is GPU-free plain state in
  **`mg_preview::play`**. It is the piece the viewer and the area share.
- **Posing with a blend** goes on **`Composed`** in `mg_preview::compose`:
  a per-object `Pose` (locals of the base and of each animated part),
  blended over the new animation's `transtime`, and drawn by the same
  rules as today's `instances`. Worn parts, the torch overlay and held
  items' emitters come along unchanged.
- **Visual effects' rows, hooks and sequences** move from the viewer into
  **`mg_preview::vfx`**, read through `GameData`.
- **The run-time state** of an area's objects is a **`mg_area::Live`**.
  The caller holds it beside the scene, as it already holds the particle
  simulations, and it is keyed by a new **`ObjectKey`** of the caller's.
  `AreaModel`, the values, stays what is saved. `AreaScene` stays the
  shared cache of looks.
- An object with no entry in `Live` is drawn exactly as today: its idle
  animation, at `View::time`.
- No new crate is needed. All of it fits the layering of
  [PLAN §4](PLAN.md#4-architecture) (mg-render, then mg-preview, then
  mg-area), and nothing goes behind mg-area's `edit` feature.

This is the client's shape (b), with one change: the state sits beside the
area, not on `AreaModel`'s objects.

## What is there today (read)

- **Every object stands in its idle animation at the view's one clock.**
  In `scene_hiding`, each shown object is drawn with
  `c.instances(c.idle, object_time(kind, is_static, view), transform)`.
  `object_time` is `View::time`, or 0 for a static placeable or with
  Animations off. The module comment says so too: "Objects stand in their
  previews' idle animation." The area view sets `View::time` from its own
  frame clock (`view.time += dt`, `area_view.rs`).[^area-scene][^area-view]
- **`Composed` is stateless.** It poses from a name and a time:
  `instances(animation, t, transform)`, `emitting(animation, t)` and
  `point_lights_at(animation, t, transform)`. It has no last pose, no
  transition and no queue. It is shared by `Arc` among every object with
  the same look (`Shown`, the `Looks` cache).[^compose]
- **A static idle is posed once** (`idle_static`, `idle_pose`). Any other
  object is posed again every frame, whether it is in sight or not: the
  object loop has no frustum test. Grass's `Sight` carries one
  (`grass_view.rs`). The renderer culls meshes only after posing, while
  it makes bone matrices on the CPU from `Instance::pose`
  (`renderer.rs`).[^render]
- **Particles** are the caller's `HashMap<(usize, usize), Particles>`,
  keyed by `object_place` (kind and `AreaObject::index`, under 2^24)
  and by the shown look's address (`source_key`). `carry_over` moves a
  sim to a neighboring place of the same look. A new sim runs 20 s ahead
  (`PARTICLES_AHEAD`). Sims not seen in a frame are dropped.[^area-scene]
- **The pieces for a blend already exist** in `mg_render::anim`:
  `locals_layers`, `blend`, `compose`, `pose_worn_layers`, and `Binding`
  and `Playing` for animations bound once. `mg_mdl::Animation` carries
  `length`, `transtime` and `events: Vec<(f32, String)>`.[^render]

## 1. Per-object animation set by the caller

**Answer.** `Live::play(key, Play)` takes a name, a mode (loop; once then
a named loop; once then hold the last frame; once then back to idle), a
speed and a start time. `Composed` poses it, blending from the last pose
over the new animation's `transtime`. Supermodel chains and the
standing-idle fallback (`playing`: `pause1` and `cpause1` stand in for
each other) work as now. Doors and placeables play the same way: a stock
door has `opening1`, `closing1`, `opening2` and others.[^door-model]
Blends of two loops by weight come later, in the same `Pose`.

```rust
// mg_preview::play (no GPU, no feature): built in M1 as sketched here
pub enum Then { Loop, Hold, Next(String), Idle }
pub enum Mode { Loop, Once(Then) }
pub struct Play { pub animation: String, pub mode: Mode, pub speed: f32, pub start: f32 }
impl Play { pub fn new(animation: impl Into<String>, mode: Mode) -> Play; } // speed 1, start 0
pub enum Heard { Ended { animation: String }, Event { animation: String, name: String } }
pub struct Player { /* what plays (None: the idle), its time, speed, queue, blend */ }
impl Player {
    pub fn new() -> Player;                  // the idle, from its start
    pub fn play(&mut self, play: Play);      // drops the queue
    pub fn queue(&mut self, play: Play);
    pub fn stop(&mut self);                  // back to the idle, blended
    pub fn set_speed(&mut self, speed: f32);
    pub fn restart(&mut self);
    pub fn pause(&mut self, paused: bool);
    pub fn now(&self) -> Option<(&str, f32)>; // None while the idle plays
    pub fn animation(&self) -> Option<&str>;
    pub fn time(&self) -> f32;               // the idle's too
    pub fn blend_weight(&self) -> Option<f32>;
    pub fn changes(&self) -> u64;            // moves when what plays changes
    /// `find` looks a name up in the model and its supermodels; `None` is the idle.
    pub fn step<'a>(&mut self, dt: f32, find: &dyn Fn(Option<&str>) -> Option<&'a Animation>,
                    heard: &mut Vec<Heard>);
}

// mg_preview::compose (feature render)
pub struct Pose { /* nodes and locals: the base's, then each animated part's */ }
impl Pose { pub fn base(&self) -> &[Mat4]; }
impl Composed {
    pub fn sample(&self, animation: Option<&str>, t: f32) -> Pose;
    pub fn blend(&self, from: &Pose, to: &Pose, f: f32) -> Pose;
    pub fn instances_posed(&self, pose: &Pose, animation: Option<&str>, t: f32,
                           transform: Mat4) -> Vec<Instance>;
    pub fn stance_posed(&self, pose: &Pose) -> Stance;
    pub fn animation(&self, name: Option<&str>) -> Option<&Animation>; // None: the idle
}
```

**As built (M1, 2026-11-28).** Two changes from the first sketch:

- `step`'s `find` takes `Option<&str>`, `None` being the object's idle.
  The `Player` keeps no copy of the idle's name (the look holds it, and
  `set_state` changes it), yet a blend back to the idle needs the idle's
  `transtime`: the caller's lookup answers for it
  (`|n| composed.animation(n)`).
- The `Player` holds no pose: it says how far a blend is
  (`blend_weight`) and when what plays changed (`changes`), and the
  caller keeps the pose it drew last as the blend's start (the example
  in `compose.rs`'s module documentation; `Live` in M2). An object back
  in its idle starts it from its beginning, and a loop with something
  queued plays its round out first: neither was read in the game.

The client's own `Play` has no `start`; `Play::new` fills it (and the
speed) for a literal written without them.

`instances(animation, t, transform)` becomes
`instances_posed(&self.sample(animation, t), …)`: one rule for both.

Two things change in `Composed`:

- Today the mesh state (alpha, self-illumination and vertex keys) is
  played only when `animation == self.idle` (`idle_keys_meshes`). Under a
  playback it must follow whatever plays, or a door or placeable whose
  `open` keys its meshes would play its nodes alone. *Read; how much
  stock content keys meshes in non-idle animations is unmeasured.*
- The transition from the first pose has nothing to blend from. As in the
  viewer, it starts unblended.

**Cost.** Sampling is what happens today. A blend adds one `blend` over
the locals for the length of `transtime`, plus `compose`. That is about
one more pass over the nodes per object while it blends. *Unmeasured.*

## 2. Time stepped by the caller

**Answer.** `AreaScene::step(&self, area, &mut Live, dt) -> Vec<Notice>`
moves every playback by `dt` times its speed. Nothing reads a clock. The
same steps give the same poses, and so the same picture. Particles
already step by the caller's `dt`. `View::time` stays the clock of tiles,
water, grass sway and the objects with no playback.

**Each object's own clock (the client's reading of question 3,
2026-11-27).** In the retail client each creature's idle runs on its own
clock from when it is first listed: two identical creatures listed 0.6 s
apart stay 0.6 s apart (cross-correlation 0.99). So `Live` keeps a time
per keyed object, started at 0 when the object is added, and `step`
advances it. An object in `Live` with nothing playing stands in its idle
at its own time, not at `View::time`. Unkeyed objects (the editor's) keep
`View::time`.

```rust
impl Live {
    /// Starts the object's own clock at 0; called when the caller adds it.
    pub fn add(&mut self, key: ObjectKey);
}
```

```rust
impl AreaScene {
    pub fn step(&self, area: &AreaModel, live: &mut Live, dt: f32) -> Vec<Notice>;
    pub fn scene_live(&self, area: &AreaModel, view: &View, live: &Live) -> Scene;
}
```

```rust
impl Live {
    pub fn play(&mut self, key: ObjectKey, play: Play);
    pub fn queue(&mut self, key: ObjectKey, play: Play);
    pub fn set_speed(&mut self, key: ObjectKey, speed: f32);
    pub fn pause(&mut self, key: ObjectKey, paused: bool);
    /// Back to the object's idle, blended over its transtime.
    pub fn stop(&mut self, key: ObjectKey);
}
```

`step` takes `&self` because it only reads the looks (an animation's
length and events). `scene(area, view)` stays and draws as
`scene_live(area, view, &Live::default())`.

**Cost.** One addition per playback per step. Steps of `0.5 + 0.5` and of
`1.0` give the same poses. They do not give the same particles, which are
simulated in steps, as they are today.

## 3. Stable object keys

**Answer.** Add an optional key of the caller's on objects:
`values::Object::key` and `AreaObject::key`, both `Option<ObjectKey>`.
Every piece of run-time state is keyed by it: the playback, the effects
and the particle sims. The objects' vector may then shift as it does
today, and nothing that plays is lost. Moves (`position`, `rotation`),
re-dresses (`update_objects(at)`) and removals (`remove_object`) keep
their current calls. Objects without a key (every area read from files,
so the editor) keep today's `object_place` and `carry_over`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectKey(pub u64);
impl AreaModel { pub fn position_of(&self, key: ObjectKey) -> Option<usize>; }
impl Live { pub fn forget(&mut self, key: ObjectKey); }
// The particle sims' key, opaque, in place of (usize, usize):
pub struct SimKey(/* tile | object place | keyed object, source | effect, source */);
```

**What the client does without it (its result, 2026-11-27).** At
`v5.4.0`, adding, moving and removing objects at run time works with no
toolset change. This is Moonglow Client's test
`objects_are_added_moved_and_removed_at_run_time` (`mc-scene/tests/shard.rs`,
on a builder's area):
- A move of 1.5 m and 45° redraws all 23 of the object's instances at the
  new place in the next scene, with nothing reloaded.
- `update_objects` adds a creature's parts exactly.
- `remove_object` takes out only that object, and the later indices shift
  correctly.

The client keeps its own map from server id to index, and a counter per
kind for the particle keys. So for the client, `ObjectKey` only saves that
map. What it adds beyond that is a re-dress that keeps the particles (below)
and keys that the playback and effects can share.

**Why a new key rather than `(kind, index)`.** `index` is already the
particles' key, and the client sets it. But it is also the object's place
in its GIT list: `AreaModel::object` finds objects by it, and the editor's
edits address objects through it. It is also capped at 2^24 per kind. The
server's object ids are 32-bit (*not checked against the client's
protocol notes*). Who else reads `index`, besides the scene and
`AreaModel::object`, *was not fully surveyed*. A separate key keeps the
two meanings apart.

**Found (read):** today a re-dress restarts an object's particles. The
sim key's second half is the shown look's address, `carry_over` only
matches the same look, and so a new weapon gives the base a new sim,
which runs 20 s ahead. With keys, the sim of a keyed object's base is
kept across a re-dress when the base model is the same.

**Re-dress and the playback.** The playback survives. If the new look
lacks what plays, it falls back as `playing` does. The base's last pose
is kept for the blend when its node count is the same. Animated parts
that changed start unblended.

**Cost.** One hash lookup per keyed object per frame (`Live` is a
`HashMap<ObjectKey, _>`). `position_of` is a linear search, which a
client may replace with its own map. It costs O(n) per call: tens of
microseconds at most for a few hundred objects *(inferred)*.

## 4. Worn and held parts follow the body

**Answer.** They already do in `Composed`, and they keep doing so,
because `instances_posed` keeps today's part rules:

- parts bound to the skeleton follow the base's pose;
- animated parts (robes, cloaks, wings, tails) play the animation on
  their own nodes at the wearer's scale (`worn_scale`), or their own of
  the name;
- held items' emitters are keyed by their `equip` (`held_at`);
- the torch overlay `torchl` is layered over whatever the base plays and
  over the worn parts' bones, never at rest.[^torch-note][^emitters-note]

What is new is that `Pose` holds the animated parts' locals too, so they
blend with the base and do not snap. A re-dress brings its parts with the
new look (capability 3).

**Cost.** As today, plus the blend of the animated parts' locals while a
transition runs. A part-based creature has few animated parts (a robe or
cloak, wings, a tail). Its body parts follow the base's pose for nothing
extra. *Inferred from `part_pose`.*

## 5. Visual effects on hooks, by the caller's key

*As built in M4, with the size, hook and location rules the client
showed: "M4 as built" below.*

**Answer.** Move the viewer's rows, hooks and sequences into
`mg_preview::vfx`, GPU-free and reading `visualeffects.2da` through
`GameData`. An applied effect is a small set of `Composed` effect models
(loaded and shared by `AreaScene`'s look cache) hung on the object's
hooks:

- the head (`Imp_HeadCon_Node`), the impact (`Imp_Impact_Node`) and the
  root by the target's size (`Imp_Root_{S,M,L,H}_Node`);
- the hook nodes are chosen by model kind (a door's `hhit`, `impc`,
  `grnd`; others' `head`, `impact`, `root` and their suffixed forms);
- turning with the hook where `OrientWithObject` says, the root kept
  level.

Each model has its own `Player` in `Live`, playing impact then duration.
A `D` effect loops its last animation until it is removed. Any other
plays once and is gone. Removal plays `cessation` where the model has one
and drops the rest.[^mgv-stage]

```rust
// mg_preview::vfx (no GPU)
pub struct VisualEffect { /* row, kind F/D/P/B, models by hook, OrientWithObject, sounds, progfx */ }
pub fn row(game: &GameData, row: u32) -> Option<VisualEffect>;
pub enum Hook { Head, Impact, Root }
pub fn hook_node(model: &Model, hook: Hook) -> Option<usize>;
pub fn sequence(model: &Model, kind: char) -> Vec<Play>;

// mg_area
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EffectKey(pub u64);
impl AreaScene {
    pub fn apply_effect(&mut self, gpu: &Gpu, game: &GameData, area: &AreaModel,
                        live: &mut Live, object: ObjectKey, effect: EffectKey,
                        row: u32) -> Result<(), Vec<String> /* models missing */>;
}
impl Live { pub fn remove_effect(&mut self, object: ObjectKey, effect: EffectKey); }
```

The target's size picks the root hook. It is read from the object's look,
not given by the caller (the client's answer to question 8): the look
carries its `appearance.2da` row, so the toolset reads `SIZECATEGORY`
itself, and takes 3 for doors and placeables, as the viewer does.

**Fit with the client (its answers, 2026-11-27).** The client's effect
key, (object id, row), becomes `ObjectKey` plus `EffectKey`.

Effects' particles are keyed by object, effect and source. They must
**not run ahead** when new: `PARTICLES_AHEAD` would spend an impact's
burst before the first frame (*inferred from the code*). Effects' light
nodes join the area's lights. Effect models cast the sun's
shadows in the client (read in M0, open question 7), so they go into the
shadow pass as any object's model does, by their meshes' `shadow` flag. Beams,
projectiles and `progfx` are not asked and not proposed.

**Cost.** Loading happens once per effect model, at application. Each
frame, each live effect model costs one sample (it is small) and its
particles. A heavy effect is particles, which already cost what they
cost. *Unmeasured.*

## 6. Notice of a one-shot's end and of events

**Answer.** `step` returns notices in the order they happened. An event
is reported each time the time crosses it, in `(t0, t1]`, including
across a loop's wrap and several wraps in one long step. A one-shot's end
is reported once, when `Then` takes over.

```rust
pub enum Heard { Ended { animation: String }, Event { animation: String, name: String } } // mg_preview::play
pub enum Notice {                                                                     // mg_area
    Ended { object: ObjectKey, animation: String },
    Event { object: ObjectKey, animation: String, name: String },
    EffectEnded { object: ObjectKey, effect: EffectKey },
}
```

Events come from the model's own `events` (the base's animation, found
through its supermodels). A stock creature's walk-type animations carry
events: `walk`, `run`, `sitdown` and `taunt` four each, `walkinj` eight,
`bow` two. A stock door's have none (`mgv info a_ba`,
`t_door01`).[^door-model] The events' names were not listed. What an
event *means* (a sound, a hit) stays the caller's.

**Cost.** A scan of the playing animation's events per step: a handful.

## 7. Cheap with hundreds animated; still objects not posed again

**Answer.** Three measures, cheapest first:

1. **Still objects are posed once.** A playback that holds its last frame
   (or is paused) keeps its posed instances in `Live` (`Arc`) and reuses
   them until it plays again or its object moves. Static idles already
   share one pose (`idle_static`).
2. **Out of sight, not posed.** `View` gains `sight: Option<Sight>`, the
   frustum grass already uses. An object whose box at rest (`Shown`'s
   bounds, widened by its animated reach) is out of sight is skipped. Its
   playback still steps, because time is not pose.
3. **Posing in parallel, if the measure asks for it.** Poses are
   independent per object. `rayon` is already a workspace dependency.

```rust
pub struct View { /* … */ pub sight: Option<Sight> }
pub struct Usage { /* … */ pub posed: usize }   // objects posed last frame, for tests and timing
```

**Recorded cost.** The budget is 6.94 ms a frame (144 fps). On a
784-tile area, the scene (tiles and objects posed) took 0.5 ms after
October's work, down from 1.2. The area view redraws for animation every
40 ms (`ANIMATION_STEP`), not every frame.[^frames] A client draws every
frame, so its whole scene cost counts each time.

**Measured in M0** (2026-11-28; the table in
[Built so far](#built-so-far-m0-and-m1-2026-11-28)): about 11 µs a
body of parts, 8.5 µs for the game's mix of creatures, linear in the
count. Most of a base's cost is binding its animation to its nodes
again at each call: a cache of the bindings comes before measures 2
and 3.

Sharing one pose among creatures with the same look, animation and time
(as tiles share theirs) works only while they play in step. A client
whose creatures each have their own phase gets little from it, and the
client's reading says the game's do (question 3): sharing helps only
still objects and those listed at once.

## 8. Resources through GameData

**Answer.** Everything loads through `GameData` and its `resman`, as
`AreaScene` already does (`Models::load`):

- 2DA rows (`visualeffects.2da`) through `GameData::table`;
- models through the `load: &dyn Fn(&str) -> Option<Arc<Model>>` that
  `Composed::new` already takes.

Nothing depends on mgv-library. The viewer passes its `Library`'s
`game()` and `|n| lib.model(n)`.

**Cost.** None beyond what is loaded.

## Built so far: M0 and M1 (2026-11-28)

**M0, the cost of posing (measured).** mg-preview's
`posing_stock_creatures_costs_a_frame` (ignored; release, under the quiet
lock): the game's creature blueprints spread evenly over all 1,582 (of
300, 65 have parts) and its 349 bodies of parts, each standing in its idle
at a phase of its own, posed every frame through `Composed::instances`
and drawn at 3440×1440 (4x MSAA, the game's shaders, no tiles, shadows
or particles). Medians of 600 frames, three runs:

| Creatures | Instances | Posed | A creature | Draws encoded | The frame |
| --- | --- | --- | --- | --- | --- |
| 50 of the game's | 134 | 0.38–0.40 ms | 7–8 µs | 0.52 ms | 0.9 ms |
| 150 of the game's | 400 | 1.1–1.2 ms | 7–8 µs | 1.45 ms | 2.6–2.7 ms |
| 300 of the game's | 818 | 2.5–2.7 ms | 8.5–8.9 µs | 3.2–3.4 ms | 5.8–6.1 ms |
| 50 bodies of parts | 404 | 0.46–0.48 ms | 9.5 µs | 0.68 ms | 1.2 ms |
| 150 bodies of parts | 1,198 | 1.5 ms | 10 µs | 1.75 ms | 3.2–3.3 ms |
| 300 bodies of parts | 2,382 | 3.3–3.4 ms | 11 µs | 4.2 ms | 7.6 ms |

The budget is 6.94 ms. The GPU was never what the frame waited for.

- **What changes M3.** 300 bodies of parts are over the budget before
  any tile is drawn: posing takes half of it and encoding the draws
  (2,382 instances) the other half. Of a base's posing, 5.3 µs, binding
  its animation to its nodes again at each call (`anim::pose_scaled`
  through `Playing::unbound`: two maps and a lower-case name for each
  node) is 3.8 µs; with the binding made once it is 1.5 µs. So M3 begins
  with **a cache of the bindings in `Composed`** (by model and
  animation, for the base and the worn parts), which should take posing
  to about half; out-of-sight culling comes next. Parallel posing is
  then needed only if the 300-creature test is still over. **The
  draws' encoding is a cost of its own** (4.2 ms for 300 bodies, each
  pose its own so nothing is instanced): M3 takes it as a renderer item
  beside posing.
- **M1 against M0**, the same test in alternate runs in one quiet hold:
  the same within 0.1 ms everywhere.

**M0, the client's readings** (`client_render/animated_objects.rs`,
2026-11-28; each prediction written in the test before the run):

- **Question 4: the replacement survives every state change**, as
  predicted. A door whose opened1 and opened2 were replaced by `closed`
  opened (state 2, `GetIsOpen` 1) and looked shut. A door whose `closed`
  was replaced by `opened1` looked open at load, showed `opened2` once
  opened, and the opened1 pose again once closed. Chests alike: `open`
  replaced by `close` opened and looked shut, and `close` replaced by
  `open` closed and looked open. Door states: 0 closed. An opener on the
  door's +y side gives 1 (`opened1`), one on its −y side 2 (`opened2`),
  the panel swinging away from the opener. A door opened by a script
  (`ActionOpenDoor` on itself) takes 2, which the prediction did not
  cover. A placeable saves its state as `Animation` (75 open, 76
  closed), not `AnimationState`.
- **Question 7: effect models cast the sun's shadows**, against the
  prediction. A box hung by an effect on an invisible placeable and on a
  badger cast full-dark shadows, gone in the same scene without the
  effect, and also with the model loaded only as an effect. Two things
  were not drawn at all and stay unexplained: the same effect on a
  pillar placeable (the log counts it) and the effects at a location.

**M1, the player and the pose (built).** `mg_preview::play` and the
pose on `Composed`, as in [section 1](#1-per-object-animation-set-by-the-caller)'s
sketch (as built). `Composed::instances` is now
`instances_posed(&sample(..), ..)`, and `stance` is `stance_posed` of
the same sample, so what is drawn, boxed and picked keep one rule. The
mesh state (alpha, self-illumination, vertex keys) follows whatever
plays, not only the idle. `mg_render::anim` gained `locals_scaled`,
`locals_worn`, `locals_layers_scaled` and `locals_worn_layers`, and the
`pose_` functions are composed from them.

- **Pictures unchanged:** 21 of 21 byte for byte, drawn before and after
  by binaries copied out: Chapter1's `map_m1q1a` (an overview and a close
  view) and `m1q3a` at clocks of 1.3 and 2.7 s, each with both shader
  paths (`render_area`'s new `MG_CLOCK`); mg-preview's previews (own and
  game shaders: a cloaked henchman, an armor, a sword, a helmet, an
  armoire); and M0's grid of 300 posed creatures. Two runs before the
  change were also identical to each other.
- **Tests:** `play`'s nine (loops and their events over several rounds,
  split steps against one, an end exactly at the length, then loop,
  hold, the next and the idle, the queue, an animation the model lacks,
  blend weights, pause and speed); `compose`'s `pose_tests` (instances
  are the sample drawn and stances what is drawn; a blend halfway for
  the base and a robe; a player's change drawn blended; the mesh state
  follows what plays) and a documentation example of an object's frame.

## M2 as built: live in the area (2026-11-28)

**What a client calls** (mg-area unless named; the module documentation
of `mg_area::live` has the whole frame as an example):

```rust
pub struct ObjectKey(pub u64);                      // values::Object::key, AreaObject::key
impl AreaModel { pub fn position_of(&self, key: ObjectKey) -> Option<usize>; }
impl AreaObject { pub fn set_state(&mut self, state: u8); }  // state and the look's idle, through AnimationReplace
impl Look { pub fn door(game: &GameData, appearance: u32, generic: u32, state: u8) -> Look; }
#[non_exhaustive] pub enum Notice { Ended { object, animation }, Event { object, animation, name } }
impl Live {                                         // Default: empty
    pub fn add(&mut self, key: ObjectKey);          // its own clock from 0, in its idle
    pub fn forget(&mut self, key: ObjectKey);
    pub fn play(&mut self, key: ObjectKey, play: Play);   // adds it if not added
    pub fn queue(..); pub fn stop(..); pub fn set_speed(..); pub fn pause(..); pub fn restart(..);
    pub fn player(&self, key) -> Option<&Player>;
    pub fn current(&self, key) -> Option<&Play>;    // what plays as asked: mode and speed
    pub fn playing(&self, key) -> Option<(&str, f32)>;
    pub fn contains(..); pub fn len(..); pub fn is_empty(..); pub fn keys(..);
}
impl AreaScene {
    pub fn step(&self, area: &AreaModel, live: &mut Live, dt: f32) -> Vec<Notice>;
    pub fn scene_live(&self, area: &AreaModel, view: &View, live: &Live) -> Scene;
    pub fn particles_live(&self, area, view, live: &Live, sims: &mut HashMap<SimKey, Particles>,
                          dt: f32, camera: Mat4) -> (Vec<ParticleBatch>, Vec<Instance>);
    pub fn ray_hit_live(&self, area, i: usize, ray: &Ray, live: &Live) -> Option<Option<f32>>;
    pub fn bounds_live(&self, area, i: usize, live: &Live) -> (Vec3, Vec3);
}
pub struct SimKey { /* opaque */ }                  // particles' and particles_and_chunks' key
// mg_preview
pub struct Preview { /* … */ pub animation_replace: Vec<(String, String)> }
impl Preview { pub fn replaced_name<'a>(&'a self, asked: &'a str) -> &'a str; }
impl Composed { pub fn play_name<'a>(&'a self, asked: &'a str) -> Cow<'a, str>; }
impl Player { pub fn current(&self) -> Option<&Play>; }
pub fn state_idle(kind: ObjectKind, state: u8) -> Option<&'static str>;
pub fn saved_state(kind: ObjectKind, s: &Struct) -> u8;     // AnimationState, else a placeable's Animation
pub fn placeable_state_of(animation: u32) -> Option<u8>;    // 0, 75 open, 76 closed
```

**How Moonglow Client drives it.** Its `ObjectId` becomes the key
(`ObjectKey(id.0.into())`, set on the values it builds each object
from). Its stand-in's calls map one to one: `Stage::play(id, animation,
mode)` is `live.play(key, Play::new(animation, mode))` (its `Mode` and
`Then` are mg-preview's of the same names, so the swap is the rename the
stand-in planned; asking again for what plays in the same mode is
`live.current(key)`'s mode compared, as its `play` does now);
`Stage::stop` is `live.stop`; `Stage::step(dt)` is `scene.step(&model,
&mut live, dt)`, whose notices it reads; its scene is `scene_live` and
its particles `particles_live`; its pick is `ray_hit_live` and the
anchor of a floating text `bounds_live`. Its own resolution of `run` to
`crun` is in the toolset now (`Composed::play_name`). A door the server
opens: `opening1` (or `opening2`) played `Once(Then::Hold)`; on its
`Notice::Ended`, `set_state(1)` (or 2), `update_objects(&[i])` and
`live.stop(key)`, which blends into the new idle. A placeable whose
state the server gives as the engine's `Animation` takes it through
`placeable_state_of`.

**Decisions made in building it.**

- **`step` poses; `scene_live` draws.** The scene takes `&Live`, so the
  pose a blend runs from is kept by `step` (in `Live`, with the look it
  was made of). A pose of another look (re-dressed since, or a state set)
  is not drawn: the scene samples what plays at its time instead, until
  the next step. A blend from a pose of another look takes what fits
  (`Composed::blend` takes the new pose where node counts differ).
- **The replacement is applied once.** `Preview::idle` stays the
  replaced idle (as the area view has always drawn it), and a play's
  name goes through `Composed::play_name` (`Preview::replaced_name`,
  then a creature model's `c` name). The idle (`None`) is never replaced
  again, so a list that swaps two names (`open` to `close`, `close` to
  `open`) does not swap back.
- **A static placeable stands at its idle's start** whatever is asked,
  as the client plays no animation of one; its time still steps, its
  one-shots still end, and its emitters run on its own time.
- **Particles by key.** A keyed object's simulations are kept by its key,
  the model's number among its looks' and the emitting model's address:
  across shifts of its place, and across a re-dress that keeps the base
  model. Unkeyed objects keep `object_place` and `carry_over`.
- **A loop the look lacks keeps its time running** (a change to M1's
  `Player`, which had stood it at 0). The full corpus found it: an
  invisible creature's base (`invis_cr_030`) carrying a cat as a part has
  no `cpause1`, while the cat does and plays it on the area view's clock.
  Played once, an animation the look lacks still ends at once.
- **Notices in key order.** `Live` is a `BTreeMap`, so the notices of
  one step come object by object in the order of their keys, the same
  each run.
- **Not in M2:** `View::sight` and `Usage::posed` (M3), and
  `Notice::EffectEnded` (M4; `Notice` is `non_exhaustive` for it).

**Pictures unchanged.** M1's 21 pictures (the areas at two clocks with
both shader paths, the previews, M0's grids), drawn by binaries copied
out after M1 and after M2: 21 of 21 byte for byte. And again with
`render_area`'s new `MG_LIVE=1`, which keys every object and draws
through `scene_live` with an empty `Live`: 21 of 21. `MG_LIVE=open`
(every door playing `opening1` and held) drew Chapter 1's tower door
open, with 21 notices heard; looked at. The particles, whose keys M2
changed for every tile and object: `render_area`'s new `MG_PARTICLES=60`
(sixty frames of a thirtieth), the same patch built at the commit before
M2 and after it, Chapter 1's `map_m1q1a` and `m1q3a` (an overview and a
close view, both shader paths, 14,000 to 48,000 pixels of particles
each): 8 of 8 byte for byte. A keyed object's particles are seeded by
its key, so they differ from its unkeyed self's by design: what is
unchanged is every unkeyed object's and tile's.

**Tests.** mg-area's `tests/live.rs` (seven, on synthetic models: an
empty `Live` draws the scene, keyed or not; each object's own clock,
and steps of 0.5 + 0.5 against 1; a door opened, its event and end
heard, set open and blended into `opened1`, and blended shut; a
replaced animation through `set_state` and plays, and a chest's (Q4's
C2: `open` shown as `close`); `run` played as
`crun` and a static placeable standing still; picked and boxed by its
pose; particles kept by key across a removal and a re-dress); `live`'s
unit tests; mg-preview's `states_are_the_idles_they_stand_in` and the
replacement list in `replacements_reach_the_preview`; and the corpus's
`shipped_areas_draw_through_live_as_the_area_view` (`--test areas`):
136 areas and 15,237 objects of the swept modules (1,460 areas,
144,034 objects and 7,964 doors with `MOONGLOW_FULL_CORPUS=1`, run once
by hand), each keyed and not added drawn as the area
view draws it, and each added and stepped 1.3 s in tenths drawn as the
area view's idle at 1.3 s; and every stock door of those areas made by
`Look::door` as read from its GIT.

**For M3 and M4.** Posing moved from the scene into `step`: every added
object is sampled each step, whether it is seen or not, so M3's sight
culling has to cover `step` too (its time still moves; its pose waits),
and its timing test is `step` plus `scene_live`. The binding cache still
comes first. M4's effects key by `ObjectKey` and add
`Notice::EffectEnded`.

## M3 as built: the cost (2026-11-28)

**The target is met.** 300 bodies of parts, each idling at a phase of
its own, posed and drawn at 3440×1440 (4x MSAA, the game's shaders):
the frame was 6.4–7.8 ms before M3 (by the run; M0 measured 7.6): over
the 6.94 ms budget, or under it without margin in the quietest run.
It is 3.3 ms now on the path a game client
drives (`step_seen`, `scene_live`, the draw), 3.8 ms in M0's test.
Parallel posing was not needed: posing 300 bodies of parts takes about
a millisecond now.

Medians of five rounds, the builds alternated in one quiet hold
(2026-11-28, `tools/locks.sh hold quiet`), in ms. *Before* is develop
`b54b1aab`; *s1* adds the binding cache; *s2* the lights' cache too;
*tip* is M3's tip (with the still and unseen skips, which M0's test does
not reach: it poses every creature each frame).

M0's test (`posing_stock_creatures_costs_a_frame`), the frame (posed, the
draws encoded):

| Set | before | s1 | s2 | tip |
| --- | --- | --- | --- | --- |
| The game's mix, 50 | 0.82 (0.31, 0.50) | 0.76 | 0.66 | 0.65 (0.10, 0.39) |
| The game's mix, 150 | 2.42 (1.00, 1.39) | 1.72 | 1.40 | 1.40 (0.32, 1.06) |
| The game's mix, 300 | 5.29 (2.27, 2.99) | 3.57 | 2.84 | 2.87 (0.68, 2.15) |
| Bodies of parts, 50 | 1.06 (0.38, 0.66) | 0.94 | 0.83 | 0.83 (0.14, 0.55) |
| Bodies of parts, 150 | 2.93 (1.27, 1.65) | 2.12 | 1.77 | 1.76 (0.44, 1.28) |
| Bodies of parts, 300 | 6.44 (2.91, 3.50) | 4.40 | 3.80 | 3.76 (1.03, 2.72) |

The client's path (`live_creatures_cost_a_frame`), the frame (stepped,
the draws encoded), and how many were posed at the tip:

| Set | before | tip | posed |
| --- | --- | --- | --- |
| The game's mix, 50 | 0.81 (0.30, 0.49) | 0.49 (0.10, 0.38) | 50 |
| The game's mix, 150 | 2.03 (0.89, 1.09) | 1.45 (0.29, 1.10) | 150 |
| The game's mix, 300 | 4.12 (1.80, 2.19) | 2.85 (0.58, 2.15) | 292 |
| Bodies of parts, 50 | 0.99 (0.34, 0.62) | 0.65 (0.11, 0.51) | 50 |
| Bodies of parts, 150 | 2.72 (1.05, 1.58) | 1.67 (0.34, 1.23) | 150 |
| Bodies of parts, 300 | 5.73 (2.28, 3.21) | 3.26 (0.71, 2.30) | 300 |
| 300, paused | 4.74 (2.17, 2.35) | 2.40 (0.02, 2.16) | 0 |
| 300, the camera near | 2.68 (2.02, 0.49) | 0.78 (0.17, 0.44) | 47 |

An earlier five rounds, on a busier machine and before the lights'
gate took in parts that their node's transform carries, ran higher on
every build (300 bodies of parts: 7.77, 4.84, 3.93 ms in M0's test,
6.53 before and 3.97 at the tip on the client's path) and in the same
order. The game's mix at 300 had 8 creatures wholly out of the
camera's sight.

**What cost, and what was done.** Stacks of M0's test were sampled
(`eu-stack` over the test's thread: this machine's
`perf_event_paranoid` of 2 keeps `perf` and `samply` out). Before M3,
binding each animation to its model's nodes at every call (`Nodes::of`:
two maps, a lower-case name for every node) was a third of the frame;
encoding the draws was 58% of it, and of that, choosing the lights
again for nearly every mesh was the largest part.

1. **A cache of animation bindings in `Composed`.** Each placed model
   keeps its bindings (`Placed::bindings`, by the animation's address and
   a worn part's wearer's scale), made once by `anim::Binding::scaled` and
   `anim::Binding::worn`, which bind exactly as `locals_scaled` and
   `locals_worn` did (a test compares the poses). Posing 300 bodies of
   parts went from 2.9–3.5 ms to 1.1–1.2 ms (by the run).
2. **The draws' encoding: the lights chosen again for every mesh that
   moves with a node.** 300 bodies of parts are 2,382 instances and
   6,521 draws, and 6,388 meshes chose their lights anew every frame
   (`Drawn::lights_chosen`). A part hung from a node of its body (a
   weapon, a head, a robe's pieces) is not skinned: the lights' cache
   knew it by its own ball, which moves every frame of an idle.
   `ReachCache::moving` now gives such a mesh its coarse ball once its
   own has moved since the frame before, as a skinned mesh already had
   (the lights still chosen for its own ball: the decision of
   2026-11-24, `coarse_ball`). Any instance's mesh counts but a tile's
   or grass's, so a part carried by its node's transform, with no pose
   of its own, counts too (a test holds it); a still mesh and every
   mesh in a renderer's first frame keep their own ball (a still one
   but for a frame after the scene's meshes shift: see the decisions),
   so a picture drawn once is drawn as before. Nine meshes a frame choose their
   lights afterwards, and the encoding at 300 bodies went from 3.30 ms
   to 2.77 ms (M0's test, s1 to s2). What is left of
   the encoding is the cost of each draw (about 0.4 µs a draw):
   wgpu's recording of the pass, the game's draw values
   (`GameShaders::push`), a model's surfaces looked up for each
   instance, the uploads. Nothing more is instanced, since each pose is
   its own. Fewer draws (posed meshes instanced with their bones in a
   storage buffer) would cut it further, but the target is met without
   that.
3. **Still playbacks posed once.** `step` keeps an object's pose when
   what it plays and its time are the same as at the last step and no
   blend runs (paused, held at a one-shot's end, a static placeable,
   whose time is always its idle's start). `Composed` keeps its idle's
   start, posed once (`start_pose`): what holds still is drawn in it (a
   view that does not animate, a static placeable, an object out of
   sight).
4. **`View::sight` and `AreaScene::step_seen`.** An object whose box as
   it stands, grown to twice its size for what its animations reach,
   is wholly out of the camera's sight is not posed. It **stays in the
   scene**, so its shadow still falls into view: the sun's shadow plan
   takes every instance as a caster, whatever the camera sees. A keyed
   object keeps the pose of its last step in sight, its time, lights
   and emitters running on, and is posed where it then is once seen; an
   unkeyed one is drawn at its idle's start. `step_seen` is a sibling of
   `step` (`step` is `step_seen` with no sight), so M2's signature stays.
   The area view passes no sight: it poses its objects only every 40 ms.
5. **`Usage::posed`**: the objects posed anew by the last step and by
   the last scene (not those drawn from a step's pose, nor those out of
   sight).
6. **The timing test.** M0's test (mg-preview's
   `posing_stock_creatures_costs_a_frame`) gained `POSE_SETS` and
   `POSE_DRAWN`, and the client's path has its own:
   `live_creatures_cost_a_frame` (mg-corpus-tests, `--test areas`, run
   by hand): the same creatures, keyed and added to a `Live` one after
   another, and each frame `step_seen`, `scene_live` and the draw; then
   300 bodies of parts paused, and with the camera near.
7. **A time kept for days.** Only one time grew without bound: a loop
   the look lacks, which M2 kept running for the parts that have one of
   the name. A playback is now timed by the first animated part that
   has the animation where the base has none (`Composed::timed_by`:
   `invis_cr_030` carrying `c_cat`), so its loop comes round where the
   part's does. A loop no model has is taken back by `play::REBASE`
   (an hour) each time it reaches one. Tested over three days of steps:
   each event heard once, and a frame's step still moving the part a
   frame on.

**Decisions.**

- **Out of sight stays drawn** (above), rather than being left out of
  the scene: leaving it out would lose its shadow, and the renderer
  culls its meshes from the main pass anyway.
- **A one-shot that only a part has now lasts the part's length**
  (a change to M2, through `timed_by`), where it ended at once.
- **A mesh's place is its number among the scene's meshes**, counted
  before the camera culls, so it stays as the camera moves. It shifts
  when an object is put in or taken out ahead of it, when a model's
  textures finish reading, and when a sky fade begins or ends. For that
  one frame, a still mesh that comes to a place another mesh had is
  taken for moving: its coarse ball's choice, made for its own ball
  unless another mesh in the same coarse ball chose first. The next
  frame it is known by its own ball again (the render test holds it). A
  shift-proof check would take a hash lookup for every moving mesh in
  every frame, about 0.2 ms at 300 bodies, for a choice that is wrong
  only at a light's cutoff and only for a frame.
- **The lights' coarse ball for meshes a node carries** keeps the
  accepted trade-off of the skinned ones: while a mesh drifts within
  its coarse ball (0.25 m), a light at its cutoff that reaches only the
  drifted ball is not added, and two moving meshes in one coarse ball
  share the first one's choice.

**Pictures unchanged.** At M3's tip, against M1's 21 pictures: 21 of
21 byte for byte, and 21 of 21 through `scene_live` (`MG_LIVE=1`). The
particles against the build before M2: 8 of 8. The doors drawn open
after 60 steps (`MG_LIVE=open`) against M2's: identical. And what the
lights' cache keeps from frame to frame: `render_area`'s new
`MG_LIVE_FRAMES=1` has one renderer draw each of the 60 steps' scenes
before the last, against a renderer drawing the last at once, for
Chapter 1's two areas (an overview and a close view, both shader paths,
lit): 8 of 8 byte for byte.

**Tests.** mg-area's `tests/live.rs`: `what_holds_still_is_posed_once`
(paused, held, a static placeable, posed again once asked),
`what_is_out_of_sight_is_not_posed_and_stays_drawn` (a narrow camera:
the one out of sight kept as it was and still drawn, its time running
on; the unkeyed one at its idle's start) and
`a_time_kept_for_days_stays_fine` (three days of quarter-hour steps: a
loop's events each heard once, a part-timed idle within the part's
length, and four frames' steps moving it a frame each). mg-preview's
`bindings_and_the_idle_s_start_are_made_once` (the poses equal to the
unbound ones, each binding made once, the start pose kept) and
`a_loop_the_model_lacks_is_taken_back_by_an_hour`. mg-render's
`a_mesh_its_node_carries_takes_its_lights_as_chosen` (chosen at the
first frame and once by its coarse ball, the picture after eight frames
equal to a fresh renderer's, a still mesh and a tile by their own
balls, a part its node's transform carries by its coarse one, and an
object put in ahead of a still one, the picture a fresh renderer's). The corpus's `shipped_areas_draw_through_live_as_the_area_view`
passes over the whole install with `timed_by`.

**For M4.** Effects key by `ObjectKey` and add `Notice::EffectEnded`,
and an effect's model out of sight follows the same rule (not posed,
still drawn). The area view's own clock (`View::time`, counted from
when its tab opened) is an `f32` too: a tab kept open for days loses
its grain as the player's time did. That is the caller's clock, not
M3's.

## M4 as built: effects (2026-11-28)

**The API.** A visual effect is applied by the caller's keys and lives
in its `Live`, beside the objects:

```rust
// mg_preview::vfx: rows, hooks and sequences, GPU-free.
pub fn row(game: &GameData, row: u32) -> Option<VisualEffect>;
pub fn table(game: &GameData) -> Vec<VisualEffect>;      // rows with a model
pub fn light(game: &GameData, fx: &VisualEffect) -> Option<(String, String, bool)>;
pub fn hook_node(model: &Model, target: Target, hook: Hook) -> Option<Option<usize>>;
pub fn sequence(has: &dyn Fn(&str) -> bool, kind: Kind, fired: bool) -> Vec<Play>;
pub fn lasts(has: &dyn Fn(&str) -> bool, kind: Kind, fired: bool) -> bool;
impl VisualEffect { pub fn root_for(&self, size: u32) -> Option<&str>; pub fn models(&self, size: u32) -> Vec<(Hook, &str)>;
                    pub fn model_at_location(&self) -> Option<(Hook, &str)>; }
pub enum Applied { Kept, Instant, AtLocation }

// mg_area
pub struct EffectKey(pub u64);
pub enum EffectDuration { Instant, Lasting }
impl AreaScene {
    pub fn apply_effect(&mut self, gpu, game, area, live: &mut Live, object: ObjectKey,
                        effect: EffectKey, row: u32, duration: EffectDuration)
                        -> Result<Vec<String>, EffectError>;
    pub fn apply_effect_at(&mut self, gpu, game, live: &mut Live, effect: EffectKey,
                           row: u32, at: Mat4) -> Result<Vec<String>, EffectError>;
}
impl Live {
    pub fn remove_effect(&mut self, object: ObjectKey, effect: EffectKey);
    pub fn remove_effect_at(&mut self, effect: EffectKey);
    pub fn effects(&self) -> impl Iterator<Item = (Option<ObjectKey>, EffectKey, u32)>;
}
Notice::EffectEnded { object: Option<ObjectKey>, effect: EffectKey }
```

**How a client drives it.** On the server's word that an effect was
applied to an object, `apply_effect` with that object's key, a key of
its own for the effect (the game's effect id fits), the row and its
duration type (`EffectDuration::Instant` for `DURATION_TYPE_INSTANT`,
`Lasting` for a temporary or permanent one, which the client removes
itself when its time is up; since 2026-11-28); at a location,
`apply_effect_at` with where and how it is turned (one model of the row
drawn there: the head's, else the impact's, else the ground's). Both give
the names of models the row names that could not be loaded; the effect
is applied with the rest. Removed on the object, `remove_effect`: a
model with a `cessation` plays it, the others go at once. Then nothing
new: each frame's `step` (or `step_seen`) moves the effects on with the
objects and pushes `Notice::EffectEnded` once an effect is gone (a fired
one by itself, a kept one after its removal), and `scene_live` and
`particles_live` draw them, their models where their object's hooks
stand this frame. Forgetting an object (`Live::forget`) drops its
effects. An effect's particles start with it (no run-ahead, where an
object's emitters run 20 s ahead as they are first seen). A lighting
effect (its `ProgFX_Duration` a `progfx.2da` row of type 4) lights its
object while it lasts, at a creature's `headconjure` as a held light
is, at another object's origin; none at a location. Effect models cast
the sun's shadows where Creature Shadows is on, each mesh by its own
`shadow` flag (question 7).

**What the client showed, and changed from the viewer's rules** (six
client readings beside Moonglow's pictures; [findings](findings.md),
"Visual effects: sizes, hooks and effects fired"):

- **The size's column:** a large target's `L`, a huge one's `H`, either
  `M` where its own is empty; every other size `M`. `S` is never read.
  The viewer took each size's own column only, so a small creature lost
  the elemental shield the client draws.
- **Hooks by their exact names, by the target's kind:** a placeable's
  `<name less 4>_ground`, `_impact`, `_head_hit`; a creature's `head`
  (else `headconjure`, `head_g`) and `impact`, its ground at its
  origin; a door's nodes ending `hhit`, `impc`, `grnd`. A missing hook
  draws no model (the viewer matched name endings and fell back to the
  origin, drawing the shield on two pillars the client leaves bare).
  Read in the client: a placeable's exact `_ground`, a creature lacking
  `impact` (the parrot), a door's `grnd`. Taken by analogy, not read: a
  creature's names whole rather than by ending (the parrot has no node
  ending `impact` to tell them apart), `head` before `headconjure`, a
  placeable's `_impact` and `_head_hit`, a door lacking its hook.
- **Kept or fired:** a row of `D`, `B` or no `Type_FD` on an object is
  kept (impact, then `duration` looped); `F` and `P` are fired (the
  Lexicon's word, not read: batch 2's were applied as instant). At a
  location every effect is fired: a model with an `impact` plays it,
  stands held at its end 3 s (`FIRED_HOLD`, read in the client as 2.9
  to 3.0 s by a clock in the picture, whatever the impact's length), and goes with its particles;
  one without stays (`vfx::lasts`) until `remove_effect_at`. (A row of
  two models at a location, one on the ground with an impact and one on
  the impact node with only a duration, drew the second alone in the
  client; Moonglow draws both: filed in [deferred](deferred.md).) This is
  why M0's effects at a location were not seen. (M4 had read "plays it
  and goes": the pictures were timed from the first, not from the
  effect.)
- **Kept particles by their flag:** `inherit_local` particles go with
  their object but not with the node an animation moves, `inherit`
  ones turn with the node too (the shield's ring, whose dummy turns,
  glows evenly as shipped and shows two spots going round with
  `inherit`). `Particles::update` moves `inherit_local` particles back
  by the node's change in the model each step, so a still emitter is
  untouched (with both flags, not read, `inherit` is taken). M4 had
  read the three flags as alike and drawn every kept emitter as
  `inherit`; the change is to `inherit_local`'s: in the install 382
  emitters on a node some animation moves (412 `inherit` ones keep
  their behavior); at rest or in an effect's `duration`, 167 emitters
  of 45 models: 41 effects', the invisible stalker's, shadow's and
  shadow fiend's (`pause1`), and `px2_g01`'s (`on`).
- **A gone model's particles** (the owner's ruling, as the client
  showed it): `Notice::EffectEnded` comes as the effect's last model
  goes. A model removed with a `cessation` plays it and goes, and its
  particles go on under a key the effect no longer owns, born no more
  (`Particles::stop`), drawn until the last has died (at most 30 s,
  `LEFTOVER_LONGEST`): `remove_effect` does not cut them (the
  shield's were seen 1.4 to 2.4 s after, past its 1 s cessation).
  `Live::leftovers` counts them. A model removed with none, or a fired
  one that has stood its while, takes its particles with it, as the
  client's did.
- **A `D` row applied to an object as `DURATION_TYPE_INSTANT`** stands
  as a fired one does, its impact and 3 s (with no impact, 3.4 to 4.4
  s, as long as one with a 1 s impact). The API takes no duration type;
  a client that gets such an effect removes it itself.

**The row sweep** (`effects_sweep.rs`, the whole install with
`MOONGLOW_FULL_CORPUS=1`): 10,100 rows, 773 labeled (Duration 501,
Instant 245, Beam 21, Projectile 6), 503 with a model and 39 lighting
effects; every one of the 503 applied to a medium creature, a small
one, a placeable and a location (2,012 effects), stepped and drawn with
its particles (95,764,608 particle vertices in all, at most 4 models at
once, since fired models stand 3 s after their impacts), a kept one
removed after 2 s: every one ended, and every cessation's particles
lived out and were let go. One model named is nowhere in the install
(`vdr_light`); the longest to play out is `VFX_IMP_CLOUD` (19.7 s, of
which 3 s standing after its impact).

**Pictures unchanged where no effect is applied:** M1's 21 pictures and
M3's through `Live` (the 8 with particles, the doors open) are
byte-identical to the M3 build's, and the area view's frames
(`MG_LIVE_FRAMES`) too, at the branch's tip after develop was merged.
After the follow-up (kept particles by their flag, fired models' while)
they are again. Those pictures simulate particles with the objects'
clock held, so they show only that a still emitter is untouched; what
changes where a node moves is the effects' pictures (the shield's ring
whole, as the client's) and mg-render's
`particles_stay_in_the_model_as_its_animation_turns_their_emitter`.

**The area view's clock.** `View::time` was the time since the tab
opened, an `f32`. The view keeps it as an `f64` now and gives the scene
`time mod play::REBASE` (an hour), as the player's time is rebased, so a
tab open for days keeps its grain and the first hour's pictures are
unchanged; the model view's clock wraps at the hour too. Tests:
`the_area_view_s_clock_kept_for_days_stays_fine` and
`the_model_view_s_clock_stays_within_the_hour`.

**Tests.** mg-preview's `vfx` tests (rows through `GameData`, the size
rule, hooks by kind and name, sequences kept and fired); mg-area's
`tests/effects.rs` (an effect on its hook through its `cessation`;
turned as its row says, the size's column and a missing hook; an
instant one ending by itself with its particles begun with it; a
lighting effect and shadows; a duration effect fired at a location);
the corpus sweep; and the six client readings (by hand).

**For M5 (the viewer).** Drop mgv-stage's `vfx.rs` rows, hooks and the
effect branch of `subject.rs`'s `default_sequence` for
`mg_preview::vfx` (`row`, `table`, `hook_node` with a `Target`,
`sequence`, `lasts`, `light`) and `play`, taking over the rules the
client showed: `root_for`'s `M` fallback and no `S`, hooks by exact
name and none drawn where missing, fired effects at a location. Its
`clip` of an effect alone (no target) is a location's: fired. A
`Preview` literal without `..` adds `size`.

## Dangly meshes in Composed (2026-11-28)

**The ruling (owner, 2026-11-28): "Viewer M5 dangly: b, Engine adds
swing to Composed".** Dangly meshes (hair, robes' panels, tails, beards)
swing in `Composed` by the rule read on test strips in the game client
(no cape, hair, robe or tail was measured: they were looked at in one
run of the game's own creatures, where no swing could be told at that
distance), so the model and
blueprint previews get them from one place, `Live` offers them to a
game client, and the viewer's M5 drops its own. The area view swings
none: it draws without `Live` (corrected 2026-11-29; this read as if
it did). Whether it should is ruled "no for now" ([deferred](deferred.md),
"Settled").

### The client's rule

Three client batches settled it (`client_render/dangly.rs` in
mg-corpus-tests, 2026-11-28, 89.8193.37). The probes are strips of
eleven rows of vertices hung from a node, which each placeable's
`default` animation moves. A patched `inc_standard` paints each row's
place in the world into the picture. A probe running east at a steady
speed paints the time since the last step.

| What | Predicted (the wiki, the old approximation) | Seen in the client |
| --- | --- | --- |
| A constraint's sense | 0 fixed, 255 free | 0 **and** 255 fixed. Between them, the higher the constraint the less a vertex strays and the stiffer its spring. |
| How far a vertex strays | `displacement` × 0.5 m × c / 255 | `displacement` × (1 − c / 255) m. Steps of 0.6 m at displacement 0.5: c 64 lagged 0.35 m, c 127/128 0.22, c 192 0.06 to 0.09 behind, 0.13 ahead (predicted by the rule: 0.37, 0.25, 0.12). |
| `period` | the spring's angular frequency | **Damping**. `p2` swings on, `p4` overshoots once, `p8` barely passes its anchor. |
| `tightness` | damping (ratio tightness / 10) | **Stiffness**. `t8` beside `a` (tightness 2): a ratio of two searched optima on one row, 2.05 at 30 and 2.03 at 60 (recomputed by the pipeline). `t05` goes one or two pixels past and back (recomputed by the pipeline). |
| Constraint and speed | none | The higher, the sooner back: past the anchor at about 275, 140 and 90 ms for c 64, 127 and 192 (west: 274, 139 and 94, east 312, 166 and 94: the spread between sides ±20 ms, computed from 312 − 274 over 2 and 166 − 139 over 2; recomputed by the pipeline; the times' lateness: below). Stiffness ∝ c. |
| World motion | swings it (simulated in the world) | **None could be told:** in none of 150 pictures (131 clocks) could a swing be told, and one of up to 0.041 m could hide. One strip worn as an effect's root, one walking speed, 30 frames a second, one stop and one turn (which falls between two pictures). That a creature's own dangly parts don't swing by walking is inferred. The strip, worn by a walking bandit, was up to 0.078 m from its marker in the table, the whole strip read apart from it alike at all rows (cause inferred: the reader's). Moonglow swings a mesh by its node's moving in the model alone. |
| Frame rate | none | The strips move at every present, including two with the same world clock. The length of a step has a lower and an upper bound in the fitted rule below. |
| ASCII or compiled | the same | `g` against `gb` at 30 only, rows 0–2 and 5–10: median 0.008, largest 0.0275 m; 249 of 2,700 pairs are over a pixel (recomputed by the pipeline). `ab` and `a` not compared. |

The first batch read the old sense backwards. Its strips (0 at the top,
255 at the foot) swung in the middle with both ends still. The limits
batch's strips of one constraint throughout (`u0` to `u255`) settled it.

The game's own models agree with this rule. Antoine's beard and bangs
have 0 at the root and up to 225 at the tips, and the manticore's hips
have 200 to 240 on the body. Most of the 7,444 stock dangly meshes are
foliage at displacement 0.3, tightness 1, period 0.8. Body parts and
creatures have reaches of 0.02 to 0.1 m.

### Moonglow's rule (`mg_render::dangly`)

Each vertex of constraint 0 < c < 255 is a damped spring anchored where
its node carries it, in the **model's** space. Its values:

- **Reach**: `displacement` × (1 − c / 255) m.
- **Stiffness**: `STIFFNESS` (64) × `tightness` × c / 127.5 s⁻², at
  most `STIFFEST`² (120²).
- **Damping**: `DAMPING` (1.5) × `period` per second.

Constraints of 0, of 255 and above, and of no number are fixed, and are
not simulated. These coefficients are estimates from test strips.

#### Frame counts and swing at the limit, December 19, 2026

The world clock repeats within a pair of frames under the game's limiter.
Counting its changes missed half the pictures. An observer on the private
X display followed the game's window with XDamage and Present. With limits of
30, 60 and 120 it saw 804, 1,452 and 3,302 frames. A strip can move in both
pictures of a pair even when the clock advances by 31 ms and then zero.
With vertical sync at 60, 2,430 samples took 40.48 s.

To read the center of a partly hidden strip, the test shader subtracts
the distance from its center given by the texture coordinate. A full
turn of the red channel is one meter. One count is about 3.92 mm.
The old single west reading at constraint 127 therefore no longer sets
the target. In the run limited to 60, the peak was about 0.17 m at
127 and about 0.12 m at 192. With steady vertical sync at 60 the two
directions gave 0.129 and 0.133 m at 127. The time between frames
matters even at the same nominal rate.

For each positive finite frame, take the elapsed time bounded to
12.8–34.7 ms. Update velocity from the spring and damping, then
advance with the new velocity. Divide the step for stiff or heavily
damped springs to keep it stable. At the reach, bound the position
and keep the velocity. Removing the outward speed there brings a
vertex back too soon. No step elapses while paused.

The table gives root mean square position error in millimeters against
the client, replaying the marker's movement with `Dangly::update` and
reading the vertices with `apply`. Each row combines the samples from
its probes. The previous rule used 180 and 2.4 and steps up to 1/120 s.
The first eight runs informed the fit. The last four were held back.
The numbers in the names are frame limits. Sync and HalfSync are the
steady 60 and 30 Hz runs.

| Client run | Positions | Previous (mm) | Fitted (mm) |
| --- | ---: | ---: | ---: |
| `limits60` | 2,704 | 40.45 | 1.60 |
| `limits120` | 2,800 | 19.43 | 1.59 |
| `limits30` | 2,640 | 95.90 | 1.53 |
| `limitsSync` | 2,704 | 84.68 | 1.63 |
| `stripsSync` | 3,380 | 91.22 | 2.49 |
| `strips60` | 3,370 | 40.76 | 2.58 |
| `strips30` | 3,300 | 82.85 | 2.55 |
| `strips120` | 3,500 | 20.65 | 2.12 |
| `strips90` | 3,430 | 19.52 | 2.50 |
| `limits144` | 2,864 | 49.45 | 6.55 |
| `stripsHalfSync` | 3,330 | 79.75 | 2.71 |
| `limitsHalfSync` | 2,664 | 90.74 | 1.62 |

These are measurements of strips. They do not establish how a particular
cape or hairstyle swings. We did not measure area wind. The preview passes
no wind and the area view still draws without swing. The mesh stays fixed
for period at least 60 or nonpositive tightness. Offsets within 0.2 mm
of rest need no vertex upload.

#### Earlier estimates, November 2026

The following is the evidence used for the previous constants. Its
inference about frame counts and the uncertainty about the reach are
superseded by the December runs above.

The reach and the exponent of c come from `limits30`, a run limited to 30.

- **The exponent of c** (stiffness proportional to c): a grid of four
  (0.5, 1, 1.5, 2) on `limits30`, 1 best (errors 0.1252, 0.0742, 0.0968,
  0.1766, the last at w's edge; its readings at 127 are 0.02 off the raw
  ones at 4 of 15; recomputed by the pipeline).
- **The reach**, `displacement` × (1 − c / 255): settled by eye against
  the peaks. The searches took it as given.
- **`p8` (damping) and `t8` (stiffness)** ended at the edge of that grid
  (w to 26.5, d to 14.5) at 60, history since the wider search (below;
  none of its results ends at an edge: recomputed by the pipeline).
- The three search scripts are kept outside the repository.

Beside the client's readings:

| Reading, the limiter at 60 (the client's times ±36 ms, and late: below) | Client | Moonglow (`a_step_swings_as_the_client_s_does`) |
| --- | --- | --- |
| Most behind after the step | 0.11 to 0.19 m at 69 ms | 0.25 m at 33 ms |
| First past the anchor | between 69 and 212 ms | 117 ms (100 ms: not yet) |
| Most ahead | 0.11 m at 212 ms | 0.13 m at 183 ms |
| Behind again | 0.04 m at 356–422 ms | 0.06 m at 350 ms |
| At rest | from 500 ms | within 0.015 m from 700 ms |

The reader's pixel is 72 ms (±36) and its times read late by about 10 to 35 ms in the runs limited to 30; at 60 the lateness isn't known (-6 to +56).
(The pixel: 1 / 0.3 of a 0.0215 m pixel, 71.7 ms, computed; recomputed by the pipeline.)
This holds for every time here, the crossings included.

**What the pictures changed at.** Under the limiter at 30 the client's
pictures changed about 15 times a second (1 / 66.7 ms, computed from its
steps of 66 and 67 ms), at 60 about 31, inferred: the steps there are 65,
97, 162 and 227 ms, 2, 3, 5 and 7 times 32.4, and no step of 32.4 is in
the table (the least is 63); 31 is 1 / 32.4 ms, computed (the steps:
recomputed by the pipeline). All 339 of 339 neighboring pictures of
equal clock are identical, the 60 run's strips 163 of 163 (recomputed by
the pipeline; the agent had compared 94). Whether the springs stepped so
isn't known, and a factor of two hangs on it.

In the run limited to 30 the strip swung slower by the clock than in the one at 60 (probe `a`, row 5: first crossing about 212 against 134 ms, second about 565 to 644 against 278 to 356, each ±36 ms, and late as below; the searched rates' ratio is 1.95). RUN, tables, one run each (recomputed by the pipeline). That the game's swing depends on its frame rate, and not on the time passed, is inferred.

**The wider search, the optima at ramp 34 ms, lateness 0** (w the angular frequency, d the damping, both s⁻¹, on
row 5, constraint 128; rates as found at each run's
limiter, the constants beside them at 60 as they are and at 30 halved, a
frame at a time). Read in a table kept outside the repository; the points and ranges, row 5's rms
(present and wide): recomputed by the pipeline.

| Limiter | Probe | Wide point w, d | Within 10%: w; d | rms, wide | rms, present |
| --- | --- | --- | --- | --- | --- |
| 60 | `a` | 18.5, 10.5 | 18.0–18.5; 10.0–11.0 | 0.0078 | 0.0112 |
| 60 | `p2` | 17.0, 4.5 | 16.5–17.0; 4.0–5.0 | 0.0232 | 0.0478 |
| 60 | `p8` | not determined (20.5, 20.5) | 19.5–22.0; 18.0–24.5 | 0.0120 | 0.0132 |
| 60 | `t05` | 9.0, 10.0 | 8.5–9.0; 9.0–10.0 | 0.0081 | 0.0122 |
| 60 | `t8` | 37.5, 11.0 | 37.5–38.0; 10.5–12.0 | 0.0102 | 0.0118 |
| 60 | `d025` | 18.0, 7.0 | 17.0–19.0; 6.0–8.5 | 0.0168 | 0.0185 |
| 30 | `a` | 9.5, 4.5 | 9.5; 4.5–5.0 | 0.0209 | 0.0207 |
| 30 | `p2` | 9.0, 2.5 | 9.0; 2.5 | 0.0361 | 0.0490 |
| 30 | `p8` | not determined (10.5, 9.5) | 9.5–12.5; 7.5–15.0 | 0.0310 | 0.0350 |
| 30 | `t05` | not determined (5.5, 8.5) | 4.5–7.0; 5.5–14.0 | 0.0356 | 0.0425 |
| 30 | `t8` | 19.5, 5.5 | 19.0–20.5; 4.5–7.0 | 0.0454 | 0.0465 |
| 30 | `d025` | 9.0, 2.5 | 9.0; 2.0–3.0 | 0.0303 | 0.0372 |

The searches took as given: only west strips (`fit3` skips the east ones),
row 5, the reach `displacement` × (1 − c / 255), the anchor's step ramped
over a fixed 34 ms at both limiters (min(t / 0.034, 1)), a hard stop at
the limit that zeroes the outward velocity, 1/600 s integration and, in
`fit3`, a stiffness proportional to c.

The search depends on an assumed ramp and time shift (`a` at 60: w 16 to
21 over ramps 0 to 67 ms); no ramp can be told best; the ratio between
the two runs is about 2, between 1.6 and 2.4 by what is assumed; at 30
the fits improve when the read times are moved later, the opposite of
correcting the measured lateness (run); that the pictures run ahead of
the model is inferred, and the cause is unknown.

The ratio of the searched optima of `t8` and `a` on row 5 is 2.05 at 30
(19.5 / 9.5) and 2.03 at 60 (37.5 / 18.5) (recomputed by the pipeline).

**The present constants** on row 5 have the rms above; the largest miss is
`p2`'s: 0.048 against the search's 0.023 at 60 (recomputed by the
pipeline). On the clean rows the search did not use (rows 1, 2 and 6 to 9,
the means over the six probes) the rms is 0.020 at 60 against the
per-probe search's 0.016 and 0.057 for a strip that never moves; at 30,
0.039 (a frame at a time) against 0.038 and 0.082 (recomputed by the pipeline).
Stepped by time, as Moonglow steps, the present constants'
rms there at 30 is 0.068: the runs' ratio (recomputed by the pipeline).
`p2`'s at 60 is 0.027 to 0.054, the search's 0.017 to 0.029 (recomputed
by the pipeline).

**The mask.** Rows 3 and 4 of every strip but the time probe and `ab` are ground
in the pictures (row 3: 7.8 to 11.2% of their pixels are the strip's, row 4: 4.1 to
10.1%, the others 94.7 to 100%): the rows read are 0 to 2 and 5 to 10
(recomputed by the pipeline).

### The API

```rust
// mg_render::dangly: the viewer's own code, kept (same names, structure, API)
pub const STIFFNESS: f32;  pub const DAMPING: f32;  pub const SHOWN: f32;
impl Dangly {
    pub fn new(model: &GpuModel) -> Dangly;
    pub fn update(&mut self, dt: f32, pose: &[Mat4], transform: Mat4, wind: Vec3); // model space: transform the identity
    pub fn apply(&self, state: &mut MeshState, pose: &[Mat4], transform: Mat4);    // the same transform
    pub fn settle(&mut self);           // new: start again on the anchors
    pub fn swung(&self) -> bool;        // new: some mesh beyond SHOWN (what apply writes)
    pub fn last_offset(&self) -> f32;   // new
    pub fn moving(&self) -> bool;  pub fn max_offset(&self, pose: &[Mat4], transform: Mat4) -> f32;
    pub fn is_empty(&self) -> bool;
}

// mg_preview::compose
#[derive(Debug, Clone, Default)] pub struct Swing { .. }   // the caller's, per object
impl Swing { pub fn swung(&self) -> bool; pub fn settle(&mut self); pub fn max_offset(&self) -> f32; }
impl Composed {
    pub fn swings(&self) -> bool;                                          // any dangly mesh
    pub fn swing(&self, swing: &mut Swing, pose: &Pose, dt: f32, wind: Vec3);
    pub fn instances_swung(&self, pose: &Pose, swing: &Swing, animation: Option<&str>,
                           t: f32, transform: Mat4) -> Vec<Instance>;     // instances_posed + the swing
}

// mg_area
impl Live { pub fn swing(&self, key: ObjectKey) -> Option<&Swing>; }
```

**Who drives it:**

- **`Live`** holds a `Swing` per object (`Entry::swing`), beside its pose.
  `step_seen` steps it with the pose it draws.
  - A playback holding still steps it only while it is swung, to rest.
  - Out of sight, it settles.
  - `scene_live` draws through `instances_swung`.
- **Effects** hold one per model (`EffectModel::swing`), stepped with the
  model's own animation.
- **The model view** holds one for the composed preview. A single model
  keeps its own `Dangly`.
- **An unkeyed object** (the area view without `Live`) never swings, and
  is drawn as before.
- **The client (Moonglow Client)** gets it through `Live` with no change
  to its calls.
- **The viewer** calls `Composed::swing` and `instances_swung` per actor
  with its actor's pose. For a single model, it calls `Dangly::update` and
  `apply` with `Mat4::IDENTITY` as the transform (the model's space), not
  the actor's world transform.

**Pictures.** Where nothing swings, the drawn instances are
`instances_posed`'s, with no mesh state. Three tests cover this:

- `a_cape_swings_as_its_wearer_s_animation_moves_it_and_rests_as_posed`;
- `a_dangly_mesh_swings_as_its_animation_moves_it`, which also compares
  with an empty `Live`;
- the render test `a_swung_cape_is_drawn_where_it_swings_and_at_rest_as_posed`,
  which is byte for byte.

mg-preview's `previews_render` and
`previews_draw_with_the_game_s_shaders` pictures (13) are byte-identical
to 5.6.0's.

### What the viewer's M5 drops

- Its own call of `Dangly::update` and `apply` per actor in the world's
  space, for `Composed::swing` and `instances_swung` (model space).
- `FIGURES_SWING = false`: composed figures now swing.
- The old math, which it had from the toolset: 0 fixed and 255 free, a
  reach of 0.5 m × displacement, `period` as frequency. It gets the
  client's rule with the toolset tag that carries this work.
- `Dangly::apply` now writes only meshes beyond `SHOWN`. A caller that
  read `moving()` to redraw should read `swung()`.

### The cost

`live_creatures_cost_a_frame` at 300 creatures (3440 by 1440, 4x MSAA,
the game's shaders): three alternating pairs of 5.6.0 and this work, in
one quiet hold (2026-11-28, 20:33 to 20:34). The figures are ms, the
median frame of each run, given as the median of the three runs. Base
pair 2 ran slow on the bodies (5.50 ms), so for the bodies the base is
the median of pairs 1 and 3.

| Set (swinging of 300) | 5.6.0: stepped, scene, encoded, frame | Dangly: stepped, scene, encoded, frame |
| --- | --- | --- |
| The game's mix (60) | 0.60, 0.13, 2.30, 3.02 | 0.76, 0.23, 2.76, 3.75 |
| Bodies of parts (163) | 0.76, 0.33, 2.66, 3.76 | 1.14, 0.58, 3.82, 5.58 |
| 300 paused (3) | 0.02, 0.34, 2.42, 2.79 | 0.04, 0.38, 2.41, 2.85 |
| 300, camera near (15) | 0.17, 0.19, 0.45, 0.81 | 0.19, 0.22, 0.47, 0.88 |

The worst case is 300 idling bodies of parts, with every head, chest,
bicep and robe panel stepped. It costs 1.8 ms more a frame and stays
within the budget of 6.94 ms. The cost is in three places:

- the springs (stepped: +0.38 ms);
- the swung meshes' vertices written (scene: +0.25 ms);
- their upload and draws (encoded: +1.2 ms).

163 bodies breathe their meshes further than `SHOWN`. At 1 mm only 99
did, a cut that would show in a model view near a head, so `SHOWN`
stays at 0.2 mm. Paused or out of sight, nothing swings or costs.

Decision: **CPU**. A vertex shader cannot carry the springs' state from
frame to frame. Each dangly vertex's state needs a compute pass and
buffers per object, a larger change in mg-render than the cost asks for.
The cost is in stepping the free vertices (fixed ones are not
simulated) and in uploading the meshes drawn swung. `SHOWN` keeps
breathing below a fifth of a pixel off the upload.

## AnimationState and the run-time state

**Found (read).**

- **scene.rs never reads `AreaObject::state`.** (`posed.state` at
  scene.rs:1837 is a tile's mesh state, not this field.)
- **The picture still follows the field, through the look.** When a look
  is read from a GIT or blueprint struct,
  `mg_preview::object::placeable` maps `AnimationState` to
  `Preview::idle`: 1 `open`, 2 `close`, 3 `dead`, 4 `on`, 5 `off`, else
  `default`. `object::door` maps it to `opened1`, `opened2`, else
  `closed`. `Composed::new` copies that into `Composed::idle`, and the
  scene draws `c.instances(c.idle, …)`.[^compose]
- **`AreaObject::state` is read only by `walk.rs`.** It chooses the
  door's walkmesh surfaces (`DoorState::Open1`, `Open2`, `Closed`). A
  workspace-wide search (`grep -rnE '\.state\b'` over `crates` and
  `apps`) found no other reader. mg-ui and mg-module write the GFF field
  directly.
- **The two copies are not kept in step.** `values::Object::read` reads
  `state` from the field. `Look::read` reads the same field into the
  preview's idle. `AreaObject::from_values` copies both as given. A client
  that builds a door with `state: 1` and a look whose idle is `closed`
  gets an open walkmesh and a closed picture.
- **Correcting the request's premise:** `values.rs` does not write
  `AnimationState` into the area's values. `Look::placeable(game,
  appearance, state, is_static)` sets it only on a scratch struct, to
  read a look from. There is no `Look::door`.

**Proposed relation.**

- `AnimationState` stays the **saved rest state**: what the object stands
  in when nothing plays (its idle) and what its walkmesh is.
- The **playback is transient**. It never writes `state`, and `Live` is
  never saved.
- Changing a door's or placeable's state goes through one call that keeps
  both copies in step, with the mapping lifted from `object.rs` into one
  shared function:

  ```rust
  // mg_preview::object
  pub fn state_idle(kind: ObjectKind, state: u8) -> &'static str;
  // mg_area
  impl AreaObject { pub fn set_state(&mut self, state: u8); } // state and preview.idle
  ```

  The caller then calls `update_objects(at)`, which hits the look cache.
  A replaced idle survives the change (open question 4, read in M0):
  the replacement is a name map the engine consults at every state
  change (and, inferred, for every animation the object plays). Today `mg_preview` applies `AnimationReplace` to the
  idle alone when it reads the look and drops the rest. M2 keeps the map
  on the look, applies it in `state_idle`'s result and resolves every
  `Play` through it (`Composed::animation`).
- A door opening then plays, for example:

  ```rust
  live.play(k, Play { animation: "opening1", mode: Once(Then::Hold), .. })
  ```

  On `Notice::Ended`, the client calls `set_state(1)` (the idle is now
  `opened1`) and `live.stop(k)`. The blend carries the door from the
  held last frame into its idle. With `Then::Idle` before `set_state`, the
  door would blend back to `closed`.

## The crate cut, weighed

| Where | For | Against |
| --- | --- | --- |
| **mg-preview: `play`, `vfx`, and `Pose` on `Composed` (proposed)** | Parts' posing stays private to `compose.rs`, so the client-read part rules stay one rule. `GameData` is already there for the 2DAs. The viewer and mg-area already depend on it. `play` and `vfx` work without the `render` feature. | mg-preview grows from "what a blueprint looks like" to "and how it moves". |
| A new crate `mg-stage` between mg-preview and mg-area | A clean name and dependency for the viewer. | It must reach into `Composed`'s parts, so `Placed`, `part_pose` and the bindings become public API: a wider surface to keep stable. One more crate to version. |
| mg-render's `anim` | The player is pure and sits next to its primitives. | No `GameData` for effects, and no knowledge of previews: posing a preview would stay elsewhere anyway. |
| mg-area | It is where the client works. | The viewer would have to take tiles, grass and walkmeshes to get a player. |
| The state on `AreaModel`'s objects (the client's wording of (b)) | One structure for the client. | `AreaModel` is the values. `area_values.rs` hashes its `Debug` against the files, and play state is never saved. |
| The state inside `AreaScene` | The fewest calls for a client. | `AreaScene::update` rebuilds would have to keep it. The editor's scenes would carry it. The scene would stop being a function of (area, view). |

The caller holds `Live` as it holds the particle sims: the scene stays a
cache of looks, and the editor passes nothing.

## The viewer's part

mgv-stage has no `anim.rs` or `compose.rs`. Its player is in `actor.rs`,
its step in `lib.rs` (`Stage::step`), and its effects in `vfx.rs` and
`subject.rs`.[^mgv-stage]

**What moves out, into mg-preview:**

- `Player`, `PlayMode`, `queue` and `sequence` (to `play`);
- `Actor::advance`, the one-shot and queue logic (to `Player::step`);
- `Actor::transition` and `Transition` (to `Composed::blend` and the
  playback);
- `sample_worn` (to `Composed`'s worn parts);
- `emitter_keys` (already `Composed`'s `held_at`);
- `vfx::{VisualEffect, row, table, Hook, hook_node, progfx}` and
  `subject::default_sequence`'s effect branch (to `vfx`).

**What it keeps:**

- `Stage` and its actors for single models (a model opened alone,
  `replace_model`, `reload` on edits), on the shared `Player`;
- the camera, lighting rigs, ground and its shadow, the casters view,
  overlays, `posed`, framing, and headless stills and turntables;
- dangly meshes for a single model alone (`Dangly`, in the model's
  space); composed previews swing through `Composed::swing` (see
  "Dangly meshes in Composed");
- its texture fallbacks, if `Composed` does not already do the same
  (*not compared*).

**The owner's ruling (question 1, 2026-11-27): through `Composed`.** Posing is the part that
is not neutral. The viewer poses one `Actor` per model, and a part
without the animation falls back to `creadyl`, `cpause1`, `pause1`. The
toolset's `Composed` follows the client-read rule instead: a part without
the animation plays none of its own (`reading_wings_without_bones`).
Two options:

- the viewer draws previews through `Composed` and a playback, taking the
  toolset's rule and dropping its own;
- it keeps its actors and shares only `play` and `vfx`.

The first gives one look everywhere. The second keeps the viewer's
per-part inspection. The owner chose the first: the viewer draws previews
through `Composed` and a playback, and keeps its own actors only for a
single model opened alone.

## Migration of today's idle animation

- `scene(area, view)` keeps its signature and draws through
  `scene_live(area, view, &Live::default())`. With an empty `Live`, every
  object takes today's path: `c.idle`, `object_time`, `idle_static`'s
  shared pose, and particles keyed by `object_place`.
- **Test:** over a sample of the install's areas (`mg_testkit::sweep`),
  the instances' poses and transforms from `scene` before the change and
  from `scene_live` with an empty `Live` hash the same. This is the
  `AREA_DUMP` method of the values note.[^values-note] The `screens` and
  `area_harness` pictures stay unchanged.
- The area view passes no `Live` and looks the same. A builder's "play
  this door" in the area view would be possible later. It is not
  proposed.

## Tests and client comparisons by part

| Part | Toolset tests | Client comparison |
| --- | --- | --- |
| 1 Play, modes, blend | `play` unit tests on made-up animations (loop wraps, once then loop, hold, back to idle, queue, speed, restart); `Composed::blend` halfway at `transtime / 2` on the synthetic skeleton of `compose.rs`'s tests; the mesh state under a non-idle animation | A door scripted open (`ActionOpenDoor`) and a creature in a held animation (a death), screenshot at rest after the one-shot: the held frame matches. Mid-blend timing is not compared, because the client cannot be stepped. |
| 2 Stepped time | The same steps twice give the same poses' hash; split steps give the same poses | Not needed |
| 3 Keys | `tests/scene_updates.rs` extended: add, re-dress, move and remove in mixed orders; the playback, effects and particle sims follow the key; the editor's unkeyed path unchanged (`particles_stay_with_their_objects_when_places_move` kept) | Not needed |
| 4 Parts | A bound robe and an animated cloak blend with the base (synthetic); a held torch's emitters keyed by `equip` under a playback; `torchl` over a playback | A cloaked creature in a held animation against the client's picture |
| 5 Effects | Synthetic effect models on each hook of a creature, a door and a placeable; corpus sweep: every `visualeffects.2da` row's models load and their hooks resolve on a human, a stock door and a placeable (and with `MOONGLOW_HAKS`); instant effects gone after their play; no run-ahead | One duration effect on a creature (impact, then duration) and its hook's place; whether effects cast shadows (a reading) |
| 6 Notices | An end exactly at the length; an event per crossing over a wrap, at speed 2 and over several loops in one step; events found through supermodels | Not needed |
| 7 Cost | A timing test (beside `world_perf`): 300 stock creatures playing, frame time against the budget; `Usage::posed` is 0 for a frame of still objects; objects out of sight not posed | The client's own frame times are its side |
| 8 Resources | mg-area built with `default-features = false` reaches every new call (CI already runs clippy on `mg-area --no-default-features` and checks its dependency tree); a hak's `visualeffects.2da` row read through the load order | Not needed |

## API changes at the client's pin

These are breaking for code written against `v5.4.0`:

- **New public fields** on `values::Object` (`key`) and `AreaObject`
  (`key`). Struct literals without `..` must add them. Objects made with
  `Object::new` or `facing` are not affected. The client builds its
  objects with `Object { is_static, ..Object::new(..) }` and
  `AreaObject::from_values` (read at its `main`, 441afc8): not affected.
- **New public field** on `mg_preview::Preview` (`animation_replace`,
  M2). A literal without `..` must add it: the viewer's
  `mgv-stage/tests/stage.rs` has one (at line 745) and must add it when
  it takes the tag.
- **New public field** on `View` (`sight`). `View::of` fills it with
  `None`. `View` already gained `player` after `v5.4.0`, so a literal
  without `..` breaks at 5.5.0 anyway.
- **The particle sims' key type** changes from `(usize, usize)` to
  `SimKey`, in `particles` and `particles_and_chunks` (built in M2; settled by the
  client's answer to question 5). The client calls `particles` in one
  place, through one type alias, so the break costs it one line. An
  opaque key that follows `ObjectKey` keeps particles across shifts and
  re-dresses.
- **New public field** on `Usage` (`posed`).
- **Added, not breaking** (M3): `AreaScene::step_seen`,
  `Composed::timed_by`, `play::REBASE`, `anim::Binding::scaled` and
  `anim::Binding::worn`.
- **`Notice::object()`** returns `Option<ObjectKey>` (M4): an effect at a
  location has no object. A client that matched on `Notice` exhaustively
  was already told by `non_exhaustive`; one that called `object()` adds
  an `Option`.
- **New public field** on `mg_preview::Preview` (`size`, M4: a
  creature's `SIZECATEGORY`). A literal without `..` must add it, as for
  `animation_replace`.
- **The particle sims' key** `SimKey` gains an effect's part (M4), keyed
  by `SimKey::of_effect`; built by the scene, so nothing changes for its
  callers.
- **Added, not breaking** (M4): `mg_preview::vfx` (whole),
  `Player::held`, `Composed::effect_lamps` made public, `AreaScene::apply_effect`,
  `apply_effect_at`, `EffectError`, `EffectKey`, `Live::remove_effect`,
  `remove_effect_at`, `effects`, `effect_models` and `effect_player`, and
  `Notice::EffectEnded`.

Nothing is removed, and nothing depends on the `edit` feature.

## Risks

- **Cost is the unknown.** If posing a few hundred part-based creatures
  every frame is over the budget even in sight only, the client needs a
  level of detail (posing far ones less often). That changes what is
  drawn and needs a client reading of what the game does.
- **Two rules for parts** if the viewer keeps its own posing
  (open question 1).
- **Effects in the light budget.** Effects' lights join the area's
  lights and its existing cap. A spell storm could push the area's own
  lamps out *(inferred; the cap's rule was not re-read for this)*.
- **Picking** a keyed object goes by its pose (question 6, settled by
  the client's reading of 2026-11-27). The retail client picks a lying
  creature, alive or dead, against its lying pose, from 1.2 m on the
  head's side to 0.3 m on the feet's, where `ray_hit` against the rest
  stance misses its head and shoulders. So a keyed object is picked by
  its posed meshes, or at least by the bounds of the pose it is drawn in
  (`Live` keeps the last posed bounds per object, from `step`), and
  unkeyed objects keep the box at rest (`Shown::stance`), as the editor
  picks them. Cost: the posed bounds are a by-product of posing; a
  test against posed meshes costs a stance per pick.

## Open questions needing a ruling

1. **The viewer's posing:** settled by the owner, through `Composed` and
   a playback (one rule, the client's). (See
   [The viewer's part](#the-viewers-part).)
2. **Where `play` and `vfx` live:** settled by the owner, in mg-preview
   as proposed, not a new `mg-stage` crate.
3. **Each creature's idle phase:** settled by the client's reading:
   each creature's idle runs on its own clock from when it is listed, so
   `Live` keeps a time per object (see [point 2](#2-time-stepped-by-the-caller)).
4. **`set_state` and a replaced idle:** settled by the client's reading
   (M0, 2026-11-28): yes, the replacement survives every state change,
   for doors and placeables. Only the resting states' animations were
   replaced and seen; that transitions and scripted plays go through it
   too is inferred. A door opened by a script takes state 2 (`opened2`).
5. **The particle key:** settled, an opaque `SimKey` (the client's
   answer: the break costs it one line).
6. **Picking a playing creature:** settled by the client's reading: by
   its pose (its posed meshes, or at least its posed bounds), since the
   retail client picks a lying creature against its lying pose.
7. **Do effect models cast the sun's shadows** in the client? Settled
   by the client's reading (M0, 2026-11-28): yes, as a placeable of the
   same model does (predicted no), for an authored opaque box of
   `shadow 1`; no stock effect model was tried. Effects at a location and the effect
   on one pillar placeable were not drawn at all in that scene; M4's
   client comparison settled why: the pillar lacked the placeable's
   ground hook by its exact name, and an effect at a location is fired,
   gone before the picture ("M4 as built").
8. **An effect's target size:** settled, read from the look's
   `appearance.2da` row (`SIZECATEGORY`; 3 for doors and placeables).

**The client's fit notes (2026-11-27).** Its stand-in already uses this
proposal's `Mode` and `Then` names. `ObjectKey(u64)` fits the game's
32-bit object ids. `set_state` fits doors' resting states. Adding,
moving and removing objects held with 184 objects live.

## Build order (after 5.5.0)

| Milestone | What | Size |
| --- | --- | --- |
| **M0 Measure** (done 2026-11-28) | Time posing 50, 150 and 300 stock creatures through today's `Composed::instances` in a `world_perf`-style test. Read in the client: door states and a replaced idle (Q4), effects' shadows (Q7). (Q3 and Q6 are read: Moonglow Client, 2026-11-27.) | S |
| **M1 Player and Pose** (done 2026-11-28) | `mg_preview::play` (`Player`, `Heard`). `Composed::sample`, `blend` and `instances_posed`, with `instances` rewritten over them (pictures unchanged). The mesh state follows what plays. The viewer can start on `play`. | M |
| **M2 Live in the area** (done 2026-11-28) | `ObjectKey`, `SimKey`, `Live`, `step`, `scene_live`, `particles` by key, notices (ends and events), `set_state` and `state_idle`. The look keeps `AnimationReplace` whole, and every play and state goes through it (Q4). Migration test with an empty `Live`. Doors and placeables. | M–L |
| **M3 Cost** (done 2026-11-28) | A cache of animation bindings in `Composed` first (M0: binding is 70% of a base's posing), then still playbacks posed once, `View::sight` culling (of `step`'s posing as well as the scene's: M2 poses in `step`), `Usage::posed`, the 300-creature timing test (M0's test is its start), the draws' encoding of many posed instances, and parallel posing only if the test still asks for it (it did not). | M |
| **M4 Effects** (done 2026-11-28) | `mg_preview::vfx`, `apply_effect` and `remove_effect`, effect particles without run-ahead, effect lights, effect models in the shadow pass by their meshes' `shadow` flag (Q7), the row sweep and the client comparison (which also settles why M0's effects at a location were not drawn). | M |
| **M5 Viewer** (waits on a toolset tag) | In the viewer's repository, after a toolset tag: mgv-stage on `play` and `vfx`, and on `Composed` per open question 1. | M (viewer) |
| **Dangly** (done 2026-11-28) | Dangly meshes swing in `Composed` by the rule read on the client's test strips (`Swing`, `Composed::swing` and `instances_swung`), held per object in `Live` and per effect model; in the toolset, in the model and blueprint previews only (the area view draws without `Live`); the client's rule read in three batches. | M |
| Later | Blends of two loops by weight, once the client has measured the need (`Pose` takes it). Beams, projectiles and `progfx`, if asked. | — |

M1 to M4 each land in a toolset release. The client can move objects and
draw idles on today's API while M0 and M1 run.[^request]

[^request]: Moonglow Client, `docs/research/stage-for-a-client.md` on `main` (b6d7bbb), "Draft request for Moonglow Toolset".
[^area-scene]: `crates/mg-area/src/scene.rs` (`scene_hiding`, `object_time`, `particles_and_chunks`, `object_place`, `source_key`, `carry_over`, `update_objects`, `remove_object`), `lib.rs` (`AreaObject`), `walk.rs` (`ObjectWalkmeshes::faces`), at develop 321a1ef2.
[^area-view]: `crates/mg-ui/src/area_view.rs`: the `View` built for each frame, `animate: !still_objects`, `view.time += dt`.
[^compose]: `crates/mg-preview/src/compose.rs` (`Composed`, `base_posed`, `part_pose`, `posed`, `emitting`, `playing`) and `object.rs` (`placeable`, `door`), at develop 321a1ef2.
[^render]: `crates/mg-render/src/anim.rs`, `scene.rs` (`Instance`), `renderer.rs` (bones from `Instance::pose`, meshes culled after), `crates/mg-mdl/src/lib.rs` (`Animation`), at develop 321a1ef2.
[^mgv-stage]: Moonglow Viewer at b81b03e: `crates/mgv-stage/src/actor.rs` (`Player`, `advance`, `transition`, `sample_worn`), `lib.rs` (`Stage::step`, `add_preview`), `vfx.rs` (`row`, `hook_node`, `apply`, `remove`), `subject.rs` (`default_sequence`).
[^door-model]: `mgv info t_door01` and `mgv info a_ba` on the installed game, 2026-11-27.
[^torch-note]: agdb note "An item's light is the creature's effect at headconjure + (0, 0.75, 0.6); the torch raises the arm by torchl".
[^emitters-note]: agdb notes "Parts' emitters: tails, wings, held items, chunk size" and "Heed's armourer against the client, tiles' emitters run ahead".
[^values-note]: agdb note "An area's model from values; the scene's objects followed without a rebuild".
[^frames]: [Frames at 144 a second](research/notes_frames.md): the budget and the 784-tile area's scene cost.
