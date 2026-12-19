use super::super::{LINES_CONFLICT, Prefer, lines, merge, merge_choosing};
use super::*;
use dialog::{
    Kind::{Entry, Reply},
    Parent::{Node, Root},
    add_link, add_node, links_mut, new_dialog, node_mut, renumber,
};

fn choices(names: &[&str]) -> Gff {
    let mut g = new_dialog();
    add_node(&mut g, Root, "Hello");
    for name in names {
        add_node(&mut g, Node(Entry, 0), name);
    }
    g
}

fn trial() -> [Gff; 3] {
    [
        choices(&["Original", "B1"]),
        choices(&["Original", "A1", "B1", "A2"]),
        choices(&["Original", "B1", "B2"]),
    ]
}

fn refused([b, o, t]: [Gff; 3]) {
    assert!(aligned(&b, &o, &t).is_none());
    for (side, want) in [(Prefer::Ours, &o), (Prefer::Theirs, &t)] {
        let m = merge(&b, &o, &t, side);
        assert_eq!(m.conflicts.len(), 1, "{:?}", m.conflicts);
        assert_eq!(m.conflicts[0].path, LINES_CONFLICT);
        assert_eq!(lines(&m.gff), lines(want));
    }
}

#[test]
fn storage_order_is_independent_of_the_order_of_choices() {
    let [b, o, t] = trial();
    let mut expected = o.clone();
    add_node(&mut expected, Node(Entry, 0), "B2");
    assert_eq!(expected.root.dword("NumWords"), Some(6));
    for side in [Prefer::Ours, Prefer::Theirs] {
        let m = merge(&b, &o, &t, side);
        assert!(m.conflicts.is_empty());
        assert_eq!(m.gff, expected);
        let m = merge(&b, &t, &o, side);
        assert!(m.conflicts.is_empty());
        let mut swapped = choices(&["Original", "B1", "B2", "A1", "A2"]);
        links_mut(&mut swapped, Node(Entry, 0)).unwrap()[1..4].rotate_right(1);
        renumber(&mut swapped);
        assert_eq!(m.gff, swapped);
    }
}

#[test]
fn identity_uses_every_language_the_strref_and_the_speaker() {
    for field in ["language", "strref", "speaker", "missing", "type", "duplicate"] {
        let [b, o, mut t] = trial();
        let n = node_mut(&mut t, Entry, 0).unwrap();
        match field {
            "speaker" => n.set("Speaker", Value::String(b"guide".to_vec())),
            "missing" => {
                n.remove("Speaker");
            }
            "type" => n.set("Speaker", Value::Int(0)),
            "duplicate" => n.fields.push(n.field("Text").unwrap().clone()),
            _ => {
                let Some(Value::LocString(text)) = n.get_mut("Text") else { unreachable!() };
                if field == "language" {
                    text.strings.push((mg_core::LocStringKey(2), b"salut".to_vec()));
                } else {
                    text.strref = mg_core::StrRef(42);
                }
            }
        }
        refused([b, o, t]);
    }
    for name in ["A1", "Original"] {
        let [b, o, mut t] = trial();
        add_node(&mut t, Node(Entry, 0), name);
        refused([b, o, t]);
    }
    let mut copies = trial();
    for g in &mut copies {
        let i = add_node(g, Node(Entry, 0), "Original");
        node_mut(g, Reply, i).unwrap().set("Script", Value::ResRef(b"different".to_vec()));
    }
    refused(copies);
}

#[test]
fn invalid_links_ids_and_word_counts_stay_conflicts() {
    for bad in [
        "absent",
        "type",
        "range",
        "flag",
        "no flag",
        "duplicate",
        "owner",
        "orphan",
        "cycle",
        "id",
        "words",
        "start",
        "list",
    ] {
        let [b, o, mut t] = trial();
        let links = links_mut(&mut t, Node(Entry, 0)).unwrap();
        match bad {
            "absent" => {
                links[0].remove("Index");
            }
            "type" => links[0].set("Index", Value::Byte(0)),
            "range" => links[0].set("Index", Value::Dword(u32::MAX)),
            "flag" => links[0].set("IsChild", Value::Byte(2)),
            "no flag" => {
                links[0].remove("IsChild");
            }
            "duplicate" => {
                let f = links[0].field("Index").unwrap().clone();
                links[0].fields.push(f);
            }
            "owner" => {
                links.push(links[0].clone());
                renumber(&mut t);
            }
            "orphan" => {
                links.pop();
            }
            "cycle" => {
                links.pop();
                let e = add_node(&mut t, Node(Reply, 2), "Cycle");
                links_mut(&mut t, Node(Entry, e)).unwrap().push(dialog::new_link(
                    2,
                    Node(Entry, e),
                    false,
                ));
            }
            "id" => links[0].id = 7,
            "words" => t.root.set("NumWords", Value::Dword(12345)),
            "start" => links_mut(&mut t, Root).unwrap()[0].set("IsChild", Value::Byte(1)),
            "list" => node_mut(&mut t, Reply, 0).unwrap().set("EntriesList", Value::Int(1)),
            _ => unreachable!(),
        }
        refused([b, o, t]);
    }
}

#[test]
fn repeated_starts_can_only_be_taken_whole() {
    let [b, mut o, mut t] = trial();
    dialog::add_start(&mut o, 0);
    dialog::set_condition(&mut o, Root, 1, "later");
    let m = merge(&b, &o, &t, Prefer::Ours);
    assert!(m.conflicts.is_empty());
    assert_eq!(dialog::links(&m.gff, Root), dialog::links(&o, Root));
    dialog::set_condition(&mut t, Root, 0, "other");
    refused([b, o, t]);
}

#[test]
fn removing_a_list_cannot_orphan_an_addition() {
    let [b, mut o, mut t] = trial();
    node_mut(&mut o, Reply, 0).unwrap().remove("EntriesList");
    add_node(&mut t, Node(Reply, 0), "Child");
    refused([b, o, t]);
}

// Permute storage independently of playback order. Use the inverse
// permutation to retarget links, separately from the planner under test.
fn shuffle(g: &mut Gff, rng: &mut fastrand::Rng) {
    for k in KINDS {
        let nodes = g.root.list_mut(k.list()).unwrap();
        rng.shuffle(nodes);
        let mut to = vec![0; nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            to[n.id as usize] = i as u32;
        }
        let set = |l: &mut Struct| l.set("Index", Value::Dword(to[dialog::link_index(l) as usize]));
        if k == Entry {
            links_mut(g, Root).unwrap().iter_mut().for_each(set);
        }
        for n in g.root.list_mut(k.child().list()).unwrap() {
            n.list_mut(k.child().links()).unwrap().iter_mut().for_each(set);
        }
    }
    renumber(g);
}

#[test]
fn shuffled_conversations_keep_the_whole_graph_and_fields() {
    let mut rng = fastrand::Rng::with_seed(919);
    for count in 2..24 {
        let mut b = new_dialog();
        for i in 0..count {
            let e = add_node(&mut b, Root, &format!("Greeting {i}"));
            let r = add_node(&mut b, Node(Entry, e), "Yes");
            add_link(&mut b, Node(Reply, r), e);
        }
        {
            let s = node_mut(&mut b, Entry, 0).unwrap();
            s.set("Extra", Value::Struct(Struct::new(99)));
            s.fields.push(s.field("Extra").unwrap().clone());
        }
        let l = &mut links_mut(&mut b, Node(Entry, 0)).unwrap()[0];
        l.set("Extra", Value::Int(4));
        l.fields.push(l.field("Extra").unwrap().clone());
        let mut o = b.clone();
        let mut t = b.clone();
        node_mut(&mut o, Entry, 0).unwrap().set("Comment", Value::String(b"note".to_vec()));
        add_node(&mut o, Node(Entry, 0), "Our choice");
        let their_changes = |g: &mut Gff, e: u32| {
            node_mut(g, Entry, e).unwrap().set("Script", Value::ResRef(b"action".to_vec()));
            dialog::set_condition(g, Node(Entry, e), 0, "visible");
            let r = add_node(g, Node(Entry, e), "Their choice");
            let child = add_node(g, Node(Reply, r), "Next");
            add_link(g, Node(Entry, child), r);
        };
        their_changes(&mut t, 0);
        let plain = merge(&b, &o, &t, Prefer::Ours);
        let [ab, ao, at] = aligned(&b, &o, &t).unwrap();
        let mut direct = mg_schema::merge::merge(&ab, &ao, &at, Prefer::Ours);
        renumber(&mut direct.gff);
        assert_eq!(direct.gff, plain.gff);
        shuffle(&mut o, &mut rng);
        shuffle(&mut t, &mut rng);
        let mut want = o.clone();
        let greeting = dialog::link_index(&dialog::links(&want, Root)[0]);
        their_changes(&mut want, greeting);
        let m = merge(&b, &o, &t, Prefer::Ours);
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert_eq!(dialog::outline(&m.gff), dialog::outline(&plain.gff));
        assert_eq!(m.gff, want);
        assert!(valid(&m.gff));
        assert_eq!(merge(&b, &o, &b, Prefer::Theirs).gff, o);
        assert_eq!(merge(&b, &b, &t, Prefer::Ours).gff, t);
    }
}

#[test]
fn field_conflicts_keep_our_numbers_and_do_not_consume_a_lines_choice() {
    let [b, mut o, mut t] = trial();
    for (g, i, side) in [(&mut o, 2, "ours"), (&mut t, 1, "theirs")] {
        node_mut(g, Reply, i).unwrap().set("Script", Value::ResRef(side.as_bytes().to_vec()));
        dialog::set_condition(g, Node(Entry, 0), i as usize, side);
    }
    for mask in 0..4 {
        let m = merge_choosing(&b, &o, &t, &|i| {
            if mask & (1 << i) == 0 { Prefer::Ours } else { Prefer::Theirs }
        });
        assert_eq!(m.conflicts.len(), 2);
        assert!(m.conflicts[0].path.ends_with("/Active"));
        assert_eq!(m.conflicts[1].path, "/ReplyList[2]/Script");
        let which = |bit| if mask & bit == 0 { "ours" } else { "theirs" };
        assert_eq!(
            dialog::links(&m.gff, Node(Entry, 0))[2].resref("Active").unwrap().to_string(),
            which(1)
        );
        assert_eq!(dialog::nodes(&m.gff, Reply)[2].resref("Script").unwrap().to_string(), which(2));
    }
}

#[test]
fn deep_and_wide_ownership_needs_no_recursive_walk() {
    for deep in [true, false] {
        let mut b = new_dialog();
        let mut p = Root;
        for i in 0..2048 {
            let n = dialog::add_node_raw(&mut b, p, &i.to_string());
            if deep {
                p = Node(p.child_kind(), n);
            }
        }
        renumber(&mut b);
        let mut o = b.clone();
        let mut t = b.clone();
        add_node(&mut o, p, "ours");
        add_node(&mut t, p, "theirs");
        assert!(aligned(&b, &o, &t).is_some());
    }
}

#[test]
fn moving_a_line_to_another_parent_is_not_renumbering() {
    let mut copies = trial();
    for g in &mut copies {
        add_node(g, Root, "Other");
    }
    assert!(dialog::move_link(&mut copies[2], Node(Entry, 0), 1, Node(Entry, 1)));
    refused(copies);
}

#[test]
fn non_owning_links_merge_by_target_and_conflicts_keep_their_numbers() {
    let mut copies = trial();
    let p = Node(Reply, 0);
    for g in &mut copies {
        for name in ["One", "Two", "Three"] {
            let i = add_node(g, Root, name);
            assert!(add_link(g, p, i));
        }
    }
    let [b, mut o, mut t] = copies;
    links_mut(&mut o, p).unwrap().pop();
    let m = merge(&b, &o, &t, Prefer::Theirs);
    assert!(m.conflicts.is_empty());
    assert_eq!(dialog::links(&m.gff, p), dialog::links(&o, p));
    dialog::set_condition(&mut t, p, 2, "keep");
    for (side, want) in [(Prefer::Ours, &o), (Prefer::Theirs, &t)] {
        let m = merge(&b, &o, &t, side);
        assert_eq!(m.conflicts.len(), 1);
        assert!(m.conflicts[0].path.starts_with("/ReplyList[0]/EntriesList["));
        assert_eq!(dialog::links(&m.gff, p), dialog::links(want, p));
    }
    links_mut(&mut o, p).unwrap().swap(0, 1);
    links_mut(&mut t, p).unwrap().swap(0, 2);
    renumber(&mut o);
    renumber(&mut t);
    refused([b, o, t]);
}

#[test]
fn incompatible_choice_orders_keep_their_own_conflict() {
    let [mut b, mut o, mut t] = trial();
    let p = Node(Entry, 0);
    for g in [&mut b, &mut o, &mut t] {
        add_node(g, p, "Third");
    }
    links_mut(&mut o, p).unwrap().swap(0, 2);
    links_mut(&mut t, p).unwrap().swap(0, 3);
    renumber(&mut o);
    renumber(&mut t);
    for side in [Prefer::Ours, Prefer::Theirs] {
        let m = merge(&b, &o, &t, side);
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!(m.conflicts[0].path, "/EntryList[0]/RepliesList/(order)");
        assert!(valid(&m.gff));
    }
}

#[test]
fn ambiguous_numbering_never_attaches_edits_to_a_replacement_or_twin() {
    let mut failures = vec![];
    for case in ["ancestor", "edited", "twin", "equal twins", "last replacement"] {
        let [mut b, mut o, mut t] = trial();
        let set_text = |g: &mut Gff, k, i, text: &str| {
            node_mut(g, k, i)
                .unwrap()
                .set("Text", dialog::new_node(k, text).get("Text").unwrap().clone());
            dialog::recount(g);
        };
        match case {
            "ancestor" => set_text(&mut o, Entry, 0, "Hi"),
            "edited" => set_text(&mut o, Reply, 2, "Edited B1"),
            "twin" => {
                b = choices(&["Original", "Continue"]);
                o = choices(&["Original", "Continue", "Continue"]);
                t = b.clone();
            }
            "equal twins" => {
                b = choices(&["Original", "Continue", "Continue"]);
                for (i, s) in [(1, "a"), (2, "b")] {
                    node_mut(&mut b, Reply, i)
                        .unwrap()
                        .set("Script", Value::ResRef(s.as_bytes().to_vec()));
                }
                o = b.clone();
                o.root.list_mut("ReplyList").unwrap().swap(1, 2);
                renumber(&mut o);
                t = b.clone();
            }
            "last replacement" => {
                o = choices(&["Original", "New"]);
                t = b.clone();
            }
            _ => unreachable!(),
        }
        for edit in ["script", "comment", "condition", "child", "link", "incoming"] {
            let mut edited = t.clone();
            let n = node_mut(&mut edited, Reply, 1).unwrap();
            match edit {
                "script" => n.set("Script", Value::ResRef(b"x".to_vec())),
                "comment" => n.set("Comment", Value::String(b"note".to_vec())),
                "condition" => {
                    assert!(dialog::set_condition(&mut edited, Node(Entry, 0), 1, "active"))
                }
                "child" => {
                    add_node(&mut edited, Node(Reply, 1), "Child");
                }
                "link" => assert!(add_link(&mut edited, Node(Reply, 1), 0)),
                "incoming" => {
                    let i = add_node(&mut edited, Root, "Elsewhere");
                    assert!(add_link(&mut edited, Node(Entry, i), 1));
                }
                _ => unreachable!(),
            }
            for (left, right, reverse) in [(&o, &edited, false), (&edited, &o, true)] {
                for (side, want) in [(Prefer::Ours, left), (Prefer::Theirs, right)] {
                    let m = merge(&b, left, right, side);
                    if m.conflicts.len() != 1
                        || m.conflicts[0].path != LINES_CONFLICT
                        || lines(&m.gff) != lines(want)
                    {
                        let r = dialog::node(&m.gff, Reply, 1).unwrap();
                        failures.push(format!("{case} {edit} reversed={reverse} {side:?}: reply 1 {:?} script {:?}, {} conflicts",dialog::text(r),r.get("Script"),m.conflicts.len()));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn identical_appends_to_different_owners_are_two_lines() {
    let mut b = new_dialog();
    add_node(&mut b, Root, "First");
    add_node(&mut b, Root, "Second");
    let mut o = b.clone();
    let mut t = b.clone();
    add_node(&mut o, Node(Entry, 0), "Continue");
    add_node(&mut t, Node(Entry, 1), "Continue");
    for (left, right, other) in [(&o, &t, 1), (&t, &o, 0)] {
        let mut want = left.clone();
        add_node(&mut want, Node(Entry, other), "Continue");
        for side in [Prefer::Ours, Prefer::Theirs] {
            let m = merge(&b, left, right, side);
            assert!(m.conflicts.is_empty());
            assert!(valid(&m.gff));
            assert_eq!(m.gff, want);
        }
    }
}

#[test]
fn a_shared_prefix_cannot_collapse_different_children() {
    let b = choices(&["Original"]);
    let mut o = b.clone();
    let mut t = b.clone();
    for (side, reply) in [(&mut o, "Yes"), (&mut t, "No")] {
        let e = add_node(side, Root, "Another");
        add_node(side, Node(Entry, e), reply);
    }
    refused([b, o, t]);
}

fn separate_replies(a: &str, b: &str) -> Gff {
    let mut g = new_dialog();
    for (parent, reply) in [("Shop", a), ("Door", b)] {
        let e = add_node(&mut g, Root, parent);
        add_node(&mut g, Node(Entry, e), reply);
    }
    g
}

fn french(g: &mut Gff, i: u32, words: &str) {
    let Some(Value::LocString(text)) = node_mut(g, Reply, i).unwrap().get_mut("Text") else {
        unreachable!()
    };
    text.strings.push((mg_core::LocStringKey(2), words.as_bytes().to_vec()));
    dialog::recount(g);
}

#[test]
fn cross_parent_text_moves_never_take_the_old_slots_translation() {
    let b = separate_replies("Buy", "Leave");
    let mut swap = b.clone();
    dialog::remove(&mut swap, Node(Entry, 0), 0);
    assert!(dialog::move_link(&mut swap, Node(Entry, 1), 0, Node(Entry, 0)));
    add_node(&mut swap, Node(Entry, 1), "Buy");
    assert_eq!(swap, separate_replies("Leave", "Buy"));
    let mut failures = vec![];
    for (case, o) in [("swap", swap), ("one way", separate_replies("Sell", "Buy"))] {
        for language in ["French", "English"] {
            let mut t = b.clone();
            if language == "French" {
                french(&mut t, 0, "Acheter");
            } else {
                t = separate_replies("Purchase", "Leave");
            }
            for (left, right, reverse) in [(&o, &t, false), (&t, &o, true)] {
                for (side, want) in [(Prefer::Ours, left), (Prefer::Theirs, right)] {
                    let m = merge(&b, left, right, side);
                    if m.conflicts.len() != 1
                        || m.conflicts[0].path != LINES_CONFLICT
                        || lines(&m.gff) != lines(want)
                    {
                        let first =
                            dialog::node(&m.gff, Reply, 0).unwrap().locstring("Text").unwrap();
                        let words: Vec<_> =
                            first.strings.iter().map(|(_, s)| String::from_utf8_lossy(s)).collect();
                        failures.push(format!(
                            "{case} {language} reverse={reverse} {side:?}: {words:?} {:?}",
                            m.conflicts.iter().map(|c| &c.path).collect::<Vec<_>>()
                        ));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn repeated_text_under_different_owners_can_still_be_translated() {
    let b = separate_replies("Continue", "Continue");
    let mut o = b.clone();
    let mut t = b.clone();
    french(&mut o, 0, "Suite");
    french(&mut t, 1, "Suivant");
    let mut want = o.clone();
    french(&mut want, 1, "Suivant");
    for (left, right) in [(&o, &t), (&t, &o)] {
        for side in [Prefer::Ours, Prefer::Theirs] {
            let m = merge(&b, left, right, side);
            assert!(m.conflicts.is_empty());
            assert_eq!(m.gff, want);
        }
    }
}

#[test]
fn an_entry_reuses_a_key_only_with_the_same_speaker() {
    for different in [false, true] {
        let mut b = separate_replies("Buy", "Leave");
        let a = add_node(&mut b, Node(Reply, 0), "Gladly");
        let z = add_node(&mut b, Node(Reply, 1), "Goodbye");
        if different {
            node_mut(&mut b, Entry, z).unwrap().set("Speaker", Value::String(b"vendor".to_vec()));
        }
        let mut o = b.clone();
        let mut t = b.clone();
        let set = |g: &mut Gff, i, text: &str| {
            node_mut(g, Entry, i)
                .unwrap()
                .set("Text", dialog::new_node(Entry, text).get("Text").unwrap().clone());
        };
        set(&mut o, a, "Goodbye");
        set(&mut o, z, "Welcome");
        set(&mut t, a, "Certainly");
        if different {
            let m = merge(&b, &o, &t, Prefer::Theirs);
            assert_eq!(m.conflicts.len(), 1);
            assert_eq!(m.conflicts[0].path, format!("/EntryList[{a}]/Text/[0]"));
            set(&mut o, a, "Certainly");
            assert_eq!(m.gff, o);
        } else {
            refused([b, o, t]);
        }
    }
}
