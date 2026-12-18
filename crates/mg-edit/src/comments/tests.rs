use super::*;
use crate::Command;
use ObjectKind::{Sound, Waypoint};
use mg_module::{Module, ModuleLocation};

fn git() -> ResKey {
    ResKey::parse("camp", ResType::GIT).unwrap()
}
fn gic() -> ResKey {
    key(git().resref)
}
fn item(kind: ObjectKind, i: u8) -> Struct {
    let mut s = Struct::new(kind.struct_id());
    s.set("Tag", Value::String(vec![i]));
    s.set("Comment", Value::String(b"legacy".to_vec()));
    s
}
fn module(notes: Option<usize>) -> Module {
    let mut m = Module::new();
    m.set_info(&Gff::new(*b"IFO ")).unwrap();
    let mut g = Gff::new(*b"GIT ");
    let mut c = Gff::new(*b"GIC ");
    c.root.set("Unknown", Value::Int(7));
    for k in ObjectKind::ALL {
        g.root.set(k.list(), Value::List(vec![item(k, 0), item(k, 1)]));
        c.root.set(
            k.list(),
            Value::List(
                (0..notes.unwrap_or(0))
                    .map(|i| {
                        let mut s = blank(k);
                        s.set("Plugin", Value::Int(i as i32));
                        s.set("Comment", Value::String(vec![b'A' + i as u8]));
                        if k == Sound {
                            s.set("PlayInToolset", Value::Byte(i as u8));
                        }
                        s
                    })
                    .collect(),
            ),
        );
    }
    m.set_gff(git(), &g).unwrap();
    if notes.is_some() {
        m.set_gff(gic(), &c).unwrap();
    }
    m
}
fn note(k: ObjectKind, i: usize) -> Edit {
    Edit::SetField {
        key: gic(),
        path: GffPath::root().item(k.list(), i),
        label: "Comment".into(),
        value: Some(Value::String(b"new".to_vec())),
    }
}
fn apply(ws: &mut Workspace, edits: Vec<Edit>) {
    ws.apply(Command::new("test", edits)).unwrap();
}
fn remove(k: ObjectKind, i: usize) -> Edit {
    Edit::remove_item(git(), GffPath::root(), k.list(), i)
}
fn list(ws: &mut Workspace, k: ObjectKind) -> Vec<Struct> {
    rows(ws, git().resref, k).unwrap().to_vec()
}

// Check the actual field types, including the difference between absent and empty.
fn assert_fresh(row: &Struct, kind: ObjectKind) {
    assert_eq!(row.id, kind.struct_id());
    let expected = match kind {
        ObjectKind::Encounter => None,
        _ => Some(Value::String(Vec::new())),
    };
    assert_eq!(row.get("Comment"), expected.as_ref(), "{kind:?}");
    assert_eq!(row.get("PlayInToolset"), (kind == Sound).then_some(Value::Byte(0)).as_ref());
}

#[test]
fn new_placements_pad_short_lists_without_filling_existing_sparse_rows() {
    let mut m = module(Some(1));
    let mut g = m.gff(&gic()).unwrap().unwrap();
    for k in ObjectKind::ALL {
        let first = &mut g.root.list_mut(k.list()).unwrap()[0];
        first.remove("Comment");
        if k == Sound {
            first.set("PlayInToolset", Value::Byte(7));
        }
    }
    m.set_gff(gic(), &g).unwrap();
    let mut ws = Workspace::new(m);
    let inserts =
        ObjectKind::ALL.map(|k| Edit::insert_item(git(), GffPath::root(), k.list(), 2, item(k, 2)));
    apply(&mut ws, inserts.into());
    for k in ObjectKind::ALL {
        let entries = list(&mut ws, k);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0], g.root.list(k.list()).unwrap()[0]);
        assert_fresh(&entries[1], k);
        assert_fresh(&entries[2], k);
    }
    ws.undo().unwrap();
    assert_eq!(ws.doc(&gic()).unwrap(), &g);
}

#[test]
fn all_kinds_from_missing_through_save_undo_and_reopen() {
    let original = module(None);
    let mut ws = Workspace::new(original.clone());
    assert!(placed(&GffPath::root().item("Creature List", 0).item("ItemList", 1)).is_none());
    for k in ObjectKind::ALL {
        assert_eq!(row(&mut ws, git().resref, k, 1).unwrap(), None);
    }
    assert!(!ws.module.contains(&gic()));
    apply(&mut ws, ObjectKind::ALL.map(|k| note(k, 1)).into());
    let path = mg_testkit::scratch_dir("comments-reopen").join("camp.mod");
    ws.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
    ws.undo().unwrap();
    assert!(!ws.module.contains(&gic()));
    ws.redo().unwrap();
    let mut opened = Workspace::new(Module::open(&path).unwrap());
    for w in [&mut ws, &mut opened] {
        for k in ObjectKind::ALL {
            let entries = list(w, k);
            assert_eq!(entries.len(), 2);
            assert_fresh(&entries[0], k);
            assert_eq!(entries[1].id, k.struct_id());
            assert_eq!(entries[1].string("Comment"), Some(&b"new"[..]));
        }
        assert_eq!(w.module.get(&git()), original.get(&git()));
    }
}

#[test]
fn an_explicit_pair_is_applied_once_and_ambiguous_indices_are_refused() {
    let mut ws = Workspace::new(module(Some(2)));
    let old = list(&mut ws, Waypoint);
    let delete = remove(Waypoint, 0);
    let mut edits = vec![note(Waypoint, 0), delete];
    assert!(ws.apply(Command::new("unsafe", edits.clone())).is_err());
    assert_eq!(list(&mut ws, Waypoint), old);
    edits.push(Edit::remove_item(gic(), GffPath::root(), Waypoint.list(), 0));
    apply(&mut ws, edits);
    assert_eq!(list(&mut ws, Waypoint), old[1..]);
    ws.undo().unwrap();
    assert_eq!(list(&mut ws, Waypoint), old);
    ws.redo().unwrap();
    assert_eq!(list(&mut ws, Waypoint), old[1..]);
}

#[test]
fn short_surplus_and_malformed_files_keep_unrelated_fields() {
    let mut ws = Workspace::new(module(Some(1)));
    let first = list(&mut ws, Sound);
    apply(&mut ws, vec![note(Sound, 1)]);
    assert_eq!(list(&mut ws, Sound)[0], first[0]);
    assert_eq!(ws.doc(&gic()).unwrap().root.integer("Unknown"), Some(7));
    ws.undo().unwrap();
    assert_eq!(list(&mut ws, Sound), first);
    let mut ws = Workspace::new(module(Some(3)));
    let mut old = list(&mut ws, Sound);
    apply(
        &mut ws,
        vec![Edit::insert_item(git(), GffPath::root(), Sound.list(), 2, item(Sound, 2))],
    );
    old.insert(2, blank(Sound));
    assert_eq!(list(&mut ws, Sound), old);
    let mut invalid = Gff::new(*b"GIC ");
    invalid.root.set(Sound.list(), Value::Byte(9));
    for data in [invalid.to_bytes().unwrap(), vec![8, 9]] {
        let mut m = module(None);
        m.set(gic(), data.clone());
        let mut ws = Workspace::new(m);
        assert!(row(&mut ws, git().resref, Sound, 0).is_err());
        assert!(ws.apply(Command::new("remove", vec![remove(Sound, 0)])).is_err());
        assert_eq!(ws.doc(&git()).unwrap().root.list(Sound.list()).unwrap().len(), 2);
        assert_eq!(ws.module.get(&gic()), Some(data.as_slice()));
    }
}

#[test]
fn ordering_replace_copy_and_external_replacement() {
    let mut ws = Workspace::new(module(Some(2)));
    let old = list(&mut ws, Sound);
    apply(
        &mut ws,
        vec![Edit::SetField {
            key: git(),
            path: GffPath::root(),
            label: Sound.list().into(),
            value: Some(Value::List(vec![item(Sound, 1), item(Sound, 0)])),
        }],
    );
    assert_eq!(list(&mut ws, Sound), [old[1].clone(), old[0].clone()]);
    ws.undo().unwrap();
    apply(
        &mut ws,
        vec![
            remove(Sound, 0),
            Edit::insert_item(git(), GffPath::root(), Sound.list(), 0, item(Sound, 4)),
        ],
    );
    assert_eq!(list(&mut ws, Sound), old);
    let mut destination = Workspace::new(module(None));
    let mut batch = paste(&mut destination, git().resref, [(Sound, Some(old[1].clone()))]).unwrap();
    batch.push(Edit::insert_item(git(), GffPath::root(), Sound.list(), 2, item(Sound, 1)));
    apply(&mut destination, batch);
    assert_eq!(list(&mut destination, Sound)[2], old[1]);
    destination.undo().unwrap();
    assert!(!destination.module.contains(&gic()));
    apply(&mut ws, vec![note(Sound, 1)]);
    assert!(ws.adopt(&[(git(), module(None).shared(&git()).cloned())]).unwrap());
    assert_eq!(ws.undo().unwrap(), None);
    let mut ws = Workspace::new(module(None));
    apply(&mut ws, vec![remove(Sound, 0)]);
    ws.undo().unwrap();
    assert!(ws.adopt(&[(gic(), module(Some(2)).shared(&gic()).cloned())]).unwrap());
    assert_eq!(ws.redo().unwrap(), None);
}

#[test]
fn insertion_before_removal_keeps_the_source_row_even_across_areas() {
    let mut m = module(Some(2));
    let other = ResKey::parse("town", ResType::GIT).unwrap();
    m.set_gff(other, &Gff::new(*b"GIT ")).unwrap();
    let mut ws = Workspace::new(m);
    let before = list(&mut ws, Sound);
    let transferred = |to| Edit::insert_item(to, GffPath::root(), Sound.list(), 0, item(Sound, 1));
    apply(&mut ws, vec![transferred(git()), remove(Sound, 2)]);
    assert_eq!(list(&mut ws, Sound), [before[1].clone(), before[0].clone()]);
    ws.undo().unwrap();
    apply(&mut ws, vec![transferred(other), remove(Sound, 1)]);
    assert_eq!(list(&mut ws, Sound), before[..1]);
    assert_eq!(row(&mut ws, other.resref, Sound, 0).unwrap(), Some(&before[1]));
    ws.undo().unwrap();
    assert_eq!(list(&mut ws, Sound), before);
    assert!(!ws.module.contains(&key(other.resref)));
}
