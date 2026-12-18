//! Companion rows for placed objects. The GIC has the same list names,
//! struct IDs and indices as the GIT. A row can contain more than a
//! comment (notably a sound's PlayInToolset). Always move the whole row.

use crate::{Edit, EditError, GffPath, Step, Workspace};
use mg_core::{ResRef, ResType};
use mg_gff::{Gff, Struct, Value};
use mg_resman::ResKey;
use mg_rules::ObjectKind;
use std::collections::{BTreeMap, HashMap, HashSet};

fn key(area: ResRef) -> ResKey {
    ResKey::new(area, ResType::GIC)
}

fn invalid(area: ResRef, message: impl Into<String>) -> EditError {
    EditError::Invalid { key: key(area), message: message.into() }
}

fn unique<'a>(area: ResRef, root: &'a Struct, field: &str) -> Result<Option<&'a Value>, EditError> {
    let mut fields = root.fields.iter().filter(|f| f.label.as_bytes() == field.as_bytes());
    let first = fields.next();
    if fields.next().is_some() {
        return Err(invalid(area, format!("more than one {field} field")));
    }
    Ok(first.map(|f| &f.value))
}

fn rows(ws: &mut Workspace, area: ResRef, kind: ObjectKind) -> Result<&[Struct], EditError> {
    if !ws.module.contains(&key(area)) {
        return Ok(&[]);
    }
    let g = ws.doc(&key(area))?;
    if g.file_type != *b"GIC " {
        return Err(invalid(area, "expected an area comments file"));
    }
    match unique(area, &g.root, kind.list())? {
        None => Ok(&[]),
        Some(Value::List(items)) => Ok(items),
        _ => Err(invalid(area, format!("{} is not a list", kind.list()))),
    }
}

/// Read the live row (including unflushed plugin edits). Missing rows are
/// blank. Do not create a file or change a short list just by looking.
pub fn row(
    ws: &mut Workspace,
    area: ResRef,
    kind: ObjectKind,
    index: usize,
) -> Result<Option<&Struct>, EditError> {
    Ok(rows(ws, area, kind)?.get(index))
}

/// Only the first level of the GIT has a parallel GIC entry.
pub fn placed(path: &GffPath) -> Option<(ObjectKind, usize)> {
    let [Step::Item(list, index)] = path.0.as_slice() else { return None };
    Some((ObjectKind::from_list(list)?, *index))
}

/// A comment as stored, or blank for an object without one. A field
/// of another type must never be overwritten by the memo.
pub fn comment<'a>(
    ws: &'a mut Workspace,
    area: ResRef,
    path: &GffPath,
) -> Result<Option<&'a [u8]>, EditError> {
    let Some((kind, i)) = placed(path) else {
        return Err(invalid(area, "expected a placed object"));
    };
    let Some(item) = row(ws, area, kind, i)? else { return Ok(None) };
    match unique(area, item, "Comment")? {
        None => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        _ => Err(invalid(area, format!("{path} has a non-text Comment"))),
    }
}

fn blank(kind: ObjectKind) -> Struct {
    let mut s = Struct::new(kind.struct_id());
    // Aurora leaves only an encounter's new row without a Comment field.
    if kind != ObjectKind::Encounter {
        s.set("Comment", Value::String(Vec::new()));
    }
    if kind == ObjectKind::Sound {
        s.set("PlayInToolset", Value::Byte(0));
    }
    s
}

fn count(ws: &mut Workspace, area: ResRef, kind: ObjectKind) -> Result<usize, EditError> {
    let git = ws.doc(&ResKey::new(area, ResType::GIT))?;
    Ok(git.root.list(kind.list()).map_or(0, <[_]>::len))
}

fn set(area: ResRef, kind: ObjectKind, items: Vec<Struct>) -> Edit {
    Edit::SetField {
        key: key(area),
        path: GffPath::root(),
        label: kind.list().into(),
        value: Some(Value::List(items)),
    }
}

/// Prepare the whole file only when it did not exist. For an existing
/// GIC only the touched lists change, never the root or unrelated fields.
fn changes(
    ws: &mut Workspace,
    area: ResRef,
    mut lists: BTreeMap<ObjectKind, Vec<Struct>>,
) -> Result<Vec<Edit>, EditError> {
    if lists.is_empty() {
        return Ok(Vec::new());
    }
    if ws.module.contains(&key(area)) {
        return Ok(lists.into_iter().map(|(kind, items)| set(area, kind, items)).collect());
    }
    let mut g = Gff::new(*b"GIC ");
    for kind in ObjectKind::ALL {
        let items = match lists.remove(&kind) {
            Some(v) => v,
            None => vec![blank(kind); count(ws, area, kind)?],
        };
        g.root.set(kind.list(), Value::List(items));
    }
    let data = g.to_bytes().map_err(|e| invalid(area, e.to_string()))?;
    Ok(vec![Edit::SetResource { key: key(area), data: Some(data) }])
}

/// A paste appends a batch, possibly from another area or a prefab. The
/// clipboard carries a snapshot, since Cut has already deleted its source.
pub fn paste(
    ws: &mut Workspace,
    area: ResRef,
    copied: impl IntoIterator<Item = (ObjectKind, Option<Struct>)>,
) -> Result<Vec<Edit>, EditError> {
    let mut lists = BTreeMap::new();
    for (kind, item) in copied {
        lists.entry(kind).or_insert_with(Vec::new).push(item.unwrap_or_else(|| blank(kind)));
    }
    for (&kind, copies) in &mut lists {
        let n = count(ws, area, kind)?;
        let mut items = rows(ws, area, kind)?.to_vec();
        items.resize_with(n.max(items.len()), || blank(kind));
        // Surplus rows are opaque. Never give one to an incoming object.
        items.splice(n..n, std::mem::take(copies));
        *copies = items;
    }
    changes(ws, area, lists)
}

fn structural(edit: &Edit) -> Option<ObjectKind> {
    match edit {
        Edit::SetField { path, label, .. }
        | Edit::InsertItem { path, list: label, .. }
        | Edit::RemoveItem { path, list: label, .. }
            if path.0.is_empty() =>
        {
            ObjectKind::from_list(label)
        }
        _ => None,
    }
}

/// A whole list may be a permutation, a filtered list (retile), or
/// an in-place rewrite (rotation, Update Instances). Match occurrences,
/// never tags: tags need not be present or unique.
fn reordered(
    before: &[&Struct],
    after: &[Struct],
    old: &[Struct],
    kind: ObjectKind,
) -> Vec<Struct> {
    if before.len() == after.len() && before.iter().zip(after).all(|(a, b)| **a == *b) {
        return old.to_vec();
    }
    let mut used = vec![false; before.len()];
    let mut out = Vec::with_capacity(after.len());
    for item in after {
        match before.iter().enumerate().position(|(i, s)| !used[i] && **s == *item) {
            Some(i) => {
                used[i] = true;
                out.push(old[i].clone());
            }
            None if before.len() == after.len() => return old.to_vec(),
            None => out.push(blank(kind)),
        }
    }
    out
}

/// A diff can insert before removing, even into another area. First
/// follow the source indices through the command. Pair exact transfers
/// before considering an adjacent replacement at a fixed slot.
type Transfers = HashMap<(ResRef, ObjectKind, usize), Struct>;

fn transfers(
    ws: &mut Workspace,
    plans: &BTreeMap<(ResRef, ObjectKind), Vec<&Edit>>,
) -> Result<Transfers, EditError> {
    let mut moved = HashMap::new();
    if !plans.values().flatten().any(|op| matches!(op, Edit::InsertItem { .. }))
        || !plans.values().flatten().any(|op| matches!(op, Edit::RemoveItem { .. }))
    {
        return Ok(moved);
    }
    let mut sources = Vec::new();
    let mut destinations = Vec::new();
    for (&(area, kind), ops) in plans {
        if ops.is_empty() || ops.iter().any(|op| matches!(op, Edit::SetField { .. })) {
            continue;
        }
        let mut slots: Vec<_> = (0..count(ws, area, kind)?).map(Some).collect();
        let mut last = None;
        for (at, op) in ops.iter().enumerate() {
            match op {
                Edit::RemoveItem { index, .. } if *index < slots.len() => {
                    last = slots.remove(*index).map(|source| {
                        sources.push((area, kind, source));
                        (*index, sources.len() - 1)
                    });
                }
                Edit::InsertItem { index, item, .. } if *index <= slots.len() => {
                    slots.insert(*index, None);
                    let replace = last.take().filter(|(i, _)| i == index).map(|(_, n)| n);
                    destinations.push(((area, kind, at), item, replace));
                }
                _ => return Err(invalid(area, format!("invalid {} index", kind.list()))),
            }
        }
    }
    let mut available = Vec::new();
    for (area, kind, index) in sources {
        let metadata = row(ws, area, kind, index)?.cloned();
        let doc = ws.doc(&ResKey::new(area, ResType::GIT))?;
        let object = doc.root.list(kind.list()).and_then(|l| l.get(index)).cloned();
        available.push((kind, object, metadata));
    }
    let mut unmatched = Vec::new();
    for (dest, item, replace) in destinations {
        if let Some((_, obj, metadata)) =
            available.iter_mut().find(|(k, s, _)| *k == dest.1 && s.as_ref() == Some(item))
        {
            *obj = None;
            if let Some(v) = metadata.take() {
                moved.insert(dest, v);
            }
        } else if let Some(n) = replace {
            unmatched.push((dest, n));
        }
    }
    for (dest, n) in unmatched {
        if let Some(v) = available[n].2.take() {
            moved.insert(dest, v);
        }
    }
    Ok(moved)
}

fn aligned(
    ws: &mut Workspace,
    area: ResRef,
    kind: ObjectKind,
    ops: &[&Edit],
    moved: &mut Transfers,
) -> Result<Option<Vec<Struct>>, EditError> {
    let mut items = rows(ws, area, kind)?.to_vec();
    let git = ws.doc(&ResKey::new(area, ResType::GIT))?;
    let mut objects: Vec<_> = git.root.list(kind.list()).unwrap_or_default().iter().collect();
    let surplus = items.split_off(items.len().min(objects.len()));
    items.resize_with(objects.len(), || blank(kind));
    for (at, op) in ops.iter().enumerate() {
        match op {
            Edit::RemoveItem { index, .. } if *index < items.len() => {
                objects.remove(*index);
                items.remove(*index);
            }
            Edit::InsertItem { index, item, .. } if *index <= items.len() => {
                let entry = moved.remove(&(area, kind, at)).unwrap_or_else(|| blank(kind));
                items.insert(*index, entry);
                objects.insert(*index, item);
            }
            Edit::SetField { value: Some(Value::List(list)), .. } => {
                items = reordered(&objects, list, &items, kind);
                objects = list.iter().collect();
            }
            Edit::SetField { value: None, .. } => {
                items.clear();
                objects.clear();
            }
            _ => return Err(invalid(area, format!("cannot align {}", kind.list()))),
        }
    }
    items.extend(surplus);
    Ok((items != rows(ws, area, kind)?).then_some(items))
}

/// Expand only a forward command. Undo, redo and rollback already carry
/// both halves. A plugin or paste supplying its own parallel list owns it.
pub fn prepare(ws: &mut Workspace, edits: &mut Vec<Edit>) -> Result<(), EditError> {
    let mut plans = BTreeMap::new();
    let mut explicit = HashSet::new();
    let mut whole = HashSet::new();
    let mut addressed = HashSet::new();
    for e in edits.iter() {
        let k = *e.key();
        match k.restype {
            ResType::GIT => {
                if let Some(kind) = structural(e) {
                    plans.entry((k.resref, kind)).or_insert_with(Vec::new).push(e);
                }
            }
            ResType::GIC => {
                if matches!(e, Edit::SetResource { .. }) {
                    whole.insert(k.resref);
                } else if let Some(kind) = structural(e) {
                    explicit.insert((k.resref, kind));
                } else if let Edit::SetField { path, label, value, .. } = e
                    && let Some((kind, i)) = placed(path)
                {
                    addressed.insert((k.resref, kind));
                    if label == "Comment"
                        && matches!(value, Some(Value::String(_)))
                        && ws.module.contains(&ResKey::new(k.resref, ResType::GIT))
                        && !whole.contains(&k.resref)
                        && !explicit.contains(&(k.resref, kind))
                    {
                        // Validate every target at commit, even above the
                        // panel's limit for checking mixed values.
                        if rows(ws, k.resref, kind)?.len() <= i {
                            plans.entry((k.resref, kind)).or_default();
                        } else {
                            comment(ws, k.resref, path)?;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    plans.retain(|(area, kind), _| !whole.contains(area) && !explicit.contains(&(*area, *kind)));
    let mut moved = transfers(ws, &plans)?;
    let mut updates = BTreeMap::new();
    for ((area, kind), ops) in plans {
        if !ops.is_empty()
            && !ws.module.contains(&key(area))
            && !(0..ops.len()).any(|i| moved.contains_key(&(area, kind, i)))
        {
            continue;
        }
        if !ops.is_empty() && addressed.contains(&(area, kind)) {
            return Err(invalid(
                area,
                format!(
                    "{} changes while its comments are addressed by index. Supply the matching GIC list edits or use separate commands.",
                    kind.list()
                ),
            ));
        }
        let items = if ops.is_empty() {
            let n = count(ws, area, kind)?;
            let old = rows(ws, area, kind)?;
            if old.len() >= n {
                continue;
            }
            let mut v = old.to_vec();
            v.resize_with(n, || blank(kind));
            v
        } else {
            let Some(v) = aligned(ws, area, kind, &ops, &mut moved)? else { continue };
            v
        };
        updates.entry(area).or_insert_with(BTreeMap::new).insert(kind, items);
    }
    let mut before = Vec::new();
    for (area, lists) in updates {
        before.extend(changes(ws, area, lists)?);
    }
    if !before.is_empty() {
        before.append(edits);
        *edits = before;
    }
    Ok(())
}

/// Shape before a Properties window extended a list. Cancel may discard
/// padding only while no other edit has put anything of its own there.
#[derive(Clone, Debug, PartialEq)]
pub struct Padding {
    pub area: ResRef,
    kind: ObjectKind,
    file: bool,
    len: Option<usize>,
}

impl Padding {
    pub fn before(ws: &mut Workspace, area: ResRef, path: &GffPath) -> Option<Self> {
        let (kind, i) = placed(path)?;
        let file = ws.module.contains(&key(area));
        let len = ws.doc(&key(area)).ok().and_then(|g| g.root.list(kind.list())).map(<[_]>::len);
        (i >= len.unwrap_or_default()).then_some(Self { area, kind, file, len })
    }

    /// Look at the rows as they will be after the field reversals. Avoid
    /// taking back other windows' comments or foreign metadata with ours.
    pub fn restore(&self, ws: &mut Workspace, edits: &mut Vec<Edit>) {
        let k = key(self.area);
        let Ok(mut doc) = ws.doc(&k).cloned() else { return };
        for e in edits.iter() {
            if let Edit::SetField { key, path, label, value } = e
                && *key == k
                && label == "Comment"
                && let Some((kind, i)) = placed(path)
                && let Some(row) = doc.root.list_mut(kind.list()).and_then(|l| l.get_mut(i))
            {
                match value {
                    Some(v) => row.set(label, v.clone()),
                    None => {
                        row.remove(label);
                    }
                }
            }
        }
        if !self.file {
            let mut empty = Gff::new(*b"GIC ");
            for kind in ObjectKind::ALL {
                let Some(items) = doc.root.list(kind.list()) else { return };
                empty.root.set(kind.list(), Value::List(vec![blank(kind); items.len()]));
            }
            if doc == empty {
                edits.retain(|e| *e.key() != k);
                edits.push(Edit::SetResource { key: k, data: None });
            }
        } else {
            let list = self.kind.list();
            let Some(rows) = doc.root.list(list) else { return };
            let start = self.len.unwrap_or_default();
            let empty = blank(self.kind);
            if rows.len() > start && rows[start..].iter().all(|s| *s == empty) {
                edits.push(Edit::SetField {
                    key: k,
                    path: GffPath::root(),
                    label: list.into(),
                    value: self.len.map(|n| Value::List(rows[..n].to_vec())),
                });
            }
        }
    }

    pub fn initial_comment(&self) -> Option<Value> {
        blank(self.kind).get("Comment").cloned()
    }
}

/// Older plugins can pair a list operation with its counterpart in the
/// other file in a separate call. When the GIT went first its companion
/// already ran. A supplied insertion fills that slot. When the GIC went
/// first, explicitly keep its list as supplied.
pub fn plugin_call(
    ws: &mut Workspace,
    prior: &[Edit],
    edits: &mut Vec<Edit>,
) -> Result<(), EditError> {
    if let [op] = edits.as_slice()
        && let Some(kind) = structural(op)
        && matches!(op.key().restype, ResType::GIT | ResType::GIC)
    {
        let area = op.key().resref;
        let earlier = prior.iter().rev().find(|e| {
            e.key().resref == area
                && structural(e) == Some(kind)
                && matches!(e.key().restype, ResType::GIT | ResType::GIC)
        });
        if let Some(prev) = earlier
            && prev.key() != op.key()
        {
            let paired = match (prev, op) {
                (Edit::RemoveItem { index: i, .. }, Edit::RemoveItem { index: j, .. })
                | (Edit::InsertItem { index: i, .. }, Edit::InsertItem { index: j, .. }) => i == j,
                _ => false,
            };
            if paired && ws.module.contains(&key(area)) {
                let mut items = rows(ws, area, kind)?.to_vec();
                if op.key().restype == ResType::GIT {
                    edits.push(set(area, kind, items));
                } else {
                    if let Edit::InsertItem { index, item, .. } = op {
                        let slot = items
                            .get_mut(*index)
                            .ok_or_else(|| invalid(area, "no matching inserted object"))?;
                        *slot = item.clone();
                    }
                    edits.clear();
                    edits.push(set(area, kind, items));
                }
                return Ok(());
            }
        }
    }
    prepare(ws, edits)
}

#[cfg(test)]
mod tests;
