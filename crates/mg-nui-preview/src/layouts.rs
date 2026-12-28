//! Composing a variant with the groups that display it.
use super::*;
pub fn target_for(s: &Settings, view: &str) -> Option<String> {
    let targets: std::collections::BTreeSet<_> = s
        .handlers
        .iter()
        .filter_map(|r| {
            if let mg_nui::Action::Variant { group, variant: name } = &r.action
                && name == view
            {
                Some(group.clone())
            } else {
                None
            }
        })
        .collect();
    if targets.len() == 1 {
        return targets.into_iter().next();
    }
    s.variant_targets.get(view).cloned()
}

fn group_mut<'a>(v: &'a mut Value, id: &str) -> Option<&'a mut Value> {
    if v["type"] == "group" && v["id"] == id {
        return Some(v);
    }
    match v {
        Value::Object(o) => o.values_mut().find_map(|v| group_mut(v, id)),
        Value::Array(a) => a.iter_mut().find_map(|v| group_mut(v, id)),
        _ => None,
    }
}

pub fn context_document(doc: &Value, s: &Settings, view: &str, target: &str) -> Option<Value> {
    context_document_inner(doc, s, None, view, target, &mut std::collections::BTreeSet::new())
}

/// The canvas is a projection only: variant edits still address /root in the
/// separate authoring document. Surrounding controls are never written back.
pub fn canvas_context(doc: &Value, s: &Settings, state: &Canvas) -> Option<(Value, String)> {
    let view = state.edit_view.as_deref()?;
    let main = state.main_doc.as_ref()?;
    let target = target_for(s, view)?;
    // (The variant as it is edited, in place of the settings' own: given
    // beside them, where the settings were copied whole each frame to
    // hold it.)
    let edited = Some((view, &doc["root"]));
    let mut visited = std::collections::BTreeSet::new();
    let shown = context_document_inner(main, s, edited, view, &target, &mut visited)?;
    let prefix = if target == "_window_" {
        "/root".into()
    } else {
        format!("{}/children/0", group_path(&shown, &target, "")?)
    };
    Some((shown, prefix))
}

/// The variant edited, shown inside its window ([`canvas_context`]): the
/// window put together and where the variant is in it, with what it was
/// put together of.
pub(crate) struct Context {
    /// The window's generation and Interact's session's stamp where its
    /// window is what is shown ([`Canvas::window_gen`],
    /// `interaction::Session::revision`), and the variant's name; `None`
    /// where it is not to be kept.
    at: Option<(u64, Option<u64>, String)>,
    pub(super) doc: Value,
    pub(super) prefix: String,
}

/// [`canvas_context`] of `doc` (the window, or what is shown in its place)
/// and `s`, taken as it was last put together where the window is known not
/// to have changed since (`trusted`: the generation proven in this pass,
/// `at` being of it): a variant of 304 controls was put together anew each
/// frame (277 µs, the review of November 2026's N13). `at` is `None` where
/// what is shown is not the window's own (a gesture under way); the
/// document is then not to be kept ([`Context::keep`]).
pub(crate) fn kept_context(
    doc: &Value,
    s: &Settings,
    state: &mut Canvas,
    at: Option<(u64, Option<u64>)>,
    trusted: bool,
) -> Option<Context> {
    let kept = state.context.take();
    let view = state.edit_view.as_deref()?;
    let of = at.map(|(generation, session)| (generation, session, view.to_owned()));
    if let Some(of) = of.as_ref().filter(|_| trusted)
        && let Some(kept) = kept.filter(|k| k.at.as_ref() == Some(of))
    {
        debug_assert!(
            canvas_context(doc, s, state).is_some_and(|(d, p)| d == kept.doc && p == kept.prefix),
            "a variant's window changed while kept"
        );
        return Some(kept);
    }
    state.walks.contexts += 1;
    let (doc, prefix) = canvas_context(doc, s, state)?;
    Some(Context { at: of, doc, prefix })
}

impl Context {
    /// Whether it may be taken in a later frame: put together of the
    /// window's own (not a gesture's copy).
    pub(crate) fn keep(&self) -> bool {
        self.at.is_some()
    }
}

/// The JSON pointer of the group with ID `id` in `node` (itself at
/// `path`), the first in the order of its keys. (Put together on the way
/// back from the group, not as a path for every value passed on the way
/// to it.)
pub fn group_path(node: &Value, id: &str, path: &str) -> Option<String> {
    /// Whether the group is in `node`: `steps` then has the pointer's
    /// steps from the group up.
    fn find(node: &Value, id: &str, steps: &mut Vec<String>) -> bool {
        if node["type"] == "group" && node["id"] == id {
            return true;
        }
        match node {
            Value::Object(o) => o.iter().any(|(k, v)| {
                let found = find(v, id, steps);
                if found {
                    steps.push(format!("/{}", k.replace('~', "~0").replace('/', "~1")));
                }
                found
            }),
            Value::Array(a) => a.iter().enumerate().any(|(i, v)| {
                let found = find(v, id, steps);
                if found {
                    steps.push(format!("/{i}"));
                }
                found
            }),
            _ => false,
        }
    }
    let mut steps = Vec::new();
    find(node, id, &mut steps)
        .then(|| std::iter::once(path.to_owned()).chain(steps.into_iter().rev()).collect())
}

pub(super) fn canvas_path<'a>(
    path: &'a str,
    prefix: Option<&str>,
) -> Option<std::borrow::Cow<'a, str>> {
    match prefix {
        None => Some(path.into()),
        Some(prefix) if path == prefix => Some("/root".into()),
        Some(prefix) => {
            path.strip_prefix(&format!("{prefix}/")).map(|tail| format!("/root/{tail}").into())
        }
    }
}

/// [`context_document`], with variant `edited.0` as `edited.1` has it in
/// place of the settings' own (the one being edited on the canvas).
fn context_document_inner(
    doc: &Value,
    s: &Settings,
    edited: Option<(&str, &Value)>,
    view: &str,
    target: &str,
    visited: &mut std::collections::BTreeSet<String>,
) -> Option<Value> {
    // (A window that is no object has no root to show a variant in:
    // `result["root"]` below would panic on a list or a number.)
    if !doc.is_object() || !visited.insert(view.into()) {
        return None;
    }
    let as_edited = |name: &str| edited.filter(|(n, _)| *n == name).map(|(_, layout)| layout);
    let layout = as_edited(view).or_else(|| s.variants.get(view))?;
    let mut result = doc.clone();
    if target == "_window_" {
        result["root"] = layout.clone();
    } else {
        // A target may itself exist only in another alternate layout.
        if group_mut(&mut result["root"], target).is_none() {
            // (The edited variant too, where the settings don't have it
            // yet: in the order of their names, as the settings keep them.)
            let named: std::collections::BTreeSet<&str> = (s.variants.keys().map(String::as_str))
                .chain(edited.map(|(name, _)| name))
                .collect();
            result = named
                .into_iter()
                .filter(|n| *n != view)
                .filter(|n| {
                    let layout = as_edited(n).or_else(|| s.variants.get(*n));
                    layout.is_some_and(|v| mg_nui::group_ids(v).contains(target))
                })
                .find_map(|parent| {
                    let parent_target = target_for(s, parent)?;
                    let mut visited = visited.clone();
                    context_document_inner(doc, s, edited, parent, &parent_target, &mut visited)
                })?;
        }
        group_mut(&mut result["root"], target)?["children"] = json!([layout]);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A group's pointer is what a path made for every value on the way
    /// gave: the first group of the ID in key order, its keys escaped.
    #[test]
    fn a_group_s_pointer_is_made_on_the_way_back() {
        fn slow(node: &Value, id: &str, path: &str) -> Option<String> {
            if node["type"] == "group" && node["id"] == id {
                return Some(path.into());
            }
            match node {
                Value::Object(o) => o.iter().find_map(|(k, v)| {
                    slow(v, id, &format!("{path}/{}", k.replace('~', "~0").replace('/', "~1")))
                }),
                Value::Array(a) => {
                    a.iter().enumerate().find_map(|(i, v)| slow(v, id, &format!("{path}/{i}")))
                }
                _ => None,
            }
        }
        let group =
            |id: &str, inside: Value| json!({"type": "group", "id": id, "children": [inside]});
        let doc = json!({"root": {"type": "col", "children": [
            {"type": "label"},
            {"type": "row", "a/b": [group("slash", json!({"type": "col"}))],
                "c~d": {"x": group("tilde", json!(1))},
                "children": [group("outer", group("inner", json!({"type": "col"}))),
                    group("inner", json!(null))]}]}});
        for id in ["slash", "tilde", "outer", "inner", "none", ""] {
            for prefix in ["", "/root"] {
                let found = group_path(&doc, id, prefix);
                assert_eq!(found, slow(&doc, id, prefix), "{id:?} from {prefix:?}");
                if let Some(path) = found.filter(|_| prefix.is_empty()) {
                    assert_eq!(doc.pointer(&path).unwrap()["id"], id, "{path}");
                }
            }
        }
        assert_eq!(group_path(&doc, "none", ""), None);
        assert_eq!(group_path(&group("top", json!(1)), "top", "/root").as_deref(), Some("/root"));
    }

    /// The window with a variant as it is being edited is the window with
    /// the settings holding that variant: given beside the settings, where
    /// they were copied whole to hold it.
    #[test]
    fn a_variant_being_edited_is_shown_as_if_the_settings_held_it() {
        let group =
            |id: &str, inside: Value| json!({"type": "group", "id": id, "children": [inside]});
        let col =
            |text: &str| json!({"type": "col", "children": [{"type": "label", "value": text}]});
        let mut doc = mg_nui::window();
        doc["root"] = json!({"type": "col", "children": [group("pages", col("first"))]});
        let mut s = Settings::default();
        // "details" is shown in "pages"; "deep" in a group only "details" has.
        s.variants.insert(
            "details".into(),
            json!({"type": "col", "children": [
            group("nested", col("in details"))]}),
        );
        s.variants.insert("deep".into(), col("deep, saved"));
        s.variant_targets.insert("details".into(), "pages".into());
        s.variant_targets.insert("deep".into(), "nested".into());
        let edits = [
            ("details", json!({"type": "row", "children": [group("nested", col("edited"))]})),
            ("deep", col("deep, edited")),
            // (Not in the settings yet.)
            ("new", col("new")),
        ];
        for (view, root) in &edits {
            let mut held = s.clone();
            held.variants.insert((*view).into(), root.clone());
            if *view == "new" {
                held.variant_targets.insert("new".into(), "pages".into());
            }
            let targets = &held;
            for shown in ["details", "deep", "new"] {
                let Some(target) = target_for(targets, shown) else { continue };
                let mut visited = Default::default();
                let beside = context_document_inner(
                    &doc,
                    targets,
                    Some((view, root)),
                    shown,
                    &target,
                    &mut visited,
                );
                let whole = context_document(&doc, &held, shown, &target);
                assert_eq!(beside, whole, "{shown} while {view} is edited");
                assert!(whole.is_some() || shown == "new", "{shown} while {view} is edited");
            }
        }
        // And with the settings not holding the edited variant at all.
        let (view, root) = &edits[0];
        let mut without = s.clone();
        without.variants.remove("details");
        let mut visited = Default::default();
        let shown = context_document_inner(
            &doc,
            &without,
            Some((view, root)),
            "deep",
            "nested",
            &mut visited,
        )
        .expect("the group is the edited variant's");
        assert_eq!(shown["root"]["children"][0]["children"][0]["type"], "row");
    }

    #[test]
    fn context_path_mapping_does_not_admit_siblings_or_prefix_collisions() {
        let prefix = "/root/children/1/children/0";
        assert_eq!(canvas_path(prefix, Some(prefix)).as_deref(), Some("/root"));
        assert_eq!(
            canvas_path(&format!("{prefix}/children/2"), Some(prefix)).as_deref(),
            Some("/root/children/2")
        );
        for outside in
            ["/root", "/root/children/1", "/root/children/1/children/01", "/root/children/2"]
        {
            assert!(canvas_path(outside, Some(prefix)).is_none());
        }
    }
}
