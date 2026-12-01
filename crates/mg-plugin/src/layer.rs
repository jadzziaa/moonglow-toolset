//! A layer (API 0.12): the models a plugin adds to an area's view. Its
//! handler is run as a panel's is, beside the window and within
//! [`PANEL_BUDGET`](crate::PANEL_BUDGET), and only reads; what it returns
//! is data the window draws. Nothing of it is the module's: no save, Undo
//! or check knows it.

use std::rc::Rc;

use mg_core::{ResRef, ResType};
use mg_resman::ResKey;
use mg_rules::ObjectKind;
use mlua::{Table, Value as LuaValue};

use crate::kinds::{changed, entry};
use crate::runtime::{about, context, fail, failed, handler, shared, start};
use crate::{Host, Input, LayerDecl, PANEL_BUDGET, Plugin, PluginError, Selected};

/// The most entries of one layer; the rest are left out, and the view
/// says so. Like the next, for 144 frames a second, as measured on one
/// machine (a Radeon RX 9070 XT): what costs is each model drawn.
pub const MAX_LAYER: usize = 250;

/// The most models an area's view draws, over all its layers.
pub const MAX_LAYERS: usize = 500;

/// How many of a layer's faulty entries are named in the log; the rest
/// are counted.
const FAULTS: usize = 20;

/// How far from the area's corner an entry is, at most, meters.
const FAR: f32 = 10_000.0;

/// What an entry draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Added {
    /// A model, by its resref.
    Model(String),
    /// A row of `visualeffects.2da`.
    Effect(u32),
}

/// Where an entry is.
#[derive(Debug, Clone, PartialEq)]
pub enum Spot {
    /// A point of the area, meters.
    At([f32; 3]),
    /// A placed object: its kind, and its place in its list of the area's
    /// GIT.
    On(ObjectKind, usize),
}

/// An entry of a layer.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerEntry {
    pub shape: Added,
    pub spot: Spot,
    /// Degrees, counter-clockwise, over the object's facing.
    pub turn: f32,
    pub scale: f32,
    /// Meters, turned with the object.
    pub offset: [f32; 3],
}

/// What a layer's handler returned.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layer {
    pub entries: Vec<LayerEntry>,
    /// How many were past [`MAX_LAYER`].
    pub cut: usize,
    /// What is wrong with the entries left out, each by its number.
    pub faults: Vec<String>,
}

impl Layer {
    /// What it draws, an entry a line, as a plugin's test reads it: `model
    /// tno01_e21_03 on /Placeable List[0] turn 90 scale 2`.
    pub fn lines(&self) -> Vec<String> {
        let triple = |v: [f32; 3]| v.map(|x| x.to_string()).join(" ");
        self.entries
            .iter()
            .map(|e| {
                let mut line = match &e.shape {
                    Added::Model(m) => format!("model {m}"),
                    Added::Effect(row) => format!("vfx {row}"),
                };
                line += &match &e.spot {
                    Spot::At(p) => format!(" at {}", triple(*p)),
                    Spot::On(kind, i) => format!(" on /{}[{i}]", kind.list()),
                };
                line += &format!(" turn {} scale {}", e.turn, e.scale);
                if e.offset != [0.0; 3] {
                    line += &format!(" offset {}", triple(e.offset));
                }
                line
            })
            .collect()
    }
}

/// A number `key` of `t` (`None`: not given) that is a number, and within
/// `most` either way.
fn number(t: &Table, key: &str, most: f32) -> Result<Option<f32>, String> {
    let wrong = || format!("{key} is a number between -{most} and {most}");
    match t.get::<LuaValue>(key).map_err(|e| e.to_string())? {
        LuaValue::Nil => Ok(None),
        LuaValue::Integer(i) if (i as f32).abs() <= most => Ok(Some(i as f32)),
        // (Not a number is not within anything.)
        LuaValue::Number(n) if (n as f32).abs() <= most => Ok(Some(n as f32)),
        _ => Err(wrong()),
    }
}

/// A point `key` of `t`, `{ x, y, z }` (z 0 if left out).
fn point(t: &Table, key: &str) -> Result<Option<[f32; 3]>, String> {
    match t.get::<LuaValue>(key).map_err(|e| e.to_string())? {
        LuaValue::Nil => Ok(None),
        LuaValue::Table(p) => {
            let wrong = || format!("{key} is {{ x, y, z }}");
            let mut at = [0.0; 3];
            for (i, v) in at.iter_mut().enumerate() {
                let n: Option<f64> = p.get(i + 1).map_err(|_| wrong())?;
                let n = n.or((i == 2).then_some(0.0)).ok_or_else(wrong)? as f32;
                if n.is_nan() || n.abs() > FAR {
                    return Err(format!("{key} is farther than {FAR} m"));
                }
                *v = n;
            }
            Ok(Some(at))
        }
        _ => Err(format!("{key} is {{ x, y, z }}")),
    }
}

/// An entry read and checked. `count` gives how many objects a list of
/// the area's GIT has.
fn read(value: LuaValue, git: ResKey, count: &dyn Fn(&str) -> usize) -> Result<LayerEntry, String> {
    let LuaValue::Table(t) = value else {
        return Err("an entry is a table ({ model = \"…\", at = { x, y, z } })".into());
    };
    let get = |key: &str| t.get::<LuaValue>(key).map_err(|e| e.to_string());
    let shape = match (get("model")?, get("vfx")?) {
        (LuaValue::String(s), LuaValue::Nil) => {
            let s = s.to_string_lossy().to_ascii_lowercase();
            match ResRef::from_str(&s) {
                Ok(r) if !r.is_empty() && r.is_file_name() => Added::Model(r.to_string()),
                _ => return Err(format!("{s:?} is no model's name")),
            }
        }
        (LuaValue::Nil, LuaValue::Integer(row)) => {
            Added::Effect(u32::try_from(row).map_err(|_| format!("{row} is no row"))?)
        }
        (LuaValue::Nil, LuaValue::Number(n)) if n.fract() == 0.0 && (0.0..1e9).contains(&n) => {
            Added::Effect(n as u32)
        }
        _ => return Err("an entry has a model (a name) or a vfx (a row), one of them".into()),
    };
    let spot = match (point(&t, "at")?, get("on")?) {
        (Some(at), LuaValue::Nil) => Spot::At(at),
        (None, on) if !on.is_nil() => {
            let of = entry(&on).map_err(|e| e.to_string())?;
            match of {
                Selected::Object { area, kind, index }
                    if area == git.resref && index < count(kind.list()) =>
                {
                    Spot::On(kind, index)
                }
                _ => return Err("on is no object placed in the area".into()),
            }
        }
        _ => return Err("an entry has an at (a point) or an on (a placed object)".into()),
    };
    let scale = number(&t, "scale", 20.0)?.unwrap_or(1.0);
    if scale <= 0.0 {
        return Err("scale is over 0, to 20".into());
    }
    Ok(LayerEntry {
        shape,
        spot,
        turn: number(&t, "turn", 360_000.0)?.unwrap_or(0.0),
        scale,
        offset: point(&t, "offset")?.unwrap_or_default(),
    })
}

pub(crate) fn run(
    plugin: &Plugin,
    decl: &LayerDecl,
    area: ResRef,
    input: Input,
    host: Rc<dyn Host>,
) -> Result<Layer, PluginError> {
    let git = ResKey::new(area, ResType::GIT);
    let objects = input.module.gff(&git).and_then(Result::ok);
    let count =
        |list: &str| objects.as_ref().and_then(|g| g.root.list(list)).map_or(0, |l| l.len());
    let input = Input { budget: input.budget.or(Some(PANEL_BUDGET)), ..input };
    let sh = shared(plugin, input, &host);
    sh.no_set.set(Some("a layer only reads: ctx.settings:set is for commands"));
    let run = || -> mlua::Result<Layer> {
        let lua = start(Some(&plugin.manifest.entry), &sh)?;
        let f = handler(&lua, "mg.layers", "layer", &decl.id)?;
        let ctx = context(&lua, &sh, about(plugin))?;
        let list = match f.call::<LuaValue>((ctx, area.to_string()))? {
            LuaValue::Nil => return Ok(Layer::default()),
            LuaValue::Table(t) => t,
            _ => return fail("a layer returns a list of what it draws"),
        };
        let mut layer = Layer { cut: list.raw_len().saturating_sub(MAX_LAYER), ..Layer::default() };
        let mut wrong = 0;
        for (n, value) in list.sequence_values::<LuaValue>().take(MAX_LAYER).enumerate() {
            match read(value?, git, &count) {
                Ok(e) => layer.entries.push(e),
                // (Its time up, or stopped, as it was read: no fault of it.)
                Err(why) if sh.stopped() => return fail(why),
                Err(why) => {
                    wrong += 1;
                    if wrong <= FAULTS {
                        layer.faults.push(format!("entry {}: {why}", n + 1));
                    }
                }
            }
        }
        if wrong > FAULTS {
            layer.faults.push(format!("and {} more", wrong - FAULTS));
        }
        Ok(layer)
    };
    let layer = run().map_err(|e| failed(plugin, &sh, e))?;
    if host.cancelled() {
        return Err(PluginError::Canceled(plugin.manifest.name.clone()));
    }
    if changed(&sh) {
        return Err(PluginError::Script {
            plugin: plugin.manifest.name.clone(),
            message: format!(
                "the layer {:?} changes the module or writes outside it: a layer only reads",
                decl.id
            ),
        });
    }
    Ok(layer)
}
