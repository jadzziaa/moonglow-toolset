//! Establish line identity before merging by number. Bookmarks can
//! guess from positions. A merge cannot.

use std::collections::{HashMap, HashSet};

use mg_core::LocString;
use mg_gff::{Gff, Struct, Value};

use super::{Kind, as_aurora_writes, dialog};
use dialog::Parent;

const KINDS: [Kind; 2] = [Kind::Entry, Kind::Reply];

fn unique(s: &Struct, label: &str) -> bool {
    s.fields.iter().filter(|f| f.label.as_bytes() == label.as_bytes()).nth(1).is_none()
}

/// Check every edge, even links we won't use to match lines. Walking only
/// owning edges must reach each line exactly once, except repeated starts.
fn valid(g: &Gff) -> bool {
    if !unique(&g.root, "NumWords")
        || !super::LINES.iter().all(|l| unique(&g.root, l) && g.root.list(l).is_some())
    {
        return false;
    }
    let mut pending = vec![Parent::Root];
    let mut reached = HashSet::new();
    while let Some(p) = pending.pop() {
        if let Parent::Node(k, i) = p {
            let Some(n) = dialog::node(g, k, i) else { return false };
            if !unique(n, "Text")
                || n.locstring("Text").is_none()
                || !unique(n, "Speaker")
                || !matches!(n.get("Speaker"), None | Some(Value::String(_)))
                || !unique(n, k.links())
                || !matches!(n.get(k.links()), None | Some(Value::List(_)))
            {
                return false;
            }
        }
        for link in dialog::links(g, p) {
            let Some(i) = link.dword("Index") else { return false };
            let k = p.child_kind();
            if !unique(link, "Index") || !unique(link, "IsChild") || dialog::node(g, k, i).is_none()
            {
                return false;
            }
            match (p, link.get("IsChild")) {
                (Parent::Node(..), Some(Value::Byte(1))) => continue,
                (Parent::Root, None) | (_, Some(Value::Byte(0))) => {}
                _ => return false,
            }
            let child = Parent::Node(k, i);
            if reached.insert(child) {
                pending.push(child);
            } else if p != Parent::Root {
                return false;
            }
        }
    }
    reached.len() == KINDS.iter().map(|&k| dialog::nodes(g, k).len()).sum::<usize>()
}

// Kind is fixed by the parent. Compare the raw speaker and the whole
// localized string (including its StrRef), never the rendered text.
type Key<'a> = (&'a LocString, Option<&'a [u8]>);

fn key(n: &Struct) -> Option<Key<'_>> {
    Some((n.locstring("Text")?, n.string("Speaker")))
}

fn children(g: &Gff, p: Parent) -> Option<HashMap<Key<'_>, Option<u32>>> {
    let mut out = HashMap::new();
    for link in dialog::links(g, p).iter().filter(|l| !dialog::is_link(l)) {
        let i = link.dword("Index")?;
        let n = dialog::node(g, p.child_kind(), i)?;
        let key = key(n)?;
        // Repeated starts to one entry still name one line. Different
        // indices with this key can't be matched even by their order.
        let slot = out.entry(key).or_insert(Some(i));
        if *slot != Some(i) {
            *slot = None;
        }
    }
    Some(out)
}

/// A text conflict at an unchanged number is useful, but a replacement
/// and a rewrite can look identical. Allow positional text edits only if
/// neither side changed anything else in the graph, including every link.
fn only_text(base: &Gff, side: &Gff) -> bool {
    fn other_fields(n: &Struct) -> impl Iterator<Item = &mg_gff::Field> {
        n.fields.iter().filter(|f| f.label.as_bytes() != b"Text")
    }
    dialog::links(base, Parent::Root) == dialog::links(side, Parent::Root)
        && KINDS.into_iter().all(|k| {
            let [b, s] = [base, side].map(|g| dialog::nodes(g, k));
            b.len() == s.len()
                && b.iter().zip(s).all(|(x, y)| x.id == y.id && other_fields(x).eq(other_fields(y)))
        })
}

/// Deleting a reply, moving another under its parent and appending a
/// replacement can leave every link unchanged. Check both sides against
/// all original lines of the same kind, including other parents. Only a
/// changed slot is suspect: unrelated parents often both offer "Continue".
fn check_text_slots(base: &Gff, ours: &Gff, theirs: &Gff) -> Option<()> {
    for k in KINDS {
        let original = dialog::nodes(base, k);
        let keys = original.iter().map(key).collect::<Option<HashSet<_>>>()?;
        for side in [ours, theirs] {
            for (before, after) in original.iter().zip(dialog::nodes(side, k)) {
                let current = key(after)?;
                if current != key(before)? && keys.contains(&current) {
                    return None;
                }
            }
        }
    }
    Some(())
}

fn parents(g: &Gff) -> impl Iterator<Item = Parent> {
    std::iter::once(Parent::Root).chain(
        KINDS.into_iter().flat_map(move |k| {
            (0..dialog::nodes(g, k).len()).map(move |i| Parent::Node(k, i as u32))
        }),
    )
}

/// A leading run of identical additions can be a shared commit. Raw
/// equality alone isn't enough: identical indices can name different
/// new parents or children. Only share a closed set of new lines whose
/// owners agree and whose targets are common to both sides.
pub(super) fn shared_additions(base: &Gff, ours: &Gff, theirs: &Gff, end: [u32; 2]) -> bool {
    let start = KINDS.map(|k| dialog::nodes(base, k).len() as u32);
    if start == end {
        return true;
    }
    let owners = |g: &Gff| {
        let mut out = HashMap::new();
        for p in parents(g) {
            let k = p.child_kind() as usize;
            for l in dialog::links(g, p) {
                let i = dialog::link_index(l);
                if let Parent::Node(kind, j) = p {
                    let parent = kind as usize;
                    if (start[parent]..end[parent]).contains(&j) && i >= end[k] {
                        return None;
                    }
                    if j >= end[parent] && (start[k]..end[k]).contains(&i) && !dialog::is_link(l) {
                        return None;
                    }
                }
                if (start[k]..end[k]).contains(&i) && !dialog::is_link(l) {
                    out.insert((k, i), p);
                }
            }
        }
        Some(out)
    };
    owners(ours).is_some_and(|os| Some(os) == owners(theirs))
}

/// Visit every original owner at its original number. If a key is
/// missing or ambiguous, no other field or incoming link can safely be
/// applied by position. A changed ancestor invalidates its entire branch.
pub(super) fn in_place(base: &Gff, ours: &Gff, theirs: &Gff) -> Option<Gff> {
    let copies = [base, ours, theirs];
    if !copies.into_iter().all(valid) {
        return None;
    }
    let text_only = only_text(base, ours) && only_text(base, theirs);
    if text_only {
        check_text_slots(base, ours, theirs)?;
    }
    for p in parents(base) {
        let [b, o, t] = copies.map(|g| children(g, p));
        let (b, o, t) = (b?, o?, t?);
        if text_only {
            // Text may change at a slot, but a key must never identify
            // twins or change slots within this group of siblings.
            let mut slots = HashMap::new();
            for (key, i) in b.into_iter().chain(o).chain(t) {
                let i = i?;
                if slots.insert(key, i).is_some_and(|prev| prev != i) {
                    return None;
                }
            }
        } else {
            for (key, i) in b {
                let i = i?;
                if o.get(&key) != Some(&Some(i)) || t.get(&key) != Some(&Some(i)) {
                    return None;
                }
            }
        }
    }
    let mut numbered = theirs.clone();
    if !text_only {
        super::number_theirs_after_ours(base, ours, &mut numbered)?;
        if !safe_lists(base, ours, &numbered) {
            return None;
        }
    }
    Some(numbered)
}

type Numbers = [Vec<Option<u32>>; 2];

fn numbers(base: &Gff, ours: &Gff, theirs: &Gff) -> Option<(Numbers, Numbers)> {
    let slots = |g: &Gff| KINDS.map(|k| vec![None; dialog::nodes(g, k).len()]);
    let (mut b, mut t) = (slots(base), slots(theirs));
    let mut stack = vec![[Parent::Root; 3]];
    while let Some([bp, op, tp]) = stack.pop() {
        let k = bp.child_kind();
        let mut os = children(ours, op)?;
        let mut ts = children(theirs, tp)?;
        for (key, bi) in children(base, bp)? {
            let (bi, oi, ti) = (bi?, os.remove(&key)??, ts.remove(&key)??);
            b[k as usize][bi as usize] = Some(oi);
            t[k as usize][ti as usize] = Some(oi);
            stack.push([bi, oi, ti].map(|i| Parent::Node(k, i)));
        }
        // Neither coalesce a possible cherry-pick nor show it twice.
        if os.keys().any(|key| ts.contains_key(key)) {
            return None;
        }
    }
    for k in KINDS {
        let mut next = u32::try_from(dialog::nodes(ours, k).len()).ok()?;
        for slot in &mut t[k as usize] {
            if slot.is_none() {
                *slot = Some(next);
                next = next.checked_add(1)?;
            }
        }
    }
    Some((b, t))
}

/// Only positional ids are neutralized. Parameter and unknown structs
/// stay attached to their original line or link.
fn translate(g: &mut Gff, map: Option<&Numbers>) -> Option<()> {
    let links = |list: &mut [Struct], kind: Kind| -> Option<()> {
        for l in list {
            l.id = 0;
            if let Some(map) = map {
                let i = l.dword("Index")?;
                let to = map[kind as usize].get(i as usize).copied().flatten()?;
                l.set("Index", Value::Dword(to));
            }
        }
        Some(())
    };
    links(g.root.list_mut("StartingList")?, Kind::Entry)?;
    for k in KINDS {
        for n in g.root.list_mut(k.list())? {
            n.id = 0;
            if let Some(list) = n.list_mut(k.links()) {
                links(list, k.child())?;
            }
        }
    }
    Some(())
}

/// Fill gaps with our additions, identically in all three copies, so
/// the ordinary index merge sees only changes to real base lines.
fn reorder(g: &mut Gff, ours: &Gff, map: &Numbers) -> Option<()> {
    translate(g, Some(map))?;
    for k in KINDS {
        let nodes = g.root.list_mut(k.list())?;
        let original = std::mem::take(nodes);
        nodes.extend_from_slice(dialog::nodes(ours, k));
        let mut filled = vec![false; nodes.len()];
        for (n, slot) in original.into_iter().zip(&map[k as usize]) {
            let i = (*slot)? as usize;
            if i == nodes.len() {
                nodes.push(n);
            } else {
                // Matched lines occupy distinct slots of ours. Appended
                // lines are consecutive in their original storage order.
                if std::mem::replace(filled.get_mut(i)?, true) {
                    return None;
                }
                *nodes.get_mut(i)? = n;
            }
        }
    }
    Some(())
}

/// A list taken whole needs no key matching. If both sides changed it,
/// positional pairing of duplicate conditions could attach one to a
/// different link. Removing the list against an addition could orphan it.
fn safe_links([b, o, t]: [&Struct; 3], label: &str) -> bool {
    let [b, o, t] = [b, o, t].map(|s| s.list(label));
    if o == b || t == b {
        return true;
    }
    if o.is_none() || t.is_none() {
        return o == t;
    }
    let key = |l: &Struct| (dialog::link_index(l), dialog::is_link(l));
    let [base, ours, theirs] = [b, o, t].map(Option::unwrap_or_default);
    let [bi, oi, ti] = [base, ours, theirs]
        .map(|list| list.iter().enumerate().map(|(i, l)| (key(l), i)).collect::<HashMap<_, _>>());
    if bi.len() != base.len() || oi.len() != ours.len() || ti.len() != theirs.len() {
        return false;
    }
    // A remove-versus-edit choice changes which links participate in
    // order conflicts. If both sides reordered, that choice could change
    // the number of later conflicts in the edit file.
    let reordered = |list: &[Struct]| !list.iter().filter_map(|l| bi.get(&key(l))).is_sorted();
    !reordered(ours)
        || !reordered(theirs)
        || base.iter().all(|l| match (oi.get(&key(l)), ti.get(&key(l))) {
            (Some(&i), None) => ours[i] == *l,
            (None, Some(&i)) => theirs[i] == *l,
            _ => true,
        })
}

fn safe_lists(b: &Gff, o: &Gff, t: &Gff) -> bool {
    safe_links([&b.root, &o.root, &t.root], "StartingList")
        && KINDS.into_iter().all(|k| {
            let [bs, os, ts] = [b, o, t].map(|g| dialog::nodes(g, k));
            bs.iter().zip(os).zip(ts).all(|((bn, on), tn)| safe_links([bn, on, tn], k.links()))
        })
}

pub(super) fn aligned(base: &Gff, ours: &Gff, theirs: &Gff) -> Option<[Gff; 3]> {
    if ![base, ours, theirs].into_iter().all(|g| valid(g) && as_aurora_writes(g)) {
        return None;
    }
    let (bm, tm) = numbers(base, ours, theirs)?;
    let [mut b, mut o, mut t] = [base, ours, theirs].map(Clone::clone);
    translate(&mut o, None)?;
    reorder(&mut b, &o, &bm)?;
    reorder(&mut t, &o, &tm)?;
    for k in KINDS {
        let [bs, os, ts] = [&b, &o, &t].map(|g| dialog::nodes(g, k));
        let additions = dialog::nodes(theirs, k).len().checked_sub(dialog::nodes(base, k).len())?;
        if bs.len() != os.len() || ts.len() != os.len().checked_add(additions)? {
            return None;
        }
    }
    if !safe_lists(&b, &o, &t) {
        return None;
    }
    Some([b, o, t])
}

#[cfg(test)]
mod tests;
