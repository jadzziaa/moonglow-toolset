//! The area header's controls in one table (the toolbar rework,
//! `docs/area-toolbar-rework-proposal.md`, the owner's rulings TB-3, TB-4
//! and TB-6 of 2026-12-08): each control that can be hidden, by its one
//! name (the name on its row, in its tooltip, in Options › Area › Header,
//! and in the manual), the names a stored list of hidden controls kept
//! before (read as the new one, [`canonical`]), and its heading in
//! Options' list, in the row's order; then each toggle of the header as
//! a command ([`Toggle`]: no key at first, found in Quick Open by its
//! name and by Aurora's caption).

use mg_area::ObjectKind;

/// A heading of Options › Area › Header's list, in the row's order: the
/// shelf, the left group, the right group, the compass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Heading {
    Tools,
    Placing,
    Show,
    View,
    Lighting,
    Scene,
    Overlays,
    Audio,
    Area,
    Camera,
}

impl Heading {
    pub(crate) const ALL: [Heading; 10] = [
        Heading::Tools,
        Heading::Placing,
        Heading::Show,
        Heading::View,
        Heading::Lighting,
        Heading::Scene,
        Heading::Overlays,
        Heading::Audio,
        Heading::Area,
        Heading::Camera,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Heading::Tools => "Tools",
            Heading::Placing => "Placing",
            Heading::Show => "Show",
            Heading::View => "View",
            Heading::Lighting => "Lighting",
            Heading::Scene => "Scene",
            Heading::Overlays => "Overlays",
            Heading::Audio => "Audio",
            Heading::Area => "Area",
            Heading::Camera => "Camera",
        }
    }
}

/// A control of the header, the shelf, or the compass that can be hidden.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Control {
    /// Its one name (TB-4).
    pub(crate) name: &'static str,
    /// The names a stored list kept it by before (the retired toolbar's).
    pub(crate) old: &'static [&'static str],
    pub(crate) heading: Heading,
}

const fn c(name: &'static str, old: &'static [&'static str], heading: Heading) -> Control {
    Control { name, old, heading }
}

// The controls' names, for the header, the shelf, and the compass.
pub(crate) const SELECT_TILES: &str = "Select Tiles";
pub(crate) const PAINT: &str = "Paint";
pub(crate) const RULER: &str = "Ruler";
pub(crate) const SNAP_TO_GRID: &str = "Snap to Grid";
pub(crate) const SNAP_TO_ANGLE: &str = "Snap to Angle";
pub(crate) const TOGETHER: &str = "Together";
pub(crate) const ONTO_OBJECTS: &str = "Onto Objects";
pub(crate) const STICK_TO_GROUND: &str = "Stick to Ground";
pub(crate) const SHOW_START: &str = "Show Start Location";
pub(crate) const SHOW_ALL: &str = "Show All";
pub(crate) const SHOW_NONE: &str = "Show None";
pub(crate) const DAY_AND_NIGHT: &str = "Day and Night";
pub(crate) const USE_AREA_LIGHTING: &str = "Use Area Lighting";
pub(crate) const SHADOWS: &str = "Shadows";
pub(crate) const FOG: &str = "Fog";
pub(crate) const PLAYERS_LIGHT: &str = "Player's Light";
pub(crate) const FADE_GEOMETRY: &str = "Fade Geometry";
pub(crate) const ANIMATIONS: &str = "Animations";
pub(crate) const GRASS: &str = "Grass";
pub(crate) const TILE_BORDER: &str = "Tile Border";
pub(crate) const SKY: &str = "Sky";
pub(crate) const SHADERS: &str = "Shaders";
pub(crate) const GRID: &str = "Grid";
pub(crate) const MINIMAP: &str = "Minimap";
pub(crate) const ALIGNMENT_GUIDES: &str = "Alignment Guides";
pub(crate) const INVISIBLE_OBJECTS: &str = "Invisible Objects";
pub(crate) const TRAPS: &str = "Traps";
pub(crate) const WALKMESH: &str = "Walkmesh";
pub(crate) const SOUND_RANGES: &str = "Sound Ranges";
pub(crate) const PLAY_PLACED_SOUNDS: &str = "Play Placed Sounds";
pub(crate) const PLAY_AMBIENT_SOUND: &str = "Play Ambient Sound";
pub(crate) const PLAY_AMBIENT_MUSIC: &str = "Play Ambient Music";
pub(crate) const AREA_PROPERTIES: &str = "Area Properties";
pub(crate) const TO_SCRATCH: &str = "To Scratch";
pub(crate) const REORIENT_CAMERA: &str = "Reorient Camera";
pub(crate) const GO_TO_START: &str = "Go to Start Location";
pub(crate) const FOCUS_SELECTION: &str = "Focus Selection";
pub(crate) const VIEW_WHOLE_AREA: &str = "View the Whole Area";

/// Every control that can be hidden, in Options' order: under its
/// heading, in the row's order.
pub(crate) const CONTROLS: &[Control] = &[
    c(SELECT_TILES, &[], Heading::Tools),
    c(PAINT, &[], Heading::Tools),
    c(RULER, &[], Heading::Tools),
    c(SNAP_TO_GRID, &["Snap"], Heading::Placing),
    c(SNAP_TO_ANGLE, &["Turn"], Heading::Placing),
    c(TOGETHER, &[], Heading::Placing),
    c(ONTO_OBJECTS, &[], Heading::Placing),
    c(STICK_TO_GROUND, &[], Heading::Placing),
    c("Show Creatures", &[], Heading::Show),
    c("Show Doors", &[], Heading::Show),
    c("Show Encounters", &[], Heading::Show),
    c("Show Items", &[], Heading::Show),
    c("Show Placeables", &[], Heading::Show),
    c("Show Sounds", &[], Heading::Show),
    c("Show Stores", &[], Heading::Show),
    c("Show Triggers", &[], Heading::Show),
    c("Show Waypoints", &[], Heading::Show),
    c(SHOW_START, &["Start"], Heading::Show),
    c(SHOW_ALL, &["All"], Heading::Show),
    c(SHOW_NONE, &["None"], Heading::Show),
    c(DAY_AND_NIGHT, &["Night"], Heading::View),
    c(USE_AREA_LIGHTING, &["Lighting"], Heading::Lighting),
    c(SHADOWS, &[], Heading::Lighting),
    c(FOG, &[], Heading::Lighting),
    c(PLAYERS_LIGHT, &[], Heading::Lighting),
    c(FADE_GEOMETRY, &[], Heading::Scene),
    c(ANIMATIONS, &[], Heading::Scene),
    c(GRASS, &[], Heading::Scene),
    c(TILE_BORDER, &[], Heading::Scene),
    c(SKY, &[], Heading::Scene),
    c(SHADERS, &[], Heading::Scene),
    c(GRID, &[], Heading::Overlays),
    c(MINIMAP, &[], Heading::Overlays),
    c(ALIGNMENT_GUIDES, &[], Heading::Overlays),
    c(INVISIBLE_OBJECTS, &[], Heading::Overlays),
    c(TRAPS, &[], Heading::Overlays),
    c(SOUND_RANGES, &[], Heading::Overlays),
    c(WALKMESH, &["Walkmesh…"], Heading::Overlays),
    c(PLAY_PLACED_SOUNDS, &["Sounds"], Heading::Audio),
    c(PLAY_AMBIENT_SOUND, &["Ambient"], Heading::Audio),
    c(PLAY_AMBIENT_MUSIC, &["Music"], Heading::Audio),
    c(AREA_PROPERTIES, &[], Heading::Area),
    c(TO_SCRATCH, &[], Heading::Area),
    c(REORIENT_CAMERA, &[], Heading::Camera),
    c(GO_TO_START, &[], Heading::Camera),
    c(FOCUS_SELECTION, &[], Heading::Camera),
    c(VIEW_WHOLE_AREA, &[], Heading::Camera),
];

/// The control named `name`, by its name or a name a stored list kept it
/// by before.
pub(crate) fn find(name: &str) -> Option<&'static Control> {
    (CONTROLS.iter().find(|c| c.name == name))
        .or_else(|| CONTROLS.iter().find(|c| c.old.contains(&name)))
}

/// A stored list's name read as the control's name now (a name no
/// control has is kept as it is: a newer Moonglow's).
pub(crate) fn canonical(name: &str) -> &str {
    // (The new names first: "Sounds" is an old name of Play Placed
    // Sounds, and no new name is an old one.)
    find(name).map_or(name, |c| c.name)
}

/// A stored list of hidden controls read with today's names, each once,
/// in its order.
pub(crate) fn read_hidden(list: &mut Vec<String>) {
    let mut out: Vec<String> = Vec::with_capacity(list.len());
    for name in list.drain(..) {
        let now = canonical(&name).to_string();
        if !out.contains(&now) {
            out.push(now);
        }
    }
    *list = out;
}

/// The name of the control that shows or hides the objects of `kind`
/// ("Show Creatures").
pub(crate) fn kind_name(kind: ObjectKind) -> String {
    format!("Show {}", kind.label())
}

/// A toggle of the header as a command (TB-6): it can be given a key in
/// Options › Keyboard (none at first) and is found in Quick Open by its
/// name and by Aurora's caption. It acts on the area in front whether
/// its control is shown or hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toggle {
    Show(ObjectKind),
    ShowStart,
    ShowAll,
    ShowNone,
    DayAndNight,
    UseAreaLighting,
    Shadows,
    Fog,
    PlayersLight,
    Animations,
    Grass,
    TileBorder,
    Sky,
    Shaders,
    ShowOverlays,
    Grid,
    Minimap,
    AlignmentGuides,
    InvisibleObjects,
    Traps,
    GroundWalkmesh,
    ObjectWalkmeshes,
    SoundRanges,
    PlayPlacedSounds,
    PlayAmbientSound,
    PlayAmbientMusic,
    SnapToGrid,
    SnapToAngle,
    Together,
    OntoObjects,
    StickToGround,
    TileProperties,
}

impl Toggle {
    /// Every one, in the row's order.
    #[doc(hidden)]
    pub fn all() -> Vec<Toggle> {
        use Toggle::*;
        let mut all =
            vec![SnapToGrid, SnapToAngle, Together, OntoObjects, StickToGround, TileProperties];
        all.extend(ObjectKind::ALL.map(Show));
        all.extend([
            ShowStart,
            ShowAll,
            ShowNone,
            DayAndNight,
            UseAreaLighting,
            Shadows,
            Fog,
            PlayersLight,
            Animations,
            Grass,
            TileBorder,
            Sky,
            Shaders,
            ShowOverlays,
            Grid,
            Minimap,
            AlignmentGuides,
            InvisibleObjects,
            Traps,
            GroundWalkmesh,
            ObjectWalkmeshes,
            SoundRanges,
            PlayPlacedSounds,
            PlayAmbientSound,
            PlayAmbientMusic,
        ]);
        all
    }

    /// Its name: its control's (Show Stores, Ground Walkmesh).
    #[doc(hidden)]
    pub fn name(self) -> std::borrow::Cow<'static, str> {
        use Toggle::*;
        match self {
            Show(kind) => kind_name(kind).into(),
            ShowStart => SHOW_START.into(),
            ShowAll => SHOW_ALL.into(),
            ShowNone => SHOW_NONE.into(),
            DayAndNight => DAY_AND_NIGHT.into(),
            UseAreaLighting => USE_AREA_LIGHTING.into(),
            Shadows => SHADOWS.into(),
            Fog => FOG.into(),
            PlayersLight => PLAYERS_LIGHT.into(),
            Animations => ANIMATIONS.into(),
            Grass => GRASS.into(),
            TileBorder => TILE_BORDER.into(),
            Sky => SKY.into(),
            Shaders => SHADERS.into(),
            ShowOverlays => "Show Overlays".into(),
            Grid => GRID.into(),
            Minimap => MINIMAP.into(),
            AlignmentGuides => ALIGNMENT_GUIDES.into(),
            InvisibleObjects => INVISIBLE_OBJECTS.into(),
            Traps => TRAPS.into(),
            GroundWalkmesh => "Ground Walkmesh".into(),
            ObjectWalkmeshes => "Object Walkmeshes".into(),
            SoundRanges => SOUND_RANGES.into(),
            PlayPlacedSounds => PLAY_PLACED_SOUNDS.into(),
            PlayAmbientSound => PLAY_AMBIENT_SOUND.into(),
            PlayAmbientMusic => PLAY_AMBIENT_MUSIC.into(),
            SnapToGrid => SNAP_TO_GRID.into(),
            SnapToAngle => SNAP_TO_ANGLE.into(),
            Together => TOGETHER.into(),
            OntoObjects => ONTO_OBJECTS.into(),
            StickToGround => STICK_TO_GROUND.into(),
            TileProperties => "Tile Properties".into(),
        }
    }

    /// Aurora's caption for the same command, where it differs from the
    /// name: what a builder who comes from Aurora types in Quick Open.
    #[doc(hidden)]
    pub fn aurora(self) -> Option<&'static str> {
        use Toggle::*;
        match self {
            Show(ObjectKind::Store) => Some("Show Merchants"),
            Shadows => Some("Display Shadows"),
            Grid => Some("Display Grid"),
            GroundWalkmesh => Some("Render AABB Nodes"),
            _ => None,
        }
    }

    /// The id its keys are kept under (never to change).
    #[doc(hidden)]
    pub fn id(self) -> String {
        let name = self.name().to_lowercase().replace('\'', "");
        format!("area-{}", name.replace(' ', "-"))
    }

    /// What its tip says beside its name (Quick Open, Options › Keyboard).
    pub(crate) fn hint(self) -> &'static str {
        use Toggle::*;
        match self {
            Show(_) | ShowStart => "Show or hide them in the area in front",
            ShowAll => "Show all placed object types in the active area",
            ShowNone => "Hide all placed object types in the active area",
            DayAndNight => "Switch the active area between day and night",
            TileProperties => "Show or hide Tile Properties of the tiles selected",
            _ => "Toggle in the active area",
        }
    }
}

/// The area tools and camera commands that Quick Open offers while an
/// area is in front (their keys are the area view's, Options › Keyboard's
/// Area group), with Aurora's caption where it differs.
#[doc(hidden)]
pub fn aurora_of_key(cmd: crate::keys::Cmd) -> Option<&'static str> {
    use crate::keys::Cmd;
    match cmd {
        Cmd::SelectTiles => Some("Select Terrain"),
        Cmd::Terrain => Some("Paint Terrain"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each control has one name, no old name is a name now, and the Show
    /// rows are the kinds' names.
    #[test]
    fn every_control_has_one_name() {
        let mut names: Vec<&str> = CONTROLS.iter().map(|c| c.name).collect();
        let old: Vec<&str> = CONTROLS.iter().flat_map(|c| c.old.iter().copied()).collect();
        for o in &old {
            assert!(!names.contains(o), "{o} is an old name and a name now");
        }
        names.sort();
        let before = names.len();
        names.dedup();
        assert_eq!(names.len(), before, "a name used twice");
        for kind in ObjectKind::ALL {
            assert!(find(&kind_name(kind)).is_some(), "{kind:?}");
        }
        // (Options lists them heading by heading: each heading's together.)
        let mut seen: Vec<Heading> = Vec::new();
        for c in CONTROLS {
            if seen.last() != Some(&c.heading) {
                assert!(!seen.contains(&c.heading), "{} out of its heading", c.name);
                seen.push(c.heading);
            }
        }
        assert_eq!(seen, Heading::ALL);
    }

    /// A stored list of the retired names reads as today's, once each,
    /// and reads the same a second time; "Sounds" (Play Placed Sounds)
    /// stays apart from "Show Sounds".
    #[test]
    fn old_names_read_as_new_ones() {
        let mut list: Vec<String> =
            ["Sounds", "Show Sounds", "Start", "Night", "Walkmesh…", "Turn", "Snap", "Lighting"]
                .map(String::from)
                .to_vec();
        list.push("Play Placed Sounds".into());
        list.push("A newer Moonglow's".into());
        read_hidden(&mut list);
        assert_eq!(
            list,
            [
                "Play Placed Sounds",
                "Show Sounds",
                "Show Start Location",
                "Day and Night",
                "Walkmesh",
                "Snap to Angle",
                "Snap to Grid",
                "Use Area Lighting",
                "A newer Moonglow's",
            ]
        );
        let again = list.clone();
        read_hidden(&mut list);
        assert_eq!(list, again, "read twice, the same");
    }

    /// Each toggle has an id of its own, and its Aurora caption differs
    /// from its name.
    #[test]
    fn toggles_have_ids_of_their_own() {
        let mut ids: Vec<String> = Toggle::all().into_iter().map(Toggle::id).collect();
        assert_eq!(Toggle::PlayersLight.id(), "area-players-light");
        assert_eq!(Toggle::Show(ObjectKind::Store).id(), "area-show-stores");
        ids.sort();
        let before = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), before);
        for t in Toggle::all() {
            assert_ne!(t.aurora(), Some(&*t.name()));
        }
    }
}
