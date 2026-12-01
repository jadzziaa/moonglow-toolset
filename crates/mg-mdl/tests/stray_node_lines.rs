//! A line inside a node that begins with `node` and whose second word is
//! not a letters-only word, as an exporter left in the game's `c_quiver`:
//! skipped by the reader, the linter and the outline. Every other `node`
//! line inside a node ends a block that lacks its `endnode`.

use mg_mdl::compile::{Sources, compile};
use mg_mdl::lint::{Severity, lint};
use mg_mdl::outline::outline;
use mg_mdl::{MeshExtra, Model, NodeKind, ascii};

/// Two danglymeshes with `c_quiver`'s lines, the second under the first.
const QUIVER: &str = "\
newmodel q
setsupermodel q NULL
classification Character
setanimationscale 1.0
beginmodelgeom q
node dummy q
  parent NULL
endnode
node danglymesh body
  parent q
node pos=[-0.5,-9.8,-0.01]
Ex3DOrientation::do body
Data before 'in coordsys parent block'
objPos=[-0.5,-9.8,-0.01]
  position 1 2 3
  orientation 1.0 0.0 0.0 0.0
Ex3DOrientation::End
  displacement 0.1
  bitmap wood
  verts 3
    0 0 0
    1 0 0
    0 1 0
  tverts 3
    0 0 0
    1 0 0
    0 1 0
  faces 1
    0 1 2 1 0 1 2 0
  constraints 3
    255
    0
    255
endnode
node danglymesh shaft
  parent body
node pos=[ 0.5,-9.8,-0.01 ]
Ex3DOrientation::do shaft
objPos=[0.5,-9.8,-0.01]
  position 4 5 6
  displacement 0.1
  bitmap wood
  verts 4
    0 0 0
    1 0 0
    1 1 0
    0 1 0
  tverts 4
    0 0 0
    1 0 0
    1 1 0
    0 1 0
  faces 2
    0 1 2 1 0 1 2 0
    0 2 3 1 0 2 3 0
  constraints 4
    255
    0
    255
    0
endnode
endmodelgeom q
donemodel q
";

/// A dummy with one line inside it, then a node whole.
fn with(line: &str) -> String {
    format!(
        "newmodel t\nbeginmodelgeom t\nnode dummy t\n  parent NULL\nendnode\n\
         node dummy a\n  parent t\n{line}\n  position 1 2 3\nendnode\n\
         node dummy z\n  parent t\nendnode\nendmodelgeom t\ndonemodel t\n"
    )
}

fn names(m: &Model) -> Vec<&str> {
    m.nodes.iter().map(|n| n.name.as_str()).collect()
}

/// The quiver's nodes, where they are, their faces and constraints.
fn holds(m: &Model) {
    assert_eq!(names(m), ["q", "body", "shaft"]);
    for (name, parent, at, faces, rows) in
        [("body", "q", [1.0, 2.0, 3.0], 1, 3), ("shaft", "body", [4.0, 5.0, 6.0], 2, 4)]
    {
        let n = &m.nodes[m.node(name).unwrap()];
        assert_eq!(m.nodes[n.parent.unwrap()].name, parent, "{name}");
        assert_eq!(n.position, at, "{name}");
        let NodeKind::Mesh(mesh) = &n.kind else { panic!("{name} is a mesh") };
        assert_eq!(mesh.triangles().count(), faces, "{name}");
        let MeshExtra::Dangly(d) = &mesh.extra else { panic!("{name} is a danglymesh") };
        assert_eq!(d.constraints.len(), rows, "{name}");
    }
}

#[test]
fn the_reader_skips_the_line_and_keeps_the_mesh() {
    let (m, map) = ascii::read_mapped(QUIVER.as_bytes()).unwrap();
    holds(&m);
    let notes: Vec<(usize, &str)> =
        map.notes.iter().map(|n| (n.line, n.message.as_str())).collect();
    assert_eq!(
        notes,
        [
            (11, "a node line inside node body: skipped, as the game does"),
            (37, "a node line inside node shaft: skipped, as the game does"),
        ]
    );
    let spans: Vec<(usize, usize)> = map.nodes.iter().map(|s| (s.start, s.end)).collect();
    assert_eq!(spans, [(6, 8), (9, 34), (35, 61)]);
}

#[test]
fn the_reader_skips_it_in_crlf_text_and_in_an_animation() {
    holds(&ascii::read(QUIVER.replace('\n', "\r\n").as_bytes()).unwrap());
    let text = "newmodel t\nbeginmodelgeom t\nnode dummy t\n  parent NULL\nendnode\n\
                endmodelgeom t\nnewanim go t\n  length 1\nnode dummy t\n  parent NULL\n\
                node pos=[0,0,0]\n  positionkey 2\n    0 0 0 0\n    1 0 0 1\nendnode\n\
                doneanim go t\ndonemodel t\n";
    let m = ascii::read(text.as_bytes()).unwrap();
    assert_eq!(m.animations[0].nodes.len(), 1);
    assert_eq!(m.animations[0].nodes[0].controllers[0].times, [0.0, 1.0]);
    assert!(lint(text).iter().all(|d| d.message != "node t has no endnode"), "{:?}", lint(text));
    assert_eq!(outline(text).nodes.len(), 2);
}

#[test]
fn the_compiled_model_has_the_meshes() {
    let compiled = compile(QUIVER.as_bytes(), &Sources::default()).unwrap();
    holds(&Model::read(&compiled.binary).unwrap());
    let said = compiled.notes.iter().filter(|(_, n)| n.contains("a node line inside node"));
    assert_eq!(said.count(), 2, "{:?}", compiled.notes);
}

#[test]
fn the_linter_has_a_warning_of_its_own_for_it() {
    let out = lint(QUIVER);
    let own: Vec<(usize, Severity, &str)> = out
        .iter()
        .filter(|d| !d.message.starts_with("unknown keyword"))
        .map(|d| (d.line + 1, d.severity, d.message.as_str()))
        .collect();
    assert_eq!(
        own,
        [
            (11, Severity::Warning, "a node line inside node body: the game skips it"),
            (37, Severity::Warning, "a node line inside node shaft: the game skips it"),
        ]
    );
}

/// What the line says is no node's name: a parent of that name is missing.
#[test]
fn the_linter_takes_no_name_from_the_line() {
    let text = with("node pos=[1, ghost")
        .replace("node dummy z\n  parent t", "node dummy z\n  parent ghost");
    let says = |t: &str| lint(t).iter().any(|d| d.message.contains("parent ghost is not a node"));
    assert!(says(&text), "{:?}", lint(&text));
    assert!(!says(&text.replace("pos=[1,", "dummy")), "a node's own name is still taken");
}

#[test]
fn the_outline_keeps_the_block_whole() {
    let o = outline(QUIVER);
    let found: Vec<(&str, &str, std::ops::Range<usize>)> =
        o.nodes.iter().map(|n| (n.ty.as_str(), n.name.as_str(), n.lines.clone())).collect();
    assert_eq!(
        found,
        [("dummy", "q", 5..8), ("danglymesh", "body", 8..34), ("danglymesh", "shaft", 34..61)]
    );
}

/// A node's type is a letters-only word: such a line (and one of `node`
/// alone) still ends a block that lacks its `endnode`.
#[test]
fn a_node_line_with_a_type_still_ends_the_block() {
    for line in ["node trimesh x", "NODE Trimesh x", "node", "node # pos=[0]", "node nosuch x"] {
        let text = with(line);
        let (m, map) = ascii::read_mapped(text.as_bytes()).unwrap();
        assert!(map.notes.iter().any(|n| n.message == "node a has no endnode"), "{line}");
        assert!(map.notes.iter().all(|n| !n.message.contains("skipped")), "{line}");
        assert_eq!(m.nodes[m.node("a").unwrap()].position, [0.0; 3], "{line}");
        assert!(lint(&text).iter().any(|d| d.message == "node a has no endnode"), "{line}");
        assert!(lint(&text).iter().all(|d| !d.message.contains("inside node")), "{line}");
        assert_eq!(outline(&text).nodes.len(), 4, "{line}");
    }
}

#[test]
fn a_second_word_with_anything_but_letters_is_skipped() {
    for line in ["node pos=[0,0,0]", "NODE pos=[0,0,0] x", "node 1 x", "node a1 x", "node é x"] {
        let text = with(line);
        let (m, map) = ascii::read_mapped(text.as_bytes()).unwrap();
        assert_eq!(names(&m), ["t", "a", "z"], "{line}");
        assert_eq!(map.notes.len(), 1, "{line}: {:?}", map.notes);
        assert_eq!(m.nodes[1].position, [1.0, 2.0, 3.0], "{line}");
        assert_eq!(lint(&text).len(), 1, "{line}: {:?}", lint(&text));
        assert_eq!(outline(&text).nodes.len(), 3, "{line}");
    }
}

/// Outside a node, such a line begins one as it did.
#[test]
fn outside_a_node_the_line_is_a_node_as_before() {
    let text = "newmodel t\nbeginmodelgeom t\nnode dummy t\n  parent NULL\nendnode\n\
                node pos=[0] x\n  parent t\nendnode\nendmodelgeom t\n";
    let m = ascii::read(text.as_bytes()).unwrap();
    assert_eq!(names(&m), ["t", "x"]);
    assert!(lint(text).iter().any(|d| d.message.starts_with("unknown node type pos=[0]")));
    assert_eq!(outline(text).nodes.len(), 2);
}

#[test]
fn text_cut_at_any_byte_does_not_panic() {
    for end in 0..QUIVER.len() {
        let text = &QUIVER[..end];
        let _ = ascii::read_mapped(text.as_bytes());
        let _ = compile(text.as_bytes(), &Sources::default());
        lint(text);
        outline(text);
    }
}
