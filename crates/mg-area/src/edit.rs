//! Edits to an area's objects, as workspace edits of its GIT: moving and
//! turning them, and deleting them. Only the fields that change are
//! written, so an object that is moved keeps its orientation bit for bit.

use std::collections::BTreeMap;

use glam::Vec3;
use mg_edit::{Edit, GffPath};
use mg_gff::{Struct, Value};
use mg_resman::ResKey;

use crate::{AreaObject, ObjectKind};

/// Where a field that moving an object changes is: in the object itself,
/// in one of its spawn points or in a point of its outline.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Object,
    Spawn(usize),
    Point(usize),
}

impl Place {
    fn path(self, object: &GffPath) -> GffPath {
        match self {
            Place::Object => object.clone(),
            Place::Spawn(i) => object.item("SpawnPointList", i),
            Place::Point(i) => object.item("Geometry", i),
        }
    }

    fn of(self, s: &mut Struct) -> Option<&mut Struct> {
        match self {
            Place::Object => Some(s),
            Place::Spawn(i) => s.list_mut("SpawnPointList")?.get_mut(i),
            Place::Point(i) => s.list_mut("Geometry")?.get_mut(i),
        }
    }
}

/// A field that moving an object changes.
type Change = (Place, &'static str, Value);

/// The ground's height at a point (X and Y in the area) nearest a height
/// (bridges and floors above others have several), where there is ground:
/// an area's [`crate::walk::Ground::height`], for moving triggers onto it.
pub type GroundAt<'a> = &'a dyn Fn(glam::Vec2, f32) -> Option<f32>;

/// What moving object `o` (its GIT struct `s`) to `position`, turned by
/// `rotation`, changes; only fields whose value changes. A trigger or an
/// encounter turns by its outline: the points turn about its position (and
/// an encounter's spawn points with them).
fn changes(
    o: &AreaObject,
    s: &Struct,
    position: Vec3,
    rotation: f32,
    ground: Option<GroundAt<'_>>,
    always: bool,
) -> Vec<Change> {
    let at = mg_module::placement::Placement { position: position.to_array(), rotation };
    let mut fields = at.fields(o.kind);
    // (An orientation is written again only when it turned: its cosine and
    // sine read back are not quite what they were.)
    if !o.kind.has_bearing() && (rotation - o.rotation).abs() <= 1e-6 {
        fields.retain(|(label, _)| !label.ends_with("Orientation"));
    }
    let mut out: Vec<Change> = fields
        .into_iter()
        .filter(|(label, v)| s.float(label) != Some(*v))
        .map(|(label, v)| (Place::Object, label, Value::Float(v)))
        .collect();
    let turn = if o.kind.has_outline() { rotation - o.rotation } else { 0.0 };
    let turned = turn.abs() > 1e-6;
    let round = glam::Vec2::from_angle(turn);
    if turned {
        let [x, y, _] = mg_module::placement::point_fields(o.kind).unwrap_or(["X", "Y", "Z"]);
        for (i, p) in s.list("Geometry").unwrap_or(&[]).iter().enumerate() {
            let was = glam::Vec2::new(p.float(x).unwrap_or(0.0), p.float(y).unwrap_or(0.0));
            let to = round.rotate(was);
            out.push((Place::Point(i), x, Value::Float(to.x)));
            out.push((Place::Point(i), y, Value::Float(to.y)));
        }
    }
    // A trigger moved across the ground (or turned, its points with it) is
    // put back on it: each point at the ground under its new place plus
    // Aurora's lift, as placing puts it (the game shows an area transition
    // and lets it be clicked only with its points on the ground, at
    // `ZPosition` + `PointZ`). Against the `ZPosition` it had, so a height
    // changed at once (Adjust Location's Z) still lifts it as far; a height
    // changed alone (the Raise arrow, a tile raised) writes no point.
    // (A copy goes on the ground wherever it is put: in another area, at
    // the place it was copied from too.)
    let across = always || (position - o.position).truncate() != glam::Vec2::ZERO || turned;
    if let (Some(ground), true, ObjectKind::Trigger) = (ground, across, o.kind) {
        let z = s.float("ZPosition").unwrap_or(o.position.z);
        for (i, p) in s.list("Geometry").unwrap_or(&[]).iter().enumerate() {
            let f = |label: &str| p.float(label).unwrap_or(0.0);
            let was = glam::Vec2::new(f("PointX"), f("PointY"));
            let to = if turned { round.rotate(was) } else { was };
            let Some(under) = ground(position.truncate() + to, z + f("PointZ")) else { continue };
            let height = mg_module::instances::outline_point_z(under, z);
            if p.float("PointZ") != Some(height) {
                out.push((Place::Point(i), "PointZ", Value::Float(height)));
            }
        }
    }
    let delta = position - o.position;
    if o.kind == ObjectKind::Encounter && (delta != Vec3::ZERO || turned) {
        for (i, p) in s.list("SpawnPointList").unwrap_or(&[]).iter().enumerate() {
            let f = |label: &str| p.float(label).unwrap_or(0.0);
            let was = Vec3::new(f("X"), f("Y"), f("Z"));
            let about = round.rotate((was - o.position).truncate()).extend(was.z - o.position.z);
            let to = if turned { position + about } else { was + delta };
            for (label, was, to) in [("X", was.x, to.x), ("Y", was.y, to.y), ("Z", was.z, to.z)] {
                if to != was {
                    out.push((Place::Spawn(i), label, Value::Float(to)));
                }
            }
            if turned && p.contains("Orientation") {
                out.push((Place::Spawn(i), "Orientation", Value::Float(f("Orientation") + turn)));
            }
        }
    }
    out
}

/// The edits that move object `o` (its GIT struct `s`, in the GIT `git`)
/// to `position`, its model turned by `rotation` (radians; see
/// [`AreaObject::rotation`]). Triggers and encounters move with their
/// outlines (their points are relative to the position); an encounter's
/// spawn points, which are not, move along. Triggers and encounters turn
/// by their outlines; sounds do not turn.
pub fn move_edits(
    git: ResKey,
    o: &AreaObject,
    s: &Struct,
    position: Vec3,
    rotation: f32,
) -> Vec<Edit> {
    move_edits_on(git, o, s, position, rotation, None)
}

/// [`move_edits`], with a trigger moved across the ground or turned put
/// back on `ground`: each point of its outline at the ground under its new
/// place plus [`mg_module::instances::OUTLINE_LIFT`] (`PointZ` against its
/// `ZPosition`, [`mg_module::instances::outline_point_z`]), in the same
/// edits. A point with no ground under it keeps its height; so do all
/// with no `ground` (and encounters, whose outline the game draws not).
pub fn move_edits_on(
    git: ResKey,
    o: &AreaObject,
    s: &Struct,
    position: Vec3,
    rotation: f32,
    ground: Option<GroundAt<'_>>,
) -> Vec<Edit> {
    let path = GffPath::root().item(o.kind.list(), o.index);
    changes(o, s, position, rotation, ground, false)
        .into_iter()
        .map(|(place, label, value)| Edit::SetField {
            key: git,
            path: place.path(&path),
            label: label.into(),
            value: Some(value),
        })
        .collect()
}

/// A copy of object `o` (its GIT struct `s`) standing at `position`,
/// turned by `rotation` (for pasting).
pub fn moved(o: &AreaObject, s: &Struct, position: Vec3, rotation: f32) -> Struct {
    moved_on(o, s, position, rotation, None)
}

/// [`moved`], a trigger's outline put on `ground` as [`move_edits_on`]
/// puts it, wherever it stands (a paste into another area at the place
/// it was copied from too).
pub fn moved_on(
    o: &AreaObject,
    s: &Struct,
    position: Vec3,
    rotation: f32,
    ground: Option<GroundAt<'_>>,
) -> Struct {
    let mut copy = s.clone();
    for (place, label, value) in changes(o, s, position, rotation, ground, true) {
        if let Some(at) = place.of(&mut copy) {
            at.set(label, value);
        }
    }
    copy
}

/// One axis of a visual transform entry, as Aurora writes it.
fn axis(value: f32) -> Value {
    let mut s = Struct::new(0);
    s.set("TimerType", Value::Int(0));
    s.set("ValueTo", Value::Float(value));
    s.set("LerpType", Value::Int(0));
    Value::Struct(s)
}

/// `VisTransformList`'s entry for scope 0 with `v`, as Aurora's Adjust
/// Location writes it.
fn visual_transform_entry(v: crate::VisualTransform) -> Struct {
    let mut entry = Struct::new(6);
    entry.set("Scope", Value::Int(0));
    entry.set("AnimationSpeed", axis(1.0));
    for (prefix, value) in [("Scale", v.scale), ("Rotate", v.rotate), ("Translate", v.translate)] {
        for (i, a) in ["X", "Y", "Z"].iter().enumerate() {
            entry.set(&format!("{prefix}{a}"), axis(value[i]));
        }
    }
    entry
}

/// A new object's `VisTransformList`, giving it the visual transform `v`
/// (as [`visual_transform_edits`] gives a placed one).
pub fn visual_transform_list(v: crate::VisualTransform) -> Value {
    Value::List(vec![visual_transform_entry(v)])
}

/// The edits that give object `o` (its GIT struct `s`) the visual
/// transform `v`, as Aurora's Adjust Location writes it: `VisTransformList`
/// with one entry for scope 0 (an older `VisualTransform` goes). Nothing
/// when it already has it, or has none and `v` changes nothing.
pub fn visual_transform_edits(
    git: ResKey,
    o: &AreaObject,
    s: &Struct,
    v: crate::VisualTransform,
) -> Vec<Edit> {
    visual_transform_edits_with(git, o, s, v, None)
}

/// [`visual_transform_edits`], and the animation speed (`AnimationSpeed`,
/// how fast the model's animations play) set to `speed` where given. An
/// axis whose value stays keeps all it has (a lerp in progress, its timer):
/// only those changed are written anew; the entry's other fields and other
/// scopes' entries stay.
pub fn visual_transform_edits_with(
    git: ResKey,
    o: &AreaObject,
    s: &Struct,
    v: crate::VisualTransform,
    speed: Option<f32>,
) -> Vec<Edit> {
    let path = GffPath::root().item(o.kind.list(), o.index);
    let fields = visual_transform_fields(s, v, speed).unwrap_or_default();
    (fields.into_iter())
        .map(|(label, value)| Edit::SetField {
            key: git,
            path: path.clone(),
            label: label.into(),
            value,
        })
        .collect()
}

/// A field set (or removed) on an object.
type FieldSet = (&'static str, Option<Value>);

/// What [`visual_transform_edits_with`] sets on an object that is `s`.
fn visual_transform_fields(
    s: &Struct,
    v: crate::VisualTransform,
    speed: Option<f32>,
) -> Option<Vec<FieldSet>> {
    let current = crate::VisualTransform::read(s);
    let was = s
        .list("VisTransformList")
        .and_then(|l| l.iter().find(|e| e.integer("Scope").unwrap_or(0) == 0).cloned());
    let speed_was =
        was.as_ref().and_then(|e| e.child("AnimationSpeed")?.float("ValueTo")).unwrap_or(1.0);
    let speed = speed.filter(|&x| x != speed_was);
    if speed.is_none() && current.unwrap_or_default() == v && (current.is_some() || v.is_identity())
    {
        return None;
    }
    let entry = match was {
        // (The entry as it was, its axes changed one by one.)
        Some(mut e) => {
            for (prefix, value) in
                [("Scale", v.scale), ("Rotate", v.rotate), ("Translate", v.translate)]
            {
                for (i, a) in ["X", "Y", "Z"].iter().enumerate() {
                    let label = format!("{prefix}{a}");
                    if e.child(&label).and_then(|x| x.float("ValueTo")) != Some(value[i]) {
                        e.set(&label, axis(value[i]));
                    }
                }
            }
            if let Some(x) = speed {
                e.set("AnimationSpeed", axis(x));
            }
            e
        }
        None => {
            let mut e = visual_transform_entry(v);
            if let Some(x) = speed {
                e.set("AnimationSpeed", axis(x));
            }
            e
        }
    };
    // Other scopes' entries stay.
    let mut list: Vec<Struct> = s
        .list("VisTransformList")
        .unwrap_or(&[])
        .iter()
        .filter(|e| e.integer("Scope").unwrap_or(0) != 0)
        .cloned()
        .collect();
    list.insert(0, entry);
    let mut fields = vec![("VisTransformList", Some(Value::List(list)))];
    if s.contains("VisualTransform") {
        fields.push(("VisualTransform", None));
    }
    Some(fields)
}

/// The scale the object `s` is drawn at: its visual transform's `ScaleX`
/// (the game scales by it alone), 1 without one.
pub fn scale_of(s: &Struct) -> f32 {
    crate::VisualTransform::read(s).map_or(1.0, |v| v.scale.x)
}

/// `ScaleX`, `ScaleY`, and `ScaleZ` as the object `s` has them, each 1
/// without a visual transform.
pub fn scale_axes_of(s: &Struct) -> Vec3 {
    crate::VisualTransform::read(s).map_or(Vec3::ONE, |v| v.scale)
}

/// What gives the object `s` the scale `x`, as Adjust Location writes it
/// (`ScaleX`, `ScaleY` and `ScaleZ` alike, the rest of its transform and
/// its other scopes as they are): [`scale_axes_fields`]. Nothing where it is
/// drawn at that scale (its `ScaleX`), whatever its other two say.
pub fn scale_fields(s: &Struct, x: f32) -> Vec<FieldSet> {
    if scale_of(s) == x {
        return Vec::new();
    }
    scale_axes_fields(s, Vec3::splat(x))
}

/// What gives the object `s` the three scales `to`: only the axes that
/// change are written, the rest of its transform and its other scopes as
/// they are. At 1, 1, 1 its entry for the whole object goes, where it then
/// says nothing, and the list with its last entry. Nothing where it has
/// those scales.
pub fn scale_axes_fields(s: &Struct, to: Vec3) -> Vec<FieldSet> {
    if scale_axes_of(s) == to {
        return Vec::new();
    }
    let v =
        crate::VisualTransform { scale: to, ..crate::VisualTransform::read(s).unwrap_or_default() };
    let mut fields = visual_transform_fields(s, v, None).unwrap_or_default();
    if let Some((_, Some(Value::List(list)))) = fields.first_mut()
        && list.first().is_some_and(says_nothing)
    {
        list.remove(0);
        if list.is_empty() {
            fields[0].1 = None;
        }
    }
    fields
}

/// [`scale_fields`] of a placed object whose blueprint is `blueprint`
/// (`None` where it can't be found): [`scale_axes_fields_over`].
pub fn scale_fields_over(s: &Struct, x: f32, blueprint: Option<&Struct>) -> Vec<FieldSet> {
    if scale_of(s) == x && crate::VisualTransform::read(s).is_some() {
        return Vec::new();
    }
    scale_axes_fields_over(s, Vec3::splat(x), blueprint)
}

/// [`scale_axes_fields`] of a placed object whose blueprint is `blueprint`.
/// Where the blueprint has a visual transform, 1, 1, 1 leaves an entry at
/// rest, which the game reads as 1: without one, Update Instances would
/// give the object its blueprint's back.
pub fn scale_axes_fields_over(s: &Struct, to: Vec3, blueprint: Option<&Struct>) -> Vec<FieldSet> {
    let transformed =
        blueprint.and_then(crate::VisualTransform::read).is_some_and(|v| !v.is_identity());
    if to != Vec3::ONE || !transformed {
        return scale_axes_fields(s, to);
    }
    let Some(was) = crate::VisualTransform::read(s) else {
        let mut list = s.list("VisTransformList").unwrap_or(&[]).to_vec();
        list.insert(0, visual_transform_entry(crate::VisualTransform::default()));
        return vec![("VisTransformList", Some(Value::List(list)))];
    };
    if was.scale == to {
        return Vec::new();
    }
    let v = crate::VisualTransform { scale: to, ..was };
    visual_transform_fields(s, v, None).unwrap_or_default()
}

/// Whether an entry of `VisTransformList` is as Adjust Location writes one
/// that changes nothing: every axis at rest, no lerp, nothing else in it.
fn says_nothing(entry: &Struct) -> bool {
    let rest = visual_transform_entry(crate::VisualTransform::default());
    entry.fields.iter().all(|f| {
        let label = f.label.to_string();
        label == "Scope" || rest.get(&label).is_some_and(|v| *v == f.value)
    })
}

/// An area's ARE and GIT, as workspace keys and their root structs.
#[derive(Debug)]
pub struct AreaFiles<'a> {
    pub are: ResKey,
    pub are_root: &'a Struct,
    pub git: ResKey,
    pub git_root: &'a Struct,
}

/// Tiles set to heights of their own (Tile Properties' Height): the edits
/// that write `heights` (each a `Tile_List` index and its new height, in
/// height steps of `step` metres) into the area's ARE, only their
/// `Tile_Height` where it changes (nothing around them is fitted to them:
/// a tile raised alone stands above its neighbours, with gaps between),
/// and move the objects of its GIT standing on those tiles up or down
/// with them, as far. An object stands on the tile under its position,
/// or the area's edge tile nearest it when it stands past the edge (an
/// area transition on the edge, its first point there). A trigger's or
/// an encounter's outline points each go with the tile under them (they
/// are kept relative to its `ZPosition`), and an encounter's spawn points
/// with theirs: an outline across tiles raised and tiles left keeps to
/// the ground. The objects are read from the GIT as it is (not from a
/// view of the area, which may not have caught up with the last change).
pub fn tile_height_edits(files: &AreaFiles, step: f32, heights: &[(usize, i32)]) -> Vec<Edit> {
    let width = files.are_root.integer("Width").unwrap_or(0).max(0) as usize;
    let list = files.are_root.list("Tile_List").unwrap_or(&[]);
    let mut edits = Vec::new();
    // (Each tile's rise, in steps: 0 where it stays.)
    let mut rise = vec![0i32; list.len()];
    for &(i, height) in heights {
        let Some(tile) = list.get(i) else { continue };
        let was = tile.integer("Tile_Height").unwrap_or(0) as i32;
        if was == height && tile.get("Tile_Height").is_some() {
            continue;
        }
        edits.push(Edit::SetField {
            key: files.are,
            path: GffPath::root().item("Tile_List", i),
            label: "Tile_Height".into(),
            value: Some(Value::Int(height)),
        });
        rise[i] = height.saturating_sub(was);
    }
    if width == 0 || rise.iter().all(|&r| r == 0) {
        return edits;
    }
    // (How far a point rises, metres: by the tile under it, or the edge
    // tile nearest it.)
    let up = |p: Vec3| -> f32 {
        nearest_tile(width, list.len(), p.x, p.y).map_or(0.0, |i| rise[i] as f32 * step)
    };
    edits.extend(rise_edits(files.git, files.git_root, &up));
    edits
}

/// The edits that raise what stands in an area (its GIT `git_root`) by
/// `up` at each point (metres, below 0 down; given the point, its height
/// as it stands): each object at its position; a trigger's or an
/// encounter's outline points each by `up` under them (kept relative to
/// its `ZPosition`), and an encounter's spawn points by theirs, so an
/// outline across ground that rose and ground that stayed keeps to it.
/// Shift Height's `up` is a tile's own rise ([`tile_height_edits`]);
/// Flatten Tiles' and Keep connections' is the change of the ground under
/// each point.
pub fn rise_edits(git: ResKey, git_root: &Struct, up: &dyn Fn(Vec3) -> f32) -> Vec<Edit> {
    let mut edits = Vec::new();
    for kind in ObjectKind::ALL {
        for (index, s) in git_root.list(kind.list()).unwrap_or(&[]).iter().enumerate() {
            let o = AreaObject::placed(kind, index, s);
            let by = up(o.position);
            if !kind.has_outline() {
                if by != 0.0 {
                    let to = o.position + Vec3::Z * by;
                    edits.extend(move_edits(git, &o, s, to, o.rotation));
                }
                continue;
            }
            let z = o.position.z;
            let at = |x: f32, y: f32| up(Vec3::new(x, y, z));
            edits.extend(outline_rise_edits(git, &o, s, by, &at));
        }
    }
    edits
}

/// The edits that raise a trigger or an encounter `o` (its GIT struct `s`)
/// by `by` metres at its position, each point of its outline by `up` at
/// that point (kept relative to the position: a point raised as far as
/// the position keeps its field) and an encounter's spawn points by `up`
/// at each.
fn outline_rise_edits(
    git: ResKey,
    o: &AreaObject,
    s: &Struct,
    by: f32,
    up: &dyn Fn(f32, f32) -> f32,
) -> Vec<Edit> {
    let path = GffPath::root().item(o.kind.list(), o.index);
    let set = |path: GffPath, label: &str, value: f32| Edit::SetField {
        key: git,
        path,
        label: label.into(),
        value: Some(Value::Float(value)),
    };
    let mut out = Vec::new();
    let [_, _, z_label] = mg_module::placement::position_fields(o.kind);
    if by != 0.0 {
        out.push(set(path.clone(), z_label, s.float(z_label).unwrap_or(o.position.z) + by));
    }
    if let Some([x, y, z]) = mg_module::placement::point_fields(o.kind) {
        for (i, p) in s.list("Geometry").unwrap_or(&[]).iter().enumerate() {
            let f = |label: &str| p.float(label).unwrap_or(0.0);
            let point = up(o.position.x + f(x), o.position.y + f(y));
            if point != by {
                out.push(set(path.item("Geometry", i), z, f(z) + point - by));
            }
        }
    }
    if o.kind == ObjectKind::Encounter {
        for (i, p) in s.list("SpawnPointList").unwrap_or(&[]).iter().enumerate() {
            let f = |label: &str| p.float(label).unwrap_or(0.0);
            let point = up(f("X"), f("Y"));
            if point != 0.0 {
                out.push(set(path.item("SpawnPointList", i), "Z", f("Z") + point));
            }
        }
    }
    out
}

/// The index of the tile under (`x`, `y`) in an area of `tiles` tiles
/// `width` to a row, or past its edge the edge tile nearest the point;
/// `None` for a coordinate that is no number or an area of no tiles.
pub fn nearest_tile(width: usize, tiles: usize, x: f32, y: f32) -> Option<usize> {
    if width == 0 || tiles == 0 || !x.is_finite() || !y.is_finite() {
        return None;
    }
    let rows = tiles.div_ceil(width);
    let cell = |v: f32, n: usize| ((v / crate::TILE_SIZE).floor().max(0.0) as usize).min(n - 1);
    let (column, row) = (cell(x, width), cell(y, rows));
    Some((row * width + column).min(tiles - 1))
}

/// The most steps up or down Shift Height takes a tile: the heights
/// Moonglow reads ([`mg_tiles::MAX_HEIGHT`]; the game stands a tile at
/// -3 to 1000 steps where it says, and no limit of its own was found).
pub const SHIFT_LIMIT: i32 = mg_tiles::MAX_HEIGHT;

/// Why Shift Height refuses: a tile (its `Tile_List` index) would stand
/// at `height` steps, past [`SHIFT_LIMIT`]; `count` tiles in all would.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShiftRefused {
    pub tile: usize,
    pub height: i64,
    pub count: usize,
}

/// Shift Height: the tiles `tiles` (`Tile_List` indices; every tile of
/// the area with `None`) raised `by` steps (lowered, below 0), each from
/// its own height, and what stands on them with them
/// ([`tile_height_edits`]). Refused, writing nothing, where a tile would
/// go past [`SHIFT_LIMIT`] steps either way.
pub fn shift_height_edits(
    files: &AreaFiles,
    step: f32,
    tiles: Option<&[usize]>,
    by: i32,
) -> Result<Vec<Edit>, ShiftRefused> {
    let list = files.are_root.list("Tile_List").unwrap_or(&[]);
    let all: Vec<usize>;
    let tiles = match tiles {
        Some(t) => t,
        None => {
            all = (0..list.len()).collect();
            &all
        }
    };
    let mut heights = Vec::new();
    let mut refused: Option<ShiftRefused> = None;
    for &i in tiles {
        let Some(tile) = list.get(i) else { continue };
        let height = tile.integer("Tile_Height").unwrap_or(0) + i64::from(by);
        match i32::try_from(height) {
            Ok(h) if h.abs() <= SHIFT_LIMIT => heights.push((i, h)),
            _ => match refused.as_mut() {
                Some(r) => r.count += 1,
                None => refused = Some(ShiftRefused { tile: i, height, count: 1 }),
            },
        }
    }
    match refused {
        Some(r) => Err(r),
        None => Ok(tile_height_edits(files, step, &heights)),
    }
}

/// The edits that delete `objects` (kind and index in its list) from the
/// GIT `git`: from the end of each list, so that the indices stay valid.
pub fn delete_edits(git: ResKey, objects: &[(ObjectKind, usize)]) -> Vec<Edit> {
    let mut by_list: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (kind, index) in objects {
        by_list.entry(kind.list()).or_default().push(*index);
    }
    let mut edits = Vec::new();
    for (list, mut indices) in by_list {
        indices.sort_unstable();
        indices.dedup();
        for index in indices.into_iter().rev() {
            edits.push(Edit::remove_item(git, GffPath::root(), list, index));
        }
    }
    edits
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_core::{ResRef, ResType};
    use std::f32::consts::FRAC_PI_2;

    fn git() -> ResKey {
        ResKey::new(ResRef::from_str("area").unwrap(), ResType::GIT)
    }

    fn object(kind: ObjectKind, position: Vec3, rotation: f32) -> AreaObject {
        AreaObject {
            kind,
            index: 2,
            position,
            rotation,
            facing: None,
            tag: String::new(),
            template: None,
            preview: None,
            problem: None,
            outline: Vec::new(),
            laid: 0,
            visual: None,
            scopes: Vec::new(),
            is_static: false,
            trigger_type: 0,
            conversation: None,
            spawn_points: Vec::new(),
            spawn_facings: Vec::new(),
            locked: false,
            lifted: false,
            outline_color: None,
            state: 0,
            key: None,
            trap: None,
        }
    }

    /// Scale alone, as a creature's Properties set it: what Adjust Location
    /// writes for it, the rest of the transform and the other scopes left,
    /// and nothing of it left at 1 where it said nothing else.
    #[test]
    fn a_scale_is_written_and_taken_away_alone() {
        let given = |s: &Struct, x: f32| {
            let mut out = s.clone();
            for (label, value) in scale_fields(s, x) {
                match value {
                    Some(v) => out.set(label, v),
                    None => _ = out.remove(label),
                }
            }
            out
        };
        let plain = Struct::new(4);
        assert_eq!(scale_fields(&plain, 1.0), [], "nothing for nothing");
        let two = given(&plain, 2.0);
        let v = crate::VisualTransform { scale: Vec3::splat(2.0), ..Default::default() };
        let mut adjusted = plain.clone();
        adjusted.set("VisTransformList", visual_transform_list(v));
        assert_eq!(two, adjusted, "as Adjust Location writes it");
        assert_eq!((scale_of(&plain), scale_of(&two)), (1.0, 2.0));
        assert_eq!(scale_fields(&two, 2.0), [], "it has it");
        assert_eq!(given(&two, 1.0), plain, "taken away");

        // Over a blueprint that has one, 1 leaves an entry at rest, on an
        // object that has none too; else nothing is left.
        let mut bp = plain.clone();
        let rest = visual_transform_list(crate::VisualTransform::default());
        let over = |s: &Struct, x: f32, bp: Option<&Struct>| {
            scale_fields_over(s, x, bp).into_iter().map(|(_, v)| v).collect::<Vec<_>>()
        };
        let mut tilt = plain.clone();
        let leaning = crate::VisualTransform { rotate: Vec3::X, ..Default::default() };
        tilt.set("VisTransformList", visual_transform_list(leaning));
        assert_eq!(over(&two, 1.0, Some(&bp)), [None]);
        assert_eq!(over(&two, 1.0, None), [None], "no blueprint found");
        bp.set("VisTransformList", rest.clone());
        assert_eq!(over(&two, 1.0, Some(&bp)), [None], "a blueprint at rest is as none");
        for bp in [&adjusted, &tilt] {
            assert_eq!(over(&two, 1.0, Some(bp)), [Some(rest.clone())]);
            let big = given(&tilt, 2.0);
            assert_eq!(over(&big, 1.0, Some(bp)), [tilt.get("VisTransformList").cloned()]);
            assert_eq!(over(&plain, 1.0, Some(bp)), [Some(rest.clone())]);
            assert_eq!(over(&plain, 2.0, Some(bp)), [adjusted.get("VisTransformList").cloned()]);
        }
        assert_eq!(over(&bp, 1.0, Some(&two)), [], "it has the entry");

        // A part's own transform stays, before and after.
        let mut head = Struct::new(6);
        head.set("Scope", Value::Int(254));
        let mut parts = plain.clone();
        parts.set("VisTransformList", Value::List(vec![head.clone()]));
        let both = given(&parts, 0.5);
        assert_eq!(both.list("VisTransformList").unwrap()[1], head);
        assert_eq!(scale_of(&both), 0.5);
        assert_eq!(given(&both, 1.0), parts);

        // Turned, sped up, with a lerp, or with a field of its own: kept.
        let turned = crate::VisualTransform { rotate: Vec3::new(0.0, 30.0, 0.0), ..v };
        let mut lerp = Struct::new(0);
        lerp.set("ValueTo", Value::Float(1.0));
        lerp.set("ValueFrom", Value::Float(0.0));
        for (label, value) in [
            ("RotateX", axis(30.0)),
            ("AnimationSpeed", axis(2.0)),
            ("TranslateZ", Value::Struct(lerp)),
            ("Mine", Value::Int(1)),
        ] {
            let mut e = visual_transform_entry(v);
            e.set(label, value.clone());
            let mut s = plain.clone();
            s.set("VisTransformList", Value::List(vec![e]));
            let one = given(&s, 1.0);
            let list = one.list("VisTransformList").expect(label);
            assert_eq!((list.len(), list[0].get(label)), (1, Some(&value)), "{label}");
            assert_eq!(scale_of(&one), 1.0);
        }
        let mut s = plain.clone();
        s.set("VisTransformList", visual_transform_list(turned));
        let set = crate::VisualTransform::read(&given(&s, 3.0)).unwrap();
        assert_eq!((set.scale, set.rotate), (Vec3::splat(3.0), turned.rotate));

        // The older struct is read, and gives way to the list; uneven axes
        // stay until the scale is another.
        let mut old = Struct::new(6);
        old.set("ScaleX", Value::Float(1.5));
        let mut s = plain.clone();
        s.set("VisualTransform", Value::Struct(old));
        assert_eq!((scale_of(&s), scale_fields(&s, 1.5)), (1.5, Vec::new()));
        assert_eq!(given(&s, 2.0), two);
        assert_eq!(given(&s, 1.0), plain);
    }

    /// A static placeable is drawn upright whatever visual transform its
    /// file has, as the game draws it.
    #[test]
    fn a_static_placeable_takes_no_visual_transform() {
        let mut o = object(ObjectKind::Placeable, Vec3::new(1.0, 2.0, 0.0), 0.5);
        o.visual = Some(crate::VisualTransform {
            rotate: Vec3::new(30.0, 20.0, 45.0),
            ..Default::default()
        });
        let upright = AreaObject { rotation: o.client_rotation(), ..o.clone() }.transform();
        assert_ne!(o.model_transform(), upright);
        o.is_static = true;
        assert_eq!(o.model_transform(), upright);
    }

    /// Each turn as the game client draws it (`visual_transforms_look`):
    /// X Rotation about the upright axis, Y Rotation about the model's X,
    /// Z Rotation about its Y, made in that order outside in; the model
    /// scaled by `ScaleX` every way; translated along the object's axes,
    /// not the turned ones.
    #[test]
    fn a_visual_transform_turns_the_model_as_the_game_draws_it() {
        let near = |a: Vec3, b: Vec3| (a - b).length() < 1e-5;
        let turned = |rotate: Vec3, p: Vec3| {
            crate::VisualTransform { rotate, ..Default::default() }.matrix().transform_point3(p)
        };
        // X Rotation: east to north, upright stays upright.
        assert!(near(turned(Vec3::new(90.0, 0.0, 0.0), Vec3::X), Vec3::Y));
        assert!(near(turned(Vec3::new(90.0, 0.0, 0.0), Vec3::Z), Vec3::Z));
        // Y Rotation: the top tips south (about east).
        assert!(near(turned(Vec3::new(0.0, 90.0, 0.0), Vec3::Z), -Vec3::Y));
        // Z Rotation: the top leans east (about north).
        assert!(near(turned(Vec3::new(0.0, 0.0, 90.0), Vec3::Z), Vec3::X));
        // Tipped, then turned: the top leans east.
        assert!(near(turned(Vec3::new(90.0, 90.0, 0.0), Vec3::Z), Vec3::X));
        // Leaned, then tipped: the leaned top (east) stays east.
        assert!(near(turned(Vec3::new(0.0, 90.0, 90.0), Vec3::Z), Vec3::X));
        // The builder's mirror: X Rotation -50.8 leaves it upright.
        let mirror = crate::VisualTransform {
            scale: Vec3::splat(0.46),
            rotate: Vec3::new(-50.8, 0.0, 0.0),
            translate: Vec3::ZERO,
        };
        assert!(near(mirror.matrix().transform_point3(Vec3::Z), Vec3::Z * 0.46));
        // `ScaleX` alone scales it every way; Y and Z are not read.
        let x_only = crate::VisualTransform { scale: Vec3::new(0.46, 1.0, 1.0), ..mirror };
        assert_eq!(x_only.matrix(), mirror.matrix());
        // A translation along the object's axes, whatever the turn.
        let moved = crate::VisualTransform {
            rotate: Vec3::new(90.0, 0.0, 0.0),
            translate: Vec3::new(0.6, 0.0, 0.5),
            ..Default::default()
        };
        assert!(near(moved.matrix().transform_point3(Vec3::ZERO), Vec3::new(0.6, 0.0, 0.5)));
    }

    /// Adjust Location's fields as the GIT gets them: `VisTransformList`
    /// with one entry for scope 0 (struct 6): `Scope`, then
    /// `AnimationSpeed` and each axis as a struct (0) of `TimerType`,
    /// `ValueTo` and `LerpType`, as Aurora writes them; another scope's
    /// entry stays, the older `VisualTransform` goes, and it reads back
    /// as given. Nothing is written when nothing changes.
    #[test]
    fn adjust_location_writes_the_git_s_visual_transform_fields() {
        let v = crate::VisualTransform {
            scale: Vec3::splat(0.46),
            rotate: Vec3::new(-50.8, 0.0, 0.0),
            translate: Vec3::new(0.0, 0.0, 0.25),
        };
        let o = object(ObjectKind::Placeable, Vec3::new(7.87, 14.352, 0.51), 1.5643);
        let mut s = Struct::new(9);
        s.set("Static", Value::Byte(0));
        let mut head = Struct::new(6);
        head.set("Scope", Value::Int(254));
        s.set("VisTransformList", Value::List(vec![head.clone()]));
        s.set("VisualTransform", Value::Struct(Struct::new(6)));
        let edits = visual_transform_edits(git(), &o, &s, v);
        assert_eq!(labels(&edits), ["1VisTransformList", "1VisualTransform"]);
        let mut after = s.clone();
        for e in &edits {
            let Edit::SetField { label, value, path, .. } = e else { panic!("{e:?}") };
            assert_eq!(*path, GffPath::root().item("Placeable List", 2));
            match value {
                Some(v) => after.set(label, v.clone()),
                None => {
                    after.remove(label);
                }
            }
        }
        assert!(!after.contains("VisualTransform"));
        let list = after.list("VisTransformList").unwrap();
        assert_eq!(list.len(), 2, "the head's entry stays");
        assert_eq!(list[1], head);
        let entry = &list[0];
        assert_eq!(entry.id, 6);
        let fields: Vec<String> =
            entry.fields.iter().map(|f| f.label.to_string_lossy().to_string()).collect();
        assert_eq!(
            fields,
            [
                "Scope",
                "AnimationSpeed",
                "ScaleX",
                "ScaleY",
                "ScaleZ",
                "RotateX",
                "RotateY",
                "RotateZ",
                "TranslateX",
                "TranslateY",
                "TranslateZ"
            ]
        );
        assert_eq!(entry.get("Scope"), Some(&Value::Int(0)));
        for f in &entry.fields[1..] {
            let Value::Struct(axis) = &f.value else { panic!("{f:?}") };
            assert_eq!(axis.id, 0);
            let parts: Vec<_> = axis.fields.iter().map(|f| f.label.to_string_lossy()).collect();
            assert_eq!(parts, ["TimerType", "ValueTo", "LerpType"]);
            assert_eq!(axis.get("TimerType"), Some(&Value::Int(0)));
            assert_eq!(axis.get("LerpType"), Some(&Value::Int(0)));
        }
        let value = |label: &str| entry.child(label).and_then(|a| a.float("ValueTo"));
        assert_eq!(value("ScaleY"), Some(0.46));
        assert_eq!(value("RotateX"), Some(-50.8));
        assert_eq!(value("AnimationSpeed"), Some(1.0));
        assert_eq!(crate::VisualTransform::read(&after), Some(v));
        assert!(visual_transform_edits(git(), &o, &after, v).is_empty(), "nothing changes");
        // None, and none given: nothing written.
        let bare = Struct::new(9);
        assert!(visual_transform_edits(git(), &o, &bare, Default::default()).is_empty());
    }

    /// An entry the object has is changed axis by axis: an axis Adjust
    /// Location leaves as it was keeps what it has (a lerp in progress,
    /// a speed), and the animation speed is set when asked.
    #[test]
    fn adjust_location_keeps_what_it_does_not_change() {
        let o = object(ObjectKind::Creature, Vec3::ZERO, 0.0);
        let mut s = Struct::new(4);
        let Value::List(mut list) = visual_transform_list(crate::VisualTransform::default()) else {
            unreachable!()
        };
        let mut lerp = Struct::new(0);
        for (label, v) in [("ValueFrom", 0.0), ("ValueTo", 90.0), ("LerpDuration", 60.0)] {
            lerp.set(label, Value::Float(v));
        }
        lerp.set("LerpType", Value::Int(1));
        list[0].set("RotateX", Value::Struct(lerp.clone()));
        s.set("VisTransformList", Value::List(list));
        let apply = |s: &Struct, edits: &[Edit]| {
            let mut after = s.clone();
            for e in edits {
                if let Edit::SetField { label, value: Some(v), .. } = e {
                    after.set(label, v.clone());
                }
            }
            after
        };
        // Scale changed: the lerp's axis kept whole.
        let mut v = crate::VisualTransform::read(&s).unwrap();
        assert_eq!(v.rotate.x, 90.0, "the lerp's goal");
        v.scale = Vec3::splat(2.0);
        let after = apply(&s, &visual_transform_edits(git(), &o, &s, v));
        let entry = &after.list("VisTransformList").unwrap()[0];
        assert_eq!(entry.child("RotateX"), Some(&lerp));
        assert_eq!(entry.child("ScaleX").and_then(|a| a.float("ValueTo")), Some(2.0));
        // The speed alone.
        let edits = visual_transform_edits_with(git(), &o, &after, v, Some(1.5));
        let sped = apply(&after, &edits);
        let entry = &sped.list("VisTransformList").unwrap()[0];
        assert_eq!(entry.child("AnimationSpeed").and_then(|a| a.float("ValueTo")), Some(1.5));
        assert_eq!(entry.child("RotateX"), Some(&lerp));
        assert!(visual_transform_edits_with(git(), &o, &sped, v, Some(1.5)).is_empty());
        // The lerp's axis set to another value: a plain axis from then on.
        v.rotate.x = 45.0;
        let set = apply(&sped, &visual_transform_edits(git(), &o, &sped, v));
        let rotate = set.list("VisTransformList").unwrap()[0].child("RotateX").unwrap().clone();
        assert_eq!(rotate.float("ValueTo"), Some(45.0));
        assert!(!rotate.contains("ValueFrom") && !rotate.contains("LerpDuration"));
        // None before: a new entry with the speed.
        let bare = Struct::new(4);
        let edits = visual_transform_edits_with(git(), &o, &bare, Default::default(), Some(2.0));
        let new = apply(&bare, &edits);
        let entry = &new.list("VisTransformList").unwrap()[0];
        assert_eq!(entry.child("AnimationSpeed").and_then(|a| a.float("ValueTo")), Some(2.0));
    }

    fn labels(edits: &[Edit]) -> Vec<String> {
        edits
            .iter()
            .map(|e| match e {
                Edit::SetField { label, path, .. } => format!("{}{label}", path.0.len()),
                _ => String::new(),
            })
            .collect()
    }

    /// A tile's height set alone: its `Tile_Height`, and nothing else of
    /// the area's tiles; what stands on it rises with it, the rest stays.
    #[test]
    fn a_tile_s_height_is_set_alone_and_what_stands_on_it_rises() {
        let tile = |h: i32| {
            let mut t = Struct::new(1);
            t.set("Tile_ID", Value::Int(3));
            t.set("Tile_Height", Value::Int(h));
            t
        };
        let mut are = Struct::new(0xffff_ffff);
        are.set("Width", Value::Int(2));
        are.set("Tile_List", Value::List(vec![tile(0), tile(0), tile(1), tile(0)]));
        let point = |x: f32, y: f32| {
            let mut s = Struct::new(5);
            for (label, v) in [("XPosition", x), ("YPosition", y), ("ZPosition", 0.0)] {
                s.set(label, Value::Float(v));
            }
            s
        };
        let mut git_root = Struct::new(0xffff_ffff);
        git_root.set("WaypointList", Value::List(vec![point(15.0, 5.0), point(5.0, 5.0)]));
        let files = AreaFiles {
            are: ResKey::new(ResRef::from_str("area").unwrap(), ResType::ARE),
            are_root: &are,
            git: git(),
            git_root: &git_root,
        };
        // Tile 1 (south-east) two steps of 5 m up; tile 2 kept at 1.
        let edits = tile_height_edits(&files, 5.0, &[(1, 2), (2, 1)]);
        let [tile_edit, raised] = edits.as_slice() else { panic!("{edits:?}") };
        let Edit::SetField { key, path, label, value } = tile_edit else { panic!() };
        assert_eq!(
            (key, path, label.as_str(), value),
            (
                &files.are,
                &GffPath::root().item("Tile_List", 1),
                "Tile_Height",
                &Some(Value::Int(2))
            )
        );
        let Edit::SetField { path, label, value, .. } = raised else { panic!() };
        assert_eq!(path, &GffPath::root().item("WaypointList", 0));
        assert_eq!((label.as_str(), value), ("ZPosition", &Some(Value::Float(10.0))));
        // Down below 0: as far.
        let edits = tile_height_edits(&files, 5.0, &[(0, -1)]);
        assert_eq!(labels(&edits), ["1Tile_Height", "1ZPosition"]);
        let Edit::SetField { value, .. } = &edits[1] else { panic!() };
        assert_eq!(value, &Some(Value::Float(-5.0)));
    }

    /// An area of `width` by `rows` tiles at `heights` (row by row), its
    /// ARE root; and an empty GIT root.
    fn shift_area(width: i32, heights: &[i32]) -> (Struct, Struct) {
        let tiles = heights
            .iter()
            .map(|&h| {
                let mut t = Struct::new(1);
                t.set("Tile_ID", Value::Int(0));
                t.set("Tile_Height", Value::Int(h));
                t
            })
            .collect();
        let mut are = Struct::new(0xffff_ffff);
        are.set("Width", Value::Int(width));
        are.set("Tile_List", Value::List(tiles));
        (are, Struct::new(0xffff_ffff))
    }

    /// A placed object of `kind` at `at`, as its kind's fields have it;
    /// with `outline`'s points (relative to it) for a trigger or an
    /// encounter, and `spawns` (absolute) for an encounter.
    fn placed_at(kind: ObjectKind, at: Vec3, outline: &[Vec3], spawns: &[Vec3]) -> Struct {
        let mut s = Struct::new(kind.struct_id());
        let labels = mg_module::placement::position_fields(kind);
        for (label, v) in labels.iter().zip(at.to_array()) {
            s.set(label, Value::Float(v));
        }
        if kind.has_bearing() {
            s.set("Bearing", Value::Float(0.0));
        }
        if let Some(fields) = mg_module::placement::point_fields(kind) {
            let points = outline
                .iter()
                .map(|p| {
                    let mut q = Struct::new(3);
                    for (label, v) in fields.iter().zip(p.to_array()) {
                        q.set(label, Value::Float(v));
                    }
                    q
                })
                .collect();
            s.set("Geometry", Value::List(points));
        }
        if kind == ObjectKind::Encounter {
            let points = spawns
                .iter()
                .map(|p| {
                    let mut q = Struct::new(0);
                    for (label, v) in ["X", "Y", "Z"].iter().zip(p.to_array()) {
                        q.set(label, Value::Float(v));
                    }
                    q.set("Orientation", Value::Float(0.0));
                    q
                })
                .collect();
            s.set("SpawnPointList", Value::List(points));
        }
        s
    }

    /// The ARE and GIT roots with `edits` made, by their paths.
    fn applied(are: &Struct, git_root: &Struct, edits: &[Edit]) -> (Struct, Struct) {
        let (mut are, mut git_root) = (are.clone(), git_root.clone());
        for e in edits {
            let Edit::SetField { key, path, label, value: Some(v) } = e else { panic!("{e:?}") };
            let root = if key.restype == ResType::ARE { &mut are } else { &mut git_root };
            path.get_mut(root).expect("the edit's place").set(label, v.clone());
        }
        (are, git_root)
    }

    fn area_files<'a>(are: &'a Struct, git_root: &'a Struct) -> AreaFiles<'a> {
        AreaFiles {
            are: ResKey::new(ResRef::from_str("area").unwrap(), ResType::ARE),
            are_root: are,
            git: git(),
            git_root,
        }
    }

    fn tile_heights(are: &Struct) -> Vec<i64> {
        let list = are.list("Tile_List").unwrap();
        list.iter().map(|t| t.integer("Tile_Height").unwrap()).collect()
    }

    /// Shift Height on all of an area's tiles: every tile `by` steps from
    /// its own height, and every kind of object with them, as far:
    /// creatures, doors, encounters (their spawn points too), items,
    /// placeables, sounds, stores, triggers and waypoints, a trigger and
    /// an encounter with their outlines; one past the area's east edge
    /// (where Aurora stands a transition at its first point) too.
    #[test]
    fn shift_height_moves_every_kind_of_object() {
        let (are, mut git_root) = shift_area(2, &[0, 1, -1, 2]);
        let square = [Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 0.1)];
        for (n, kind) in ObjectKind::ALL.into_iter().enumerate() {
            let at = Vec3::new(3.0 + n as f32, 4.0, 0.5);
            let spawns = [Vec3::new(4.0, 6.0, 0.5)];
            let mut list = vec![placed_at(kind, at, &square, &spawns)];
            // (A second past the east edge, at x = 20.)
            list.push(placed_at(kind, Vec3::new(20.0, 15.0, 10.0), &square, &spawns));
            git_root.set(kind.list(), Value::List(list));
        }
        let files = area_files(&are, &git_root);
        let edits = shift_height_edits(&files, 5.0, None, 3).unwrap();
        let (are2, git2) = applied(&are, &git_root, &edits);
        assert_eq!(tile_heights(&are2), [3, 4, 2, 5]);
        for kind in ObjectKind::ALL {
            let list = git2.list(kind.list()).unwrap();
            for (index, (s, was)) in list.iter().zip([0.5, 10.0]).enumerate() {
                let o = AreaObject::placed(kind, index, s);
                assert_eq!(o.position.z, was + 15.0, "{kind:?} {index}");
                // (The outline's points go with it: kept relative to it.)
                for (p, q) in o.outline.iter().zip(square) {
                    assert_eq!(p.z, o.position.z + q.z, "{kind:?}'s outline");
                }
            }
            if kind == ObjectKind::Encounter {
                let spawn = &list[0].list("SpawnPointList").unwrap()[0];
                assert_eq!(spawn.float("Z"), Some(15.5), "the spawn point, as far");
                assert_eq!(spawn.float("X"), Some(4.0));
            }
        }
        // Lowered back: as it was, field for field.
        let files = area_files(&are2, &git2);
        let back = shift_height_edits(&files, 5.0, None, -3).unwrap();
        let (are3, git3) = applied(&are2, &git2, &back);
        assert_eq!(are3, are);
        for kind in ObjectKind::ALL {
            assert_eq!(git3.list(kind.list()), git_root.list(kind.list()), "{kind:?}");
        }
    }

    /// Shift Height on selected tiles: those alone, each from its own
    /// height, and only what stands on them; an area transition across
    /// the selection's border keeps each point on its own tile's ground
    /// (absolute heights: `ZPosition` + `PointZ`), its stand point on a
    /// tile left where it was; one on the selected tile's north edge,
    /// past the area, goes up with it.
    #[test]
    fn shift_height_on_selected_tiles_moves_what_stands_on_them() {
        // 2 by 2: tile 1 (south-east) and 3 (north-east) selected.
        let (are, mut git_root) = shift_area(2, &[0, 0, 1, 1]);
        let trigger = |at: Vec3, outline: &[Vec3]| placed_at(ObjectKind::Trigger, at, outline, &[]);
        // Standing on tile 0, its points on tiles 0 and 1.
        let across = trigger(
            Vec3::new(8.0, 5.0, 0.0),
            &[Vec3::ZERO, Vec3::new(4.0, 0.0, 0.025), Vec3::new(4.0, 2.0, 0.025)],
        );
        // On tile 3's north edge (y = 20, past the area).
        let edge = trigger(
            Vec3::new(15.0, 20.0, 5.0),
            &[Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0), Vec3::new(2.0, -1.0, 0.0)],
        );
        git_root.set("TriggerList", Value::List(vec![across, edge]));
        let waypoints = [(5.0, 5.0), (15.0, 5.0), (15.0, 15.0)]
            .map(|(x, y)| placed_at(ObjectKind::Waypoint, Vec3::new(x, y, 0.0), &[], &[]));
        git_root.set("WaypointList", Value::List(waypoints.to_vec()));
        let files = area_files(&are, &git_root);
        let edits = shift_height_edits(&files, 5.0, Some(&[1, 3]), 2).unwrap();
        let (are2, git2) = applied(&are, &git_root, &edits);
        assert_eq!(tile_heights(&are2), [0, 2, 1, 3]);
        let z = |kind: ObjectKind, i: usize| {
            AreaObject::placed(kind, i, &git2.list(kind.list()).unwrap()[i]).position.z
        };
        assert_eq!(
            [0, 1, 2].map(|i| z(ObjectKind::Waypoint, i)),
            [0.0, 10.0, 10.0],
            "on the selected tiles alone"
        );
        let outline = |i: usize| {
            AreaObject::placed(ObjectKind::Trigger, i, &git2.list("TriggerList").unwrap()[i])
                .outline
                .iter()
                .map(|p| p.z)
                .collect::<Vec<_>>()
        };
        assert_eq!(z(ObjectKind::Trigger, 0), 0.0, "its stand point on tile 0");
        assert_eq!(outline(0), [0.0, 10.025, 10.025], "its points on tile 1 up with it");
        assert_eq!(z(ObjectKind::Trigger, 1), 15.0, "past the edge: by the tile nearest");
        assert_eq!(outline(1), [15.0, 15.0, 15.0]);
        // The trigger standing on tile 0 has its ZPosition kept.
        let across = &git2.list("TriggerList").unwrap()[0];
        assert_eq!(across.float("ZPosition"), Some(0.0));
    }

    /// Shift Height takes no tile past ±[`SHIFT_LIMIT`] steps: refused,
    /// saying the first tile that would and how many would, with nothing
    /// written; the limit itself is taken.
    #[test]
    fn shift_height_refuses_heights_past_the_limit() {
        let (are, git_root) = shift_area(2, &[0, 1020, -1020, 5]);
        let files = area_files(&are, &git_root);
        assert_eq!(
            shift_height_edits(&files, 5.0, None, 5),
            Err(ShiftRefused { tile: 1, height: 1025, count: 1 })
        );
        assert_eq!(
            shift_height_edits(&files, 5.0, None, -5),
            Err(ShiftRefused { tile: 2, height: -1025, count: 1 })
        );
        assert_eq!(
            shift_height_edits(&files, 5.0, None, i32::MAX),
            Err(ShiftRefused { tile: 0, height: i64::from(i32::MAX), count: 4 })
        );
        let up = shift_height_edits(&files, 5.0, None, 4).unwrap();
        assert_eq!(tile_heights(&applied(&are, &git_root, &up).0), [4, 1024, -1016, 9]);
        // Not on the tile selected: taken.
        let up = shift_height_edits(&files, 5.0, Some(&[0, 3]), 5).unwrap();
        assert_eq!(tile_heights(&applied(&are, &git_root, &up).0), [5, 1020, -1020, 10]);
        assert_eq!(shift_height_edits(&files, 5.0, None, 0), Ok(Vec::new()));
    }

    #[test]
    fn moving_writes_only_what_changes() {
        let mut s = Struct::new(4);
        for (label, v) in [
            ("XPosition", 1.0),
            ("YPosition", 2.0),
            ("ZPosition", 0.0),
            ("XOrientation", 0.3),
            ("YOrientation", 0.954),
        ] {
            s.set(label, Value::Float(v));
        }
        let o = object(ObjectKind::Creature, Vec3::new(1.0, 2.0, 0.0), 0.3);
        let edits = move_edits(git(), &o, &s, Vec3::new(4.0, 2.0, 0.0), 0.3);
        assert_eq!(labels(&edits), ["1XPosition"]);
        let Edit::SetField { path, value, .. } = &edits[0] else { unreachable!() };
        assert_eq!(path, &GffPath::root().item("Creature List", 2));
        assert_eq!(value, &Some(Value::Float(4.0)));
        // Turning writes the orientation vector along the new facing.
        let edits = move_edits(git(), &o, &s, o.position, 0.0);
        assert_eq!(labels(&edits), ["1XOrientation", "1YOrientation"]);
        let Edit::SetField { value: Some(Value::Float(y)), .. } = &edits[1] else { panic!() };
        assert!((y - 1.0).abs() < 1e-6, "facing north");
    }

    #[test]
    fn placeables_turn_by_bearing_and_encounters_take_their_spawn_points() {
        let mut p = Struct::new(9);
        p.set("Bearing", Value::Float(0.0));
        let o = object(ObjectKind::Placeable, Vec3::ZERO, 0.0);
        let edits = move_edits(git(), &o, &p, Vec3::new(0.0, 0.0, 1.0), 1.0);
        assert_eq!(labels(&edits), ["1X", "1Y", "1Z", "1Bearing"]);
        let mut e = Struct::new(7);
        let mut spawn = Struct::new(2);
        spawn.set("X", Value::Float(5.0));
        spawn.set("Y", Value::Float(5.0));
        e.set("SpawnPointList", Value::List(vec![spawn]));
        let o = object(ObjectKind::Encounter, Vec3::ZERO, 0.0);
        let edits = move_edits(git(), &o, &e, Vec3::new(2.0, 0.0, 0.0), 0.0);
        assert_eq!(labels(&edits), ["1XPosition", "1YPosition", "1ZPosition", "2X"]);
        let Edit::SetField { value, .. } = &edits[3] else { unreachable!() };
        assert_eq!(value, &Some(Value::Float(7.0)));
    }

    #[test]
    fn a_trigger_turns_by_its_outline_and_an_encounter_takes_its_spawn_points_round() {
        let point = |labels: [&str; 2], x: f32, y: f32| {
            let mut p = Struct::new(3);
            p.set(labels[0], Value::Float(x));
            p.set(labels[1], Value::Float(y));
            p
        };
        let mut t = Struct::new(1);
        t.set("Geometry", Value::List(vec![point(["PointX", "PointY"], 2.0, 0.0)]));
        let o = object(ObjectKind::Trigger, Vec3::new(1.0, 1.0, 0.0), 0.0);
        let turned = moved(&o, &t, o.position, FRAC_PI_2);
        let p = &turned.list("Geometry").unwrap()[0];
        let (x, y) = (p.float("PointX").unwrap(), p.float("PointY").unwrap());
        assert!(x.abs() < 1e-5 && (y - 2.0).abs() < 1e-5, "{x}, {y}");
        // Not turned: nothing of the outline is written.
        let unturned = move_edits(git(), &o, &t, o.position, 0.0);
        assert!(labels(&unturned).iter().all(|l| l.starts_with('1')), "{unturned:?}");

        let mut e = Struct::new(7);
        e.set("Geometry", Value::List(vec![point(["X", "Y"], 0.0, 3.0)]));
        let mut spawn = point(["X", "Y"], 3.0, 1.0);
        spawn.set("Orientation", Value::Float(0.5));
        e.set("SpawnPointList", Value::List(vec![spawn]));
        let o = object(ObjectKind::Encounter, Vec3::new(1.0, 1.0, 0.0), 0.0);
        let turned = moved(&o, &e, o.position, FRAC_PI_2);
        let p = &turned.list("Geometry").unwrap()[0];
        assert!((p.float("X").unwrap() + 3.0).abs() < 1e-5 && p.float("Y").unwrap().abs() < 1e-5);
        let s = &turned.list("SpawnPointList").unwrap()[0];
        let (x, y) = (s.float("X").unwrap(), s.float("Y").unwrap());
        assert!((x - 1.0).abs() < 1e-5 && (y - 3.0).abs() < 1e-5, "{x}, {y}");
        assert!((s.float("Orientation").unwrap() - 0.5 - FRAC_PI_2).abs() < 1e-5);
    }

    /// A trigger moved across ground of another height, by the edits
    /// (a drag, Adjust Location) and as a copy (a paste), has each point at
    /// the ground under it plus the lift, against its `ZPosition` (here 2);
    /// one moved up alone, or turned and moved with no ground to read,
    /// keeps its points' heights. An encounter keeps its points.
    #[test]
    fn a_trigger_moved_across_the_ground_is_put_back_on_it() {
        let lift = mg_module::instances::OUTLINE_LIFT;
        // Ground 0 west of x 10, 4 east of it, 7 at y 20 and above; none
        // past x 40.
        let at = |p: glam::Vec2, _near: f32| -> Option<f32> {
            (p.x < 40.0).then_some(if p.y >= 20.0 {
                7.0
            } else if p.x < 10.0 {
                0.0
            } else {
                4.0
            })
        };
        let ground: GroundAt<'_> = &at;
        let point = |x: f32, y: f32, z: f32| {
            let mut p = Struct::new(3);
            for (l, v) in [("PointX", x), ("PointY", y), ("PointZ", z)] {
                p.set(l, Value::Float(v));
            }
            p
        };
        let mut t = Struct::new(1);
        for (l, v) in [("XPosition", 2.0), ("YPosition", 2.0), ("ZPosition", 2.0)] {
            t.set(l, Value::Float(v));
        }
        // On ground 0 at height 2: the points at -2 + 0.025.
        let on = -2.0 + lift;
        let corners = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let points = corners.iter().map(|&(x, y)| point(x, y, on)).collect();
        t.set("Geometry", Value::List(points));
        let o = object(ObjectKind::Trigger, Vec3::new(2.0, 2.0, 2.0), 0.0);
        let heights = |s: &Struct| -> Vec<f32> {
            let z = s.float("ZPosition").unwrap();
            let g = s.list("Geometry").unwrap();
            g.iter().map(|p| z + p.float("PointZ").unwrap()).collect()
        };
        // Moved east: two corners over ground 4, two still over 0.
        let copy = moved_on(&o, &t, Vec3::new(7.0, 2.0, 2.0), 0.0, Some(ground));
        for (h, want) in heights(&copy).iter().zip([0.0, 4.0, 4.0, 0.0]) {
            assert!((h - want - lift).abs() < 1e-5, "{:?}", heights(&copy));
        }
        // As edits: the position and the two points that change.
        let edits = move_edits_on(git(), &o, &t, Vec3::new(7.0, 2.0, 2.0), 0.0, Some(ground));
        assert_eq!(labels(&edits), ["1XPosition", "2PointZ", "2PointZ"], "{edits:?}");
        // Moved north and raised 1 at once: on ground 7, 1 above it.
        let copy = moved_on(&o, &t, Vec3::new(2.0, 20.0, 3.0), 0.0, Some(ground));
        assert!(heights(&copy).iter().all(|h| (h - 8.0 - lift).abs() < 1e-5));
        // Up alone: no point written.
        let up = move_edits_on(git(), &o, &t, Vec3::new(2.0, 2.0, 3.0), 0.0, Some(ground));
        assert_eq!(labels(&up), ["1ZPosition"]);
        // A copy put where the original stands (pasted into another
        // area there) is put on that ground too: the copy, not the edits.
        let other = |_: glam::Vec2, _: f32| Some(1.0);
        let copy = moved_on(&o, &t, o.position, 0.0, Some(&other));
        assert!(heights(&copy).iter().all(|h| (h - 1.0 - lift).abs() < 1e-5));
        let edits = move_edits_on(git(), &o, &t, o.position, 0.0, Some(&other));
        assert!(edits.is_empty(), "{edits:?}");
        // Turned in place: the points turn and are put on the ground.
        let copy = moved_on(&o, &t, o.position, FRAC_PI_2, Some(ground));
        assert!(heights(&copy).iter().all(|h| (h - lift).abs() < 1e-5));
        // Past the ground's end: those points keep their heights.
        let copy = moved_on(&o, &t, Vec3::new(37.0, 2.0, 2.0), 0.0, Some(ground));
        assert_eq!(
            heights(&copy).iter().map(|h| (h - lift).round()).collect::<Vec<_>>(),
            [4.0, 0.0, 0.0, 4.0]
        );
        // No ground: nothing of the outline written, moved or not.
        let unturned = move_edits(git(), &o, &t, Vec3::new(9.0, 9.0, 2.0), 0.0);
        assert_eq!(labels(&unturned), ["1XPosition", "1YPosition"]);
        // An encounter's points are left as they are.
        let mut e = t.clone();
        e.id = 7;
        let o = object(ObjectKind::Encounter, Vec3::new(2.0, 2.0, 2.0), 0.0);
        let edits = move_edits_on(git(), &o, &e, Vec3::new(7.0, 2.0, 2.0), 0.0, Some(ground));
        assert_eq!(labels(&edits), ["1XPosition"]);
    }

    #[test]
    fn copies_stand_where_pasted() {
        let mut e = Struct::new(7);
        e.set("XPosition", Value::Float(1.0));
        let mut spawn = Struct::new(2);
        spawn.set("X", Value::Float(5.0));
        e.set("SpawnPointList", Value::List(vec![spawn]));
        let o = object(ObjectKind::Encounter, Vec3::new(1.0, 0.0, 0.0), 0.0);
        let copy = moved(&o, &e, Vec3::new(4.0, 2.0, 0.0), 0.0);
        assert_eq!((copy.float("XPosition"), copy.float("YPosition")), (Some(4.0), Some(2.0)));
        assert_eq!(copy.list("SpawnPointList").unwrap()[0].float("X"), Some(8.0));
        assert_eq!(e.float("XPosition"), Some(1.0), "the original is untouched");
    }

    #[test]
    fn deletes_go_from_the_end() {
        let edits = delete_edits(
            git(),
            &[(ObjectKind::Placeable, 1), (ObjectKind::Placeable, 4), (ObjectKind::Door, 0)],
        );
        let order: Vec<(String, usize)> = edits
            .iter()
            .map(|e| match e {
                Edit::RemoveItem { list, index, .. } => (list.clone(), *index),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(
            order,
            [("Door List".into(), 0), ("Placeable List".into(), 4), ("Placeable List".into(), 1)]
        );
    }
}
