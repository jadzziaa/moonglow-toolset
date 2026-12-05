//! Placeables and doors.

use glam::Vec3;
use mg_gff::Struct;
use mg_rules::{GameData, ObjectKind};

use crate::{
    Lookup, Part, Preview, PreviewError, PreviewLight, appearance, cell, cell_f32, env_map,
};

/// The map a placeable whose appearance's `Reflection` is `default`
/// reflects: the game's own, whatever the area's ([`placeable`]).
pub const PLACEABLE_DEFAULT_ENV_MAP: &str = "chrome1";

/// A placeable blueprint (UTP fields): placeables.2da `ModelName`, its
/// `Reflection` environment map unless it is static, its light
/// (lightcolor.2da row at the light offset, of `fx_placeable01`'s radius
/// and shadows: [`placeable_light`]) unless **Illuminated** is off (`LightState` 0; absent is on) and
/// the animation of its `AnimationState`. (Illuminated off leaves the
/// model's own light nodes on, as the client does: `model_light_uniforms`
/// in `client_render.rs`.)
///
/// A static placeable's meshes don't reflect its appearance's map in the
/// client, `default` or named: its textures' alpha is their opacity
/// there, as for any placeable without one; a texture's own map (TXI
/// `envmaptexture`) it keeps (`area_env_map_look` in `client_render.rs`).
///
/// An appearance's `Reflection` of `default` is the game's own map,
/// `chrome1`, wherever the placeable stands: not the area's (its
/// tileset's `EnvMap`), which a texture's `envmaptexture default` and a
/// creature's appearance.2da `ENVMAP` `default` reflect. Read from the
/// client: in a `tin01` interior, whose map is a copper brown, a sphere
/// of each drawn with the map bound to it (`area_env_map_look` with
/// `MG_ENV_PAINT`, `MG_ENV_SHAPE=sphere` and `MG_ENV_CREATURE`). A
/// texture of its own whose TXI says `envmaptexture default` reflects the
/// area's, as on any object whose map isn't named (read from the client:
/// `program_choice_in_the_client` with `MG_LYING_ENVD=1
/// MG_REFLECTION=default`): [`Part::env_map_default`].
pub fn placeable(game: &GameData, utp: &Struct) -> Result<Preview, PreviewError> {
    placeable_with(game, utp, None)
}

/// [`placeable`], taking [`placeable_light`] from `remembered` once it
/// has been read there.
pub(crate) fn placeable_with(
    game: &GameData,
    utp: &Struct,
    remembered: Option<&crate::Remembered>,
) -> Result<Preview, PreviewError> {
    let table = game.table("placeables")?;
    let (r, model) = appearance(game, ObjectKind::Placeable, utp)?;
    let mut base = Part::new(model.unwrap_or_default());
    let is_static = utp.integer("Static").is_some_and(|v| v != 0);
    if !is_static {
        let reflection = env_map(cell(&table, r, "Reflection"));
        base.env_map_default = reflection.as_deref() == Some("default");
        base.env_map = reflection
            .map(|e| if e == "default" { PLACEABLE_DEFAULT_ENV_MAP.to_string() } else { e });
    }
    let mut lights = Vec::new();
    let illuminated = utp.integer("LightState").is_none_or(|v| v != 0);
    if let Some(c) = mg_rules::placeables::light_color(&table, r) {
        let colors = game.table("lightcolor")?;
        let ch = |col| cell_f32(&colors, c, col).unwrap_or(0.0);
        let offset = |col| cell_f32(&table, r, col).unwrap_or(0.0);
        lights.push(PreviewLight {
            offset: Vec3::new(
                offset("LightOffsetX"),
                offset("LightOffsetY"),
                offset("LightOffsetZ"),
            ),
            color: Vec3::new(ch("RED"), ch("GREEN"), ch("BLUE")),
            on: illuminated,
            ..match remembered {
                Some(r) => *r.placeable_light.get_or_init(|| placeable_light(game)),
                None => placeable_light(game),
            }
        });
    }
    let idle = state_idle(ObjectKind::Placeable, saved_state(ObjectKind::Placeable, utp));
    Ok(Preview { base, idle: idle.map(Into::into), lights, ..Preview::model("") })
}

/// The model the game gives a placeable's `LightColor` light.
pub const PLACEABLE_LIGHT_MODEL: &str = "fx_placeable01";

/// A placeable's `LightColor` light as the game loads its model,
/// [`PLACEABLE_LIGHT_MODEL`] (an override of it or a hak's copy too): its
/// first light node's `radius`, `shadow` flag, `verticaldisplacement` and
/// `shadowradius` (its radius where it has none), each the shipped
/// model's where the node has none ([`PreviewLight::SHIPPED`], also the
/// whole of it where the model can't be read). The client draws a lamp
/// post's light and its creatures' shadows by an override's (the
/// findings, "A light's shadow fades with the distance along the ground":
/// `batch6_lamp_shadow_levels`' cases of another radius, lift or
/// `shadowradius`, each an override of the model). Its color is the
/// placeable's lightcolor.2da row's, and the light stands at the row's
/// offset; the node's own color and place are not taken.
pub fn placeable_light(game: &GameData) -> PreviewLight {
    let shipped = PreviewLight::SHIPPED;
    let Some(model) = game
        .resman
        .get_named(PLACEABLE_LIGHT_MODEL, mg_core::ResType::MDL)
        .ok()
        .and_then(|d| mg_mdl::Model::read(&d).ok())
    else {
        return shipped;
    };
    let Some(node) = model.nodes.iter().find(|n| matches!(n.kind, mg_mdl::NodeKind::Light(_)))
    else {
        return shipped;
    };
    let value = |name: &str| node.value(name).and_then(|v| v.first().copied());
    let radius = value("radius").unwrap_or(shipped.radius);
    PreviewLight {
        radius,
        shadow: match &node.kind {
            mg_mdl::NodeKind::Light(l) => l.shadow,
            _ => shipped.shadow,
        },
        lift: value("verticaldisplacement").unwrap_or(shipped.lift),
        shadow_radius: value("shadowradius").filter(|&r| r > 0.0).unwrap_or(radius),
        ..shipped
    }
}

/// The animation a door or placeable stands in at `state`, its
/// `AnimationState`: a door's 0 `closed`, 1 `opened1`, 2 `opened2`; a
/// placeable's 0 `default`, 1 `open`, 2 `close`, 3 `dead`, 4 `on`, 5
/// `off`. `None` for the other kinds. The stock name: the object's own
/// `AnimationReplace` is applied over it ([`Preview::replaced_name`]).
///
/// A door opened in the game client stands at 1 when its opener was on
/// its +y side (at bearing 0), at 2 from its −y side, the panel swinging
/// away from the opener, and at 2 when opened by a script with no opener
/// (`ActionOpenDoor` on itself; `client_render/animated_objects.rs`'s
/// `reading_door_states_and_a_replaced_idle`).
pub fn state_idle(kind: ObjectKind, state: u8) -> Option<&'static str> {
    Some(match (kind, state) {
        (ObjectKind::Door, 1) => "opened1",
        (ObjectKind::Door, 2) => "opened2",
        (ObjectKind::Door, _) => "closed",
        (ObjectKind::Placeable, 1) => "open",
        (ObjectKind::Placeable, 2) => "close",
        (ObjectKind::Placeable, 3) => "dead",
        (ObjectKind::Placeable, 4) => "on",
        (ObjectKind::Placeable, 5) => "off",
        (ObjectKind::Placeable, _) => "default",
        _ => return None,
    })
}

/// A placeable's state ([`state_idle`]) of the `Animation` the engine
/// saves of a placeable at run time in place of `AnimationState`
/// (`ObjectToJson`): 0 at rest, 75 opened, 76 closed (read in the game
/// client, `reading_door_states_and_a_replaced_idle`). `None` for a value
/// not read.
pub fn placeable_state_of(animation: u32) -> Option<u8> {
    match animation {
        0 => Some(0),
        75 => Some(1),
        76 => Some(2),
        _ => None,
    }
}

/// The state a placed door or placeable was saved in: its
/// `AnimationState`, else (a placeable saved by the engine, which writes
/// `Animation` instead) its `Animation` read by [`placeable_state_of`].
pub fn saved_state(kind: ObjectKind, s: &Struct) -> u8 {
    if let Some(v) = s.integer("AnimationState") {
        return u8::try_from(v).unwrap_or(0);
    }
    let animation = s.integer("Animation").filter(|_| kind == ObjectKind::Placeable);
    animation.and_then(|a| u32::try_from(a).ok()).and_then(placeable_state_of).unwrap_or(0)
}

/// A waypoint (UTW fields): the flag of its `Appearance`, waypoint.2da
/// `RESREF` (blue, red, green, yellow), by [`mg_rules::appearance`] as
/// Verify judges it.
pub fn waypoint(game: &GameData, utw: &Struct) -> Result<Preview, PreviewError> {
    if utw.get("Appearance").is_none() {
        return Err(PreviewError::NoRow { table: "waypoint", row: 0 });
    }
    let (_, model) = crate::appearance(game, mg_rules::ObjectKind::Waypoint, utw)?;
    let model = model.ok_or_else(|| PreviewError::NoModel("waypoint".into()))?;
    Ok(Preview::model(&model))
}

/// A store's marker, as Aurora shows one: the game's `gi_store` model
/// (a store has no appearance).
pub fn store(game: &GameData) -> Result<Preview, PreviewError> {
    const MARKER: &str = "gi_store";
    if !Lookup::of(game).has_model(MARKER) {
        return Err(PreviewError::NoModel(MARKER.into()));
    }
    Ok(Preview::model(MARKER))
}

/// A sound's marker, as Aurora shows one (UTS fields): the game's
/// `gi_sound_area` for a sound heard everywhere in the area, `gi_sound_rndm`
/// for one played from a random position, else `gi_sound_pos`.
pub fn sound(game: &GameData, uts: &Struct) -> Result<Preview, PreviewError> {
    let on = |label: &str| uts.integer(label).unwrap_or(0) != 0;
    let marker = match (on("Positional"), on("RandomPosition")) {
        (false, _) => "gi_sound_area",
        (true, true) => "gi_sound_rndm",
        (true, false) => "gi_sound_pos",
    };
    if !Lookup::of(game).has_model(marker) {
        return Err(PreviewError::NoModel(marker.into()));
    }
    Ok(Preview::model(marker))
}

/// A door blueprint (UTD fields): doortypes.2da `Model` for a tileset door
/// (`Appearance` ≠ 0), else genericdoors.2da `ModelName` of its
/// `GenericType_New` (or the older `GenericType`).
pub fn door(game: &GameData, utd: &Struct) -> Result<Preview, PreviewError> {
    let (_, model) = appearance(game, ObjectKind::Door, utd)?;
    let model = model.unwrap_or_default();
    // A placed door's initial state (`AnimationState`).
    let idle = state_idle(ObjectKind::Door, saved_state(ObjectKind::Door, utd));
    Ok(Preview { idle: idle.map(Into::into), ..Preview::model(&model) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game whose override holds `fx_placeable01` as `model` (ASCII), or
    /// none.
    fn game_with(model: Option<&str>) -> GameData {
        let mut c = mg_resman::MemContainer::new();
        if let Some(m) = model {
            let key = mg_resman::ResKey::parse(PLACEABLE_LIGHT_MODEL, mg_core::ResType::MDL);
            c.insert(key.unwrap(), m.as_bytes().to_vec());
        }
        let mut rm = mg_resman::ResMan::new();
        rm.add(mg_resman::priority::OVERRIDE, "override", mg_resman::LayerClass::Directory, c);
        GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
    }

    /// `fx_placeable01` with a light node of these lines.
    fn light_model(lines: &str) -> String {
        format!(
            "newmodel fx_placeable01\nsetsupermodel fx_placeable01 NULL\nclassification effect\n\
             beginmodelgeom fx_placeable01\nnode dummy fx_placeable01\n  parent NULL\nendnode\n\
             node light AuroraLight01\n  parent fx_placeable01\n  position 0 0 0\n{lines}\
             endnode\nendmodelgeom fx_placeable01\ndonemodel fx_placeable01\n"
        )
    }

    /// A placeable's light is `fx_placeable01`'s as the game loads it: an
    /// override's radius, lift and shadow radius (its radius where it has
    /// none), and the shipped light where there is no model.
    #[test]
    fn a_placeable_s_light_is_the_loaded_fx_placeable01_s() {
        let l = placeable_light(&game_with(Some(&light_model(
            "  shadow 1\n  radius 12\n  shadowradius 30\n  verticaldisplacement 1\n",
        ))));
        assert_eq!((l.radius, l.shadow, l.lift, l.shadow_radius), (12.0, true, 1.0, 30.0));
        let l = placeable_light(&game_with(Some(&light_model("  shadow 0\n  radius 14\n"))));
        assert_eq!((l.radius, l.shadow, l.lift, l.shadow_radius), (14.0, false, 3.0, 14.0));
        assert_eq!(placeable_light(&game_with(None)), PreviewLight::SHIPPED);
    }
}
