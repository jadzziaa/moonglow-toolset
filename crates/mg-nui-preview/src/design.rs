//! Control names, templates and insertion on a canvas.
use super::*;
#[derive(Debug, Clone)]
pub struct Insert(pub &'static str);

#[derive(Debug, Clone, Copy)]
pub struct ComponentSpec {
    pub ty: &'static str,
    pub title: &'static str,
    pub sentence: &'static str,
    pub search: &'static str,
    pub summary: &'static str,
}

type ComponentGroup = (&'static str, &'static [ComponentSpec]);

const fn spec(
    ty: &'static str,
    title: &'static str,
    sentence: &'static str,
    search: &'static str,
    summary: &'static str,
) -> ComponentSpec {
    ComponentSpec { ty, title, sentence, search, summary }
}

pub const COMPONENTS: &[ComponentGroup] = &[
    (
        "Layout",
        &[
            spec("col", "Column", "Column", "col column", "Stack vertically"),
            spec("row", "Row", "Row", "row row", "Arrange side by side"),
            spec("group", "Group", "Group", "group group", "A bordered container"),
            spec(
                "swap",
                "Swap Layout",
                "Swap layout",
                "swap swap layout",
                "A Group slot with alternate layouts",
            ),
            spec("spacer", "Spacer", "Spacer", "spacer spacer", "Leave space between controls"),
        ],
    ),
    (
        "Text & Actions",
        &[
            spec("label", "Label", "Label", "label label", "A short line of text"),
            spec("text", "Text Block", "Text block", "text text block", "Longer, scrollable text"),
            spec("button", "Button", "Button", "button button", "A clickable action"),
            spec(
                "button_select",
                "Toggle Button",
                "Toggle button",
                "button_select toggle button",
                "A selectable action",
            ),
        ],
    ),
    (
        "Inputs",
        &[
            spec("textedit", "Text Input", "Text input", "textedit text input", "Let players type"),
            spec("check", "Checkbox", "Checkbox", "check checkbox", "An on/off option"),
            spec("combo", "Dropdown", "Dropdown", "combo dropdown", "Choose from a list"),
            spec(
                "slider",
                "Integer Slider",
                "Integer slider",
                "slider integer slider",
                "Choose a whole number",
            ),
            spec(
                "sliderf",
                "Decimal Slider",
                "Decimal slider",
                "sliderf decimal slider",
                "Choose a decimal value",
            ),
            spec(
                "color_picker",
                "Color Picker",
                "Color picker",
                "color_picker color picker",
                "Choose a color",
            ),
        ],
    ),
    (
        "Display & Navigation",
        &[
            spec("image", "Image", "Image", "image image", "Display a game resource"),
            spec(
                "button_image",
                "Image Button",
                "Image button",
                "button_image image button",
                "An action with an image",
            ),
            spec(
                "progress",
                "Progress Bar",
                "Progress bar",
                "progress progress bar",
                "Show progress",
            ),
            spec("list", "List", "List", "list list", "Repeat a row template"),
            spec("options", "Options", "Options", "options options", "A set of choices"),
            spec("tabbar", "Tabs", "Tabs", "tabbar tabs", "Switch between choices"),
            spec("chart", "Chart", "Chart", "chart chart", "Plot a data series"),
        ],
    ),
];

fn title(ty: &str) -> &str {
    COMPONENTS.iter().flat_map(|(_, items)| *items).find(|c| c.ty == ty).map_or(ty, |c| c.sentence)
}

pub fn node_name(node: &Value) -> String {
    let kind = title(node["type"].as_str().unwrap_or("Window"));
    let text = node["label"].as_str().or_else(|| node["value"].as_str()).filter(|s| !s.is_empty());
    match text {
        Some(t) => format!("{kind} · {}", t.chars().take(28).collect::<String>()),
        None => kind.into(),
    }
}

/// Clicking a palette item adds to the selected container, or to its nearest
/// container ancestor. Selection follows the new node (including list cells).
pub fn insert(v: &mut Value, selected: &mut String, ty: &str) {
    let ty = if ty == "swap" { "group" } else { ty };
    let Some(parent_path) = insertion_parent(v, selected) else { return };
    let mut node = mg_nui::template(ty);
    assign_ids(&mut node, v);
    let Some(parent) = v.pointer_mut(&parent_path) else { return };
    fit_into(parent, &mut node);
    if parent["type"] == "list" {
        if let Some(cells) = parent["row_template"].as_array_mut() {
            *selected = format!("{parent_path}/row_template/{}/0", cells.len());
            cells.push(json!([node, 150.0, true]));
        }
    } else if let Some(children) = parent["children"].as_array_mut() {
        *selected = format!("{parent_path}/children/{}", children.len());
        children.push(node);
    }
}

/// Shrink a control put in a row of a fixed height (or a column of a fixed
/// width) to what fits there with its margins: the client refuses the whole
/// window if it doesn't (mg_nui::validate). Too little room: no fixed size.
pub fn fit_into(parent: &Value, node: &mut Value) {
    let key = match parent["type"].as_str() {
        Some("row") => "height",
        Some("col") => "width",
        _ => return,
    };
    let (Some(room), Some(size)) = (parent[key].as_f64(), node[key].as_f64()) else { return };
    let margin = node["margin"].as_f64().unwrap_or(2.0);
    if size + 2.0 * margin > room
        && let Some(object) = node.as_object_mut()
    {
        let fits = room - 2.0 * margin;
        if fits >= 8.0 {
            object.insert(key.into(), json!(fits));
        } else {
            object.remove(key);
        }
    }
}

pub fn insertion_parent(v: &Value, selected: &str) -> Option<String> {
    let mut path = if selected.is_empty() { "/root" } else { selected }.to_owned();
    loop {
        let node = v.pointer(&path)?;
        if (matches!(node["type"].as_str(), Some("col" | "row")) && node["children"].is_array())
            || (node["type"] == "list" && node["row_template"].is_array())
        {
            return Some(path);
        }
        if node["type"] == "group" && node["children"][0]["children"].is_array() {
            return Some(format!("{path}/children/0"));
        }
        let (parent, _, _) = array_position(&path)?;
        path = parent.rsplit_once('/')?.0.to_owned();
    }
}
