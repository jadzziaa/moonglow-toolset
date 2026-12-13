//! A popover (proposal sections 6 and 8.1; the mock's `.popover`): a
//! panel hung from its button, below it with their left edges aligned or
//! below-right with their right edges aligned, so that a popover right of
//! the middle does not cover the view's top-right overlays; nothing
//! clips it (it is a layer of its own). It holds, from the top:
//!
//! - a title (`.pop-title`: 28 px, its icon in `text-2`, its words, a
//!   line under it), with a master switch at its right where it has one
//!   (`.switch`, 26 by 14): while the switch is off its rows are drawn and
//!   said disabled ([`Popover::rows_follow_switch`]);
//! - sub headings (`.pop-h`), check rows (`.pop-row.check`: 24 px, 10 px
//!   in, a box, an optional icon, the words; `.sub` 32 px in; lit
//!   `hover-row` under the pointer), action rows (an icon, the words and
//!   a weak note at the right end), separators (`.pop-sep`) and rows of
//!   the caller's own (a segmented control, a combo box);
//!
//! and is described once and shown three ways: hung from its button
//! ([`Popover::show`], [`Popover::show_hung`]), in place as a catalog
//! draws it ([`Popover::show_in_place`]), and unfolded into an editor
//! header's row as toggles where the row has room (section 5.3;
//! [`Popover::show_unfolded`], measured before by
//! [`Popover::unfolded_width`]): a check row becomes a toggle, an action
//! a word button, a separator a line, the master switch a toggle with the
//! title's icon, and a row of the caller's its unfolded form (a popover
//! with a row that has none does not unfold, [`Popover::can_unfold`]).
//! Unfolded, an arrow joined to the switch can hang the rows that the row
//! does not show ([`Popover::unfolded_arrow`]), and its icon toggles can
//! stand as one joined group ([`Popover::join_unfolded`]): the wide area
//! header's Lighting and Overlays (the owner's ruling on the area
//! toolbar, 2026-12-06).
//!
//! A hung popover closes on a click outside it and its button, on
//! Escape, and when an action row is chosen; a check row leaves it open.
//! It is the kit's own layer, not an egui popup, so that a combo box's
//! list opened from inside it (egui keeps one popup open at a time)
//! leaves it open: while any egui popup is open, a click outside and
//! Escape are that popup's.
//!
//! Accessible names: the popover is a group named by its name; a check
//! row is a check box named by its words, the switch one named by its
//! own name ("Show overlays"); unfolded, the same names on toggles.

use egui::{
    Align2, Color32, FontId, Id, Margin, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, Vec2,
    WidgetInfo, pos2, vec2,
};

use crate::button::KitButton;
use crate::controls::{self, BOX, Look};
use crate::icons::Icon;
use crate::metrics;
use crate::theme::TokensExt as _;

/// A popover's least width (`.popover`: `min-width: 220px`).
pub const POPOVER_MIN_WIDTH: f32 = 220.0;
/// The room between a popover and its button (`top: calc(100% + 4px)`).
pub const POPOVER_GAP: f32 = 4.0;
/// A popover title's height (`.pop-title`: `height: 28px`), its line
/// included.
pub const TITLE_HEIGHT: f32 = 28.0;
/// The room under a title's line (`.pop-title`: `margin-bottom: 4px`).
pub const TITLE_MARGIN: f32 = 4.0;
/// A row's padding at each side (`.pop-row`, `.pop-title`: `0 10px`).
pub const ROW_PADDING: f32 = 10.0;
/// The gap between a row's parts (`.pop-row`: `gap: 8px`).
pub const ROW_GAP: f32 = 8.0;
/// A sub row's room at its left (`.pop-row.sub`: `padding-left: 32px`).
pub const SUB_INDENT: f32 = 32.0;
/// The room before a row's note at its right end (`.pop-row .end`:
/// `padding-left: 16px`).
pub const END_GAP: f32 = 16.0;
/// The master switch's size (`.switch`: 26 by 14, its knob 10 and 2 px
/// in).
pub const SWITCH: Vec2 = vec2(26.0, 14.0);
/// The gap between an unfolded popover's parts in a header (the header's
/// own, `.editor-header`: `gap: 4px`).
pub const UNFOLDED_GAP: f32 = 4.0;
/// The seam between the parts of a joined group (`.join`: 1 px), as the
/// header's [`crate::header::JOIN_SEAM`].
pub const JOIN_SEAM: f32 = 1.0;
/// An arrow joined to the button before it ([`arrow_segment`]: 16 px,
/// `.join.kinds`' last button).
pub const ARROW_WIDTH: f32 = 16.0;

/// Where a part of a joined group stands ([`KitButton::joined`]): its
/// left corners round where it is the first, its right corners where it
/// is the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinedAt {
    /// The group's first part.
    pub first: bool,
    /// The group's last part.
    pub last: bool,
}

impl JoinedAt {
    /// A part standing alone, every corner round.
    pub const ALONE: JoinedAt = JoinedAt { first: true, last: true };

    /// `button` with this place's corners.
    pub fn on(self, button: KitButton) -> KitButton {
        button.joined(self.first, self.last)
    }
}

/// Where a popover hangs from its button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hang {
    /// Below it, their left edges aligned (`.popover.below`).
    Below,
    /// Below it, their right edges aligned, opening leftward
    /// (`.popover.below-right`): it never reaches right of its button.
    BelowRight,
    /// Above it, their left edges aligned (`.popover.above`: a button at
    /// a window's foot).
    Above,
    /// Below where the button is left of the middle of what holds it (the
    /// header, or the window), below-right where it is right of it.
    #[default]
    Auto,
}

impl Hang {
    /// The hang `self` comes to for a button at `anchor` in `frame`.
    pub fn resolved(self, anchor: Rect, frame: Rect) -> Hang {
        match self {
            Hang::Auto if anchor.center().x > frame.center().x => Hang::BelowRight,
            Hang::Auto => Hang::Below,
            hang => hang,
        }
    }

    /// The popover's pivot and the point it is pinned to, for a button at
    /// `anchor` (resolved).
    fn pin(self, anchor: Rect) -> (Align2, egui::Pos2) {
        match self {
            Hang::BelowRight => (Align2::RIGHT_TOP, anchor.right_bottom() + vec2(0.0, POPOVER_GAP)),
            Hang::Above => (Align2::LEFT_BOTTOM, anchor.left_top() - vec2(0.0, POPOVER_GAP)),
            _ => (Align2::LEFT_TOP, anchor.left_bottom() + vec2(0.0, POPOVER_GAP)),
        }
    }
}

/// A check row of a [`Popover`] (`.pop-row.check`).
#[derive(Debug)]
#[must_use = "add it with Popover::check"]
pub struct PopCheck<'a> {
    value: &'a mut bool,
    words: String,
    icon: Option<Icon>,
    /// The unfolded toggle's icon where the row draws none
    /// ([`PopCheck::unfolded_icon`]).
    unfolded_icon: Option<Icon>,
    tip: Option<String>,
    /// The unfolded toggle's tooltip where it differs from the row's
    /// ([`PopCheck::unfolded_tip`]).
    unfolded_tip: Option<String>,
    sub: bool,
    enabled: bool,
    unfolded_words: bool,
    name: Option<String>,
}

impl<'a> PopCheck<'a> {
    /// A row checking `value`, reading `words` (its accessible name).
    pub fn new(value: &'a mut bool, words: impl Into<String>) -> Self {
        let words = words.into();
        PopCheck {
            value,
            words,
            icon: None,
            unfolded_icon: None,
            tip: None,
            unfolded_tip: None,
            sub: false,
            enabled: true,
            unfolded_words: false,
            name: None,
        }
    }

    /// Named `name` for a screen reader (and tests, and an editor
    /// header's record) in place of its words: the area's Audio row
    /// "Sounds" is "Play Sounds", apart from the Show filter's "Show
    /// Sounds".
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Its accessible name: [`PopCheck::name`], or its words.
    fn accessible_name(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.words)
    }

    /// With `icon` after its box (`.ic.lead`, `text-2`); unfolded, the
    /// toggle's icon.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// With `icon` on its toggle where it is unfolded into a header, and
    /// none on its row in the popover (the area's Overlays rows: Minimap,
    /// Alignment guides, Traps and Sound ranges have their icons on the
    /// wide row's toggles alone). [`PopCheck::icon`] wins where both are
    /// given.
    pub fn unfolded_icon(mut self, icon: Icon) -> Self {
        self.unfolded_icon = Some(icon);
        self
    }

    /// Its tooltip.
    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Its tooltip where it is unfolded into a header, in place of
    /// [`PopCheck::tip`]: an icon alone names itself first ("Grid: show
    /// the tile grid", the style guide's rule for icons alone), which its
    /// row, beside its words, need not.
    pub fn unfolded_tip(mut self, tip: impl Into<String>) -> Self {
        self.unfolded_tip = Some(tip.into());
        self
    }

    /// A sub row, 32 px in (`.pop-row.sub`): an option of the row above.
    pub fn sub(mut self) -> Self {
        self.sub = true;
        self
    }

    /// Enabled (`true`, the default) or drawn and said disabled.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Unfolded into a header, its toggle shows its words beside its icon
    /// (the wide area header's Fog carries its words; Grass is an icon).
    /// A row without an icon (or an unfolded one) always shows its words.
    pub fn unfolded_words(mut self, words: bool) -> Self {
        self.unfolded_words = words;
        self
    }

    /// Whether its unfolded toggle is an icon alone (which a joined
    /// group takes, [`Popover::join_unfolded`]).
    fn icon_only(&self) -> bool {
        !self.unfolded_words && self.icon.or(self.unfolded_icon).is_some()
    }

    fn toggle(&self, enabled: bool) -> KitButton {
        let icon = self.icon.or(self.unfolded_icon);
        let mut b = KitButton::new(icon, self.words.as_str())
            .toggle(*self.value)
            .icon_only(self.icon_only())
            .enabled(enabled);
        if let Some(name) = &self.name {
            b = b.name(name.as_str());
        }
        if let Some(tip) = self.unfolded_tip.as_ref().or(self.tip.as_ref()) {
            b = b.tip(tip.as_str());
        }
        b
    }
}

/// An action row of a [`Popover`] (`.pop-row` with an icon and an
/// `.end` note): chosen, it closes the popover, and the popover's output
/// names it ([`PopoverOutput::clicked`]).
#[derive(Clone, Debug)]
#[must_use = "add it with Popover::action"]
pub struct PopAction {
    words: String,
    icon: Option<Icon>,
    end: Option<String>,
    tip: Option<String>,
    sub: bool,
    enabled: bool,
}

impl PopAction {
    /// A row reading `words` (its accessible name, and the name the
    /// output gives when it is chosen).
    pub fn new(words: impl Into<String>) -> Self {
        let words = words.into();
        PopAction { words, icon: None, end: None, tip: None, sub: false, enabled: true }
    }

    /// With `icon` before its words (`text-2`).
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// With `note` at its right end, weak (`.end`, `text-3`): its keys, a
    /// mode.
    pub fn end(mut self, note: impl Into<String>) -> Self {
        self.end = Some(note.into());
        self
    }

    /// Its tooltip.
    pub fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// A sub row, 32 px in.
    pub fn sub(mut self) -> Self {
        self.sub = true;
        self
    }

    /// Enabled (`true`, the default) or drawn and said disabled.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn button(&self, enabled: bool) -> KitButton {
        let mut b = KitButton::new(self.icon, self.words.as_str()).enabled(enabled);
        if let Some(tip) = &self.tip {
            b = b.tip(tip.as_str());
        }
        b
    }
}

/// What a popover's row of the caller's draws: in the popover, and its
/// unfolded form with its width.
type AddUi<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;
/// A row drawn across the popover's width (given).
type AddRow<'a> = Box<dyn FnOnce(&mut Ui, f32) + 'a>;
/// A part of the caller's on a header's row, told where it stands in a
/// joined group.
type AddJoined<'a> = Box<dyn FnOnce(&mut Ui, JoinedAt) + 'a>;

enum Row<'a> {
    Heading(String),
    Check(PopCheck<'a>),
    Action(PopAction),
    Separator,
    Custom {
        name: Option<String>,
        add: AddUi<'a>,
        unfolded: Option<(f32, AddUi<'a>)>,
    },
    /// A part of the caller's shown only where the popover is unfolded
    /// into a header's row ([`Popover::unfolded_only`]).
    UnfoldedOnly {
        name: String,
        width: f32,
        add: AddJoined<'a>,
        /// It is an icon button that a joined group takes
        /// ([`Popover::unfolded_only_joined`]).
        joins: bool,
    },
    /// The kit's own (an editor header's More): given the popover's
    /// width, needing `needed`; never unfolds.
    Raw {
        needed: f32,
        add: AddRow<'a>,
    },
}

impl std::fmt::Debug for Row<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Row::Heading(h) => f.debug_tuple("Heading").field(h).finish(),
            Row::Check(c) => f.debug_tuple("Check").field(c).finish(),
            Row::Action(a) => f.debug_tuple("Action").field(a).finish(),
            Row::Separator => f.write_str("Separator"),
            Row::Custom { unfolded, .. } => {
                f.debug_struct("Custom").field("unfolds", &unfolded.is_some()).finish()
            }
            Row::UnfoldedOnly { name, width, joins, .. } => f
                .debug_struct("UnfoldedOnly")
                .field("name", name)
                .field("width", width)
                .field("joins", joins)
                .finish(),
            Row::Raw { needed, .. } => f.debug_struct("Raw").field("needed", needed).finish(),
        }
    }
}

impl<'a> Row<'a> {
    /// The name a header's record and a screen reader know it by: a check
    /// row's, an action's words, a named row of the caller's.
    fn name(&self) -> Option<&str> {
        match self {
            Row::Check(c) => Some(c.accessible_name()),
            Row::Action(a) => Some(&a.words),
            Row::Custom { name, .. } => name.as_deref(),
            Row::UnfoldedOnly { name, .. } => Some(name),
            _ => None,
        }
    }

    /// Whether it is a control (not a heading or a separator).
    fn is_control(&self) -> bool {
        !matches!(self, Row::Heading(_) | Row::Separator)
    }

    /// The row drawn and said disabled (its value kept).
    fn disabled(self) -> Row<'a> {
        match self {
            Row::Check(c) => Row::Check(c.enabled(false)),
            Row::Action(a) => Row::Action(a.enabled(false)),
            Row::Custom { name, add, .. } => Row::Custom {
                name,
                add: Box::new(move |ui: &mut Ui| {
                    ui.disable();
                    add(ui)
                }),
                unfolded: None,
            },
            row => row,
        }
    }
}

/// A part of a popover's unfolded form ([`Popover::show_unfolded`]).
#[derive(Clone, Copy, Debug)]
enum PartKind {
    /// The master switch (and the arrow joined to it, where it has one).
    Switch,
    /// The arrow alone, an icon and a chevron (the switch hidden).
    Arrow,
    Separator,
    /// The row at this place.
    Row(usize),
}

#[derive(Clone, Copy, Debug)]
struct Part {
    kind: PartKind,
    width: f32,
    /// Its place in a joined group of icons ([`Popover::join_unfolded`]).
    join: Option<JoinedAt>,
}

impl Part {
    /// The room before it: a seam inside a joined group, else the gap.
    fn gap_before(&self) -> f32 {
        match self.join {
            Some(j) if !j.first => JOIN_SEAM,
            _ => UNFOLDED_GAP,
        }
    }
}

/// The arrow of a popover unfolded into a header's row
/// ([`Popover::show_unfolded_with_arrow`]): its response, and the popover
/// of the rows that the row does not show, to hang from it.
#[derive(Debug)]
pub struct UnfoldedArrow<'a> {
    /// The arrow's response (clicked: open or close what it hangs).
    pub response: Response,
    /// The rows that the row does not show, under the popover's title,
    /// named as the popover.
    pub popover: Popover<'a>,
}

/// What a popover did this frame.
#[derive(Clone, Debug, Default)]
pub struct PopoverOutput {
    /// It is open (after this frame: a click outside closed it).
    pub open: bool,
    /// Where it was drawn (hung or in place; unfolded, the row's part).
    pub rect: Option<Rect>,
    /// The words of the action rows chosen.
    pub clicked: Vec<String>,
    /// A check row, the switch or an action changed something.
    pub changed: bool,
    /// Unfolded into a header's row: each named part (the switch, a row,
    /// a part of the caller's) and where it was drawn, so that the header
    /// knows what a right click was on.
    pub parts: Vec<(String, Rect)>,
}

impl PopoverOutput {
    /// Whether the action row reading `words` was chosen.
    pub fn clicked(&self, words: &str) -> bool {
        self.clicked.iter().any(|c| c == words)
    }
}

/// A popover (module comment): its title and switch, its rows, where it
/// hangs.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use mg_uikit::popover::{PopCheck, Popover};
/// use mg_uikit::{Icon, KitButton};
/// let (mut shown, mut grid, mut minimap) = (true, false, true);
/// let button = ui.add(KitButton::new(None, "Overlays").opens(false));
/// let out = Popover::new("Overlays")
///     .title(Some(Icon::Overlays), "Overlays")
///     .switch(&mut shown, "Show overlays")
///     .check(PopCheck::new(&mut grid, "Grid").icon(Icon::Grid))
///     .check(PopCheck::new(&mut minimap, "Minimap").icon(Icon::Minimap))
///     .show(ui, &button);
/// # let _ = out;
/// # });
/// ```
#[derive(Debug)]
#[must_use = "show it with .show(ui, &button)"]
pub struct Popover<'a> {
    name: String,
    title: Option<(Option<Icon>, String)>,
    title_note: Option<String>,
    min_width: f32,
    switch: Option<(&'a mut bool, String)>,
    switch_words: Option<String>,
    switch_tip: Option<String>,
    // A marked split has a full button-sized arrow and an underline when selected.
    marked: Option<bool>,
    rows_follow_switch: bool,
    rows: Vec<Row<'a>>,
    /// The rows (by their place) shown only where it is not unfolded.
    folded: Vec<usize>,
    /// Of those, the rows its unfolded arrow does not hang either
    /// ([`Popover::hung_only`]).
    unarrowed: Vec<usize>,
    /// Unfolded, the arrow's tooltip ([`Popover::unfolded_arrow`]).
    arrow: Option<Box<str>>,
    /// Unfolded, its icon toggles stand joined ([`Popover::join_unfolded`]).
    join_unfolded: bool,
    hang: Hang,
    enabled: bool,
}

impl<'a> Popover<'a> {
    /// A popover named `name` (its group's accessible name).
    pub fn new(name: impl Into<String>) -> Self {
        Popover {
            name: name.into(),
            title: None,
            title_note: None,
            min_width: POPOVER_MIN_WIDTH,
            switch: None,
            switch_words: None,
            switch_tip: None,
            marked: None,
            rows_follow_switch: true,
            rows: Vec::new(),
            folded: Vec::new(),
            unarrowed: Vec::new(),
            arrow: None,
            join_unfolded: false,
            hang: Hang::Auto,
            enabled: true,
        }
    }

    /// Its name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// With a title (`.pop-title`): `icon` (where given) and `words`.
    pub fn title(mut self, icon: Option<Icon>, words: impl Into<String>) -> Self {
        self.title = Some((icon, words.into()));
        self
    }

    /// A weak note at its title's right end (`.pop-title .t3.small`: the
    /// Brush popover's mode, "Scatter"), in `text-3` at the small size;
    /// not beside a switch.
    pub fn title_note(mut self, words: impl Into<String>) -> Self {
        self.title_note = Some(words.into());
        self
    }

    /// At least `width` wide (a popover of the caller's rows, whose width
    /// it cannot measure: the Brush popover's 286), never less than 220.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width.max(POPOVER_MIN_WIDTH);
        self
    }

    /// With a master switch of `on` at its title's right (a title is made
    /// of the popover's name where none was given), named `name` ("Show
    /// overlays").
    pub fn switch(mut self, on: &'a mut bool, name: impl Into<String>) -> Self {
        if self.title.is_none() {
            self.title = Some((None, self.name.clone()));
        }
        self.switch = Some((on, name.into()));
        self
    }

    /// Unfolded into a header, its switch's toggle shows `words` beside
    /// the title's icon (the wide area header's Lighting), not the icon
    /// alone; its accessible name stays the switch's.
    pub fn switch_words(mut self, words: impl Into<String>) -> Self {
        self.switch_words = Some(words.into());
        self
    }

    /// Unfolded into a header, its switch's toggle has `tip` for its
    /// tooltip (the icon alone shows its name otherwise).
    pub fn switch_tip(mut self, tip: impl Into<String>) -> Self {
        self.switch_tip = Some(tip.into());
        self
    }

    /// Give the switch a square settings target and mark its active face.
    /// A suspended effect keeps its selection with a subdued mark.
    pub fn marked_switch(mut self, suspended: bool) -> Self {
        self.marked = Some(suspended);
        self
    }

    fn arrow_width(&self) -> f32 {
        if self.marked.is_some() { metrics::ICON_BUTTON } else { ARROW_WIDTH }
    }

    /// Unfolded into a header, an arrow joined to its switch
    /// (`[L Lighting|v]`) hangs the rows that the row does not show (those
    /// marked [`Popover::folded_only`], but for one that stands for a
    /// part on the row by its name: Grid's check row for the Grid
    /// toggle), under its title, and `tip` is the arrow's tooltip.
    /// Where it has no switch, the arrow is its title's icon and a
    /// chevron. Named as the popover, it opens by the keyboard and closes
    /// on Escape as a header's popover does. Where every such row is
    /// hidden, there is no arrow.
    pub fn unfolded_arrow(mut self, tip: impl Into<String>) -> Self {
        self.arrow = Some(tip.into().into_boxed_str());
        self
    }

    /// Unfolded into a header, its icon toggles (check rows without their
    /// words, and parts of the caller's added by
    /// [`Popover::unfolded_only_joined`]) stand as one joined group, 1 px
    /// seams between them (the Overlays: `[O|v] [G|M|A|T|W|R]`), apart
    /// from the switch; a separator or a part with words ends a group.
    pub fn join_unfolded(mut self) -> Self {
        self.join_unfolded = true;
        self
    }

    /// Whether its rows are disabled while its switch is off (`true`, the
    /// default): they keep their values, and come back as they were.
    pub fn rows_follow_switch(mut self, follow: bool) -> Self {
        self.rows_follow_switch = follow;
        self
    }

    /// Where it hangs ([`Hang::Auto`] where not given).
    pub fn hang(mut self, hang: Hang) -> Self {
        self.hang = hang;
        self
    }

    /// A sub heading (`.pop-h`).
    pub fn heading(mut self, words: impl Into<String>) -> Self {
        self.rows.push(Row::Heading(words.into()));
        self
    }

    /// A check row.
    pub fn check(mut self, check: PopCheck<'a>) -> Self {
        self.rows.push(Row::Check(check));
        self
    }

    /// An action row.
    pub fn action(mut self, action: PopAction) -> Self {
        self.rows.push(Row::Action(action));
        self
    }

    /// A separator (`.pop-sep`).
    pub fn separator(mut self) -> Self {
        self.rows.push(Row::Separator);
        self
    }

    /// A row of the caller's (laid out left to right, 10 px in, at least
    /// a control high): a popover with one does not unfold
    /// ([`Popover::custom_unfolded`] gives it a form for the row).
    pub fn custom(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.rows.push(Row::Custom { name: None, add: Box::new(add), unfolded: None });
        self
    }

    /// A row of the caller's named `name` (in the header's record where
    /// it is unfolded, [`Popover::check_names`]), `add` in the popover and
    /// `unfolded`, exactly `width` wide and a control high, in a header's
    /// row (Fade Geometry's combo box).
    pub fn custom_unfolded(
        mut self,
        name: impl Into<String>,
        add: impl FnOnce(&mut Ui) + 'a,
        width: f32,
        unfolded: impl FnOnce(&mut Ui) + 'a,
    ) -> Self {
        let unfolded: AddUi<'a> = Box::new(unfolded);
        let name = Some(name.into());
        self.rows.push(Row::Custom { name, add: Box::new(add), unfolded: Some((width, unfolded)) });
        self
    }

    /// The row added last is shown only where the popover hangs (and in
    /// an editor header's More), not where it is unfolded into the row:
    /// with [`Popover::unfolded_only`], several rows that stand as one
    /// control on the row (the area's three kinds of shadows and their
    /// quality, under one Shadows toggle). A row of the caller's so
    /// marked needs no unfolded form.
    pub fn folded_only(mut self) -> Self {
        if let Some(last) = self.rows.len().checked_sub(1) {
            self.folded.push(last);
        }
        self
    }

    /// The row added last is shown only where the popover hangs from its
    /// own button (and in an editor header's More): neither on the row
    /// nor under its unfolded arrow ([`Popover::unfolded_arrow`]), where
    /// a part of the caller's on the row has rows of its own (the area's
    /// kinds of shadows under Lighting, which the wide row's Shadows split
    /// button hangs itself).
    pub fn hung_only(mut self) -> Self {
        if let Some(last) = self.rows.len().checked_sub(1) {
            self.folded.push(last);
            self.unarrowed.push(last);
        }
        self
    }

    /// A part of the caller's named `name`, `add` laid out exactly
    /// `width` wide and a control high, shown only where the popover is
    /// unfolded into a header's row (the rows marked
    /// [`Popover::folded_only`] stand for it where it hangs).
    pub fn unfolded_only(
        mut self,
        name: impl Into<String>,
        width: f32,
        add: impl FnOnce(&mut Ui) + 'a,
    ) -> Self {
        let add: AddJoined<'a> = Box::new(move |ui: &mut Ui, _| add(ui));
        self.rows.push(Row::UnfoldedOnly { name: name.into(), width, add, joins: false });
        self
    }

    /// A part of the caller's, as [`Popover::unfolded_only`], that is an
    /// icon button ([`metrics::ICON_BUTTON`] wide) and stands in a joined
    /// group where the popover joins its icons
    /// ([`Popover::join_unfolded`]): `add` is told where it stands, to
    /// draw its button with those corners ([`JoinedAt::on`]). The
    /// Overlays' Grid and Walkmesh, toggles with menus of their own.
    pub fn unfolded_only_joined(
        mut self,
        name: impl Into<String>,
        add: impl FnOnce(&mut Ui, JoinedAt) + 'a,
    ) -> Self {
        let (name, width) = (name.into(), metrics::ICON_BUTTON);
        self.rows.push(Row::UnfoldedOnly { name, width, add: Box::new(add), joins: true });
        self
    }

    /// Enabled (`true`, the default) or, with its switch and every row,
    /// drawn and said disabled (an editor header's item disabled).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A row of the kit's own, drawn across the popover's width (given
    /// to `add`), which needs `needed` (an editor header's More).
    pub(crate) fn raw(mut self, needed: f32, add: impl FnOnce(&mut Ui, f32) + 'a) -> Self {
        self.rows.push(Row::Raw { needed, add: Box::new(add) });
        self
    }

    /// Its rows moved after `self`'s, under a heading of `heading`: its
    /// switch as a check row, its rows disabled while that is off where
    /// they follow it (an editor header's popover moved into More).
    pub(crate) fn append(mut self, heading: &str, other: Popover<'a>) -> Self {
        let enabled = other.rows_enabled();
        self.rows.push(Row::Heading(heading.to_string()));
        if let Some((on, name)) = other.switch {
            self.rows.push(Row::Check(PopCheck::new(on, name).enabled(other.enabled)));
        }
        for row in other.rows {
            if matches!(row, Row::UnfoldedOnly { .. }) {
                continue;
            }
            self.rows.push(match row {
                Row::Check(c) => {
                    let e = c.enabled && enabled;
                    Row::Check(c.enabled(e))
                }
                Row::Action(a) => {
                    let e = a.enabled && enabled;
                    Row::Action(a.enabled(e))
                }
                Row::Custom { name, add, .. } if !enabled => Row::Custom {
                    name,
                    add: Box::new(move |ui: &mut Ui| {
                        ui.disable();
                        add(ui)
                    }),
                    unfolded: None,
                },
                row => row,
            });
        }
        self
    }

    /// Whether it has no rows (and no title).
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.title.is_none()
    }

    /// The names of its switch, check and action rows and named rows of
    /// the caller's (in order): what its unfolded form shows on the row,
    /// by these names.
    pub fn check_names(&self) -> Vec<String> {
        let rows = self.rows.iter().enumerate().filter_map(|(i, r)| match r {
            _ if self.folded.contains(&i) => None,
            Row::Check(c) => Some(c.accessible_name().to_string()),
            Row::Action(a) => Some(a.words.clone()),
            Row::Custom { name: Some(name), unfolded: Some(_), .. } => Some(name.clone()),
            Row::UnfoldedOnly { name, .. } => Some(name.clone()),
            _ => None,
        });
        self.switch.iter().map(|(_, n)| n.clone()).chain(rows).collect()
    }

    /// Whether every row has a form for the header's row (rows of the
    /// caller's given one by [`Popover::custom_unfolded`]).
    pub fn can_unfold(&self) -> bool {
        (self.rows.iter().enumerate()).all(|(i, r)| {
            self.folded.contains(&i)
                || !matches!(r, Row::Custom { unfolded: None, .. } | Row::Raw { .. })
        })
    }

    fn rows_enabled(&self) -> bool {
        self.enabled
            && match &self.switch {
                Some((on, _)) => **on || !self.rows_follow_switch,
                None => true,
            }
    }

    /// The rows (by their place) that its arrow hangs where it is unfolded
    /// ([`Popover::unfolded_arrow`]): those shown only folded, but for one
    /// that a part on the row stands for by its name; no separator at
    /// either end or two together, no heading without a row under it.
    /// None where it has no arrow, or no such row.
    fn arrow_rows(&self) -> Vec<usize> {
        if self.arrow.is_none() {
            return Vec::new();
        }
        let shown = self.check_names();
        let taken: Vec<usize> = (self.folded.iter().copied())
            .filter(|&i| !self.unarrowed.contains(&i))
            .filter(|&i| self.rows[i].name().is_none_or(|n| !shown.iter().any(|s| s == n)))
            .collect();
        let mut kept: Vec<usize> = Vec::new();
        for (k, &i) in taken.iter().enumerate() {
            let next = taken[k + 1..].iter().map(|&j| &self.rows[j]);
            let keep = match &self.rows[i] {
                // (A separator between rows; a heading over one.)
                Row::Separator => {
                    kept.last().is_some_and(|&j| !matches!(self.rows[j], Row::Separator))
                        && next.clone().any(Row::is_control)
                }
                Row::Heading(_) => next
                    .take_while(|r| !matches!(r, Row::Separator | Row::Heading(_)))
                    .any(Row::is_control),
                _ => true,
            };
            if keep {
                kept.push(i);
            }
        }
        // (A separator left at the end where the rows after it went.)
        while kept.last().is_some_and(|&j| matches!(self.rows[j], Row::Separator)) {
            kept.pop();
        }
        if !kept.iter().any(|&i| self.rows[i].is_control()) {
            kept.clear();
        }
        kept
    }

    /// The arrow alone where it has no switch: the title's icon and a
    /// chevron, named as the popover.
    fn lone_arrow(&self, open: bool) -> KitButton {
        let icon = self.title.as_ref().and_then(|(i, _)| *i).unwrap_or(Icon::MoreHorizontal);
        let mut b = KitButton::new(Some(icon), self.name.as_str()).icon_only(true).opens(open);
        if let Some(tip) = self.arrow.as_deref() {
            b = b.tip(tip);
        }
        b.enabled(self.enabled)
    }

    /// The parts of its unfolded form, in order, each with its width; a
    /// separator only between parts.
    fn unfolded_parts(&self, ui: &Ui) -> Vec<Part> {
        let mut parts = Vec::new();
        let arrow = !self.arrow_rows().is_empty();
        let part = |kind, width| Part { kind, width, join: None };
        match (&self.switch, &self.title) {
            (Some((on, name)), Some((icon, _))) => {
                let b = switch_toggle(*icon, name, self.switch_words.as_deref(), **on);
                let mut width = b.enabled(self.enabled).width(ui);
                if arrow {
                    width += JOIN_SEAM + self.arrow_width();
                }
                parts.push(part(PartKind::Switch, width));
            }
            _ if arrow => parts.push(part(PartKind::Arrow, self.lone_arrow(false).width(ui))),
            _ => {}
        }
        let enabled = self.rows_enabled();
        let mut pending_sep = false;
        for (i, row) in self.rows.iter().enumerate() {
            if self.folded.contains(&i) {
                continue;
            }
            let width = match row {
                Row::Heading(_) => continue,
                Row::Separator => {
                    pending_sep = !parts.is_empty();
                    continue;
                }
                Row::Check(c) => c.toggle(enabled && c.enabled).width(ui),
                Row::Action(a) => a.button(enabled && a.enabled).width(ui),
                Row::Custom { unfolded: Some((w, _)), .. } => *w,
                Row::UnfoldedOnly { width, .. } => *width,
                Row::Custom { unfolded: None, .. } | Row::Raw { .. } => continue,
            };
            if pending_sep {
                parts.push(part(PartKind::Separator, crate::shell::VSEP_WIDTH));
                pending_sep = false;
            }
            let joins = self.join_unfolded
                && match row {
                    Row::Check(c) => c.icon_only(),
                    Row::UnfoldedOnly { joins, .. } => *joins,
                    _ => false,
                };
            let mut p = part(PartKind::Row(i), width);
            if joins {
                p.join = Some(JoinedAt::ALONE);
            }
            parts.push(p);
        }
        // (A joined group: a run of parts that join, its outer corners
        // round.)
        for k in 0..parts.len() {
            if parts[k].join.is_none() {
                continue;
            }
            let first = k == 0 || parts[k - 1].join.is_none();
            let last = parts.get(k + 1).is_none_or(|p| p.join.is_none());
            parts[k].join = Some(JoinedAt { first, last });
        }
        parts
    }

    /// Its unfolded form's width ([`Popover::show_unfolded`]).
    pub fn unfolded_width(&self, ui: &Ui) -> f32 {
        let parts = self.unfolded_parts(ui);
        let gaps: f32 = parts.iter().skip(1).map(Part::gap_before).sum();
        parts.iter().map(|p| p.width).sum::<f32>() + gaps
    }

    /// Lays out its unfolded form left to right in `ui`, its parts 4 px
    /// apart (a joined group's 1 px): [`Popover::unfolded_width`] wide.
    /// Its arrow ([`Popover::unfolded_arrow`]) hangs its rows by itself,
    /// open or shut as kept under `ui`'s id; an editor header opens it as
    /// it opens its popovers ([`Popover::show_unfolded_with_arrow`]).
    pub fn show_unfolded(self, ui: &mut Ui) -> PopoverOutput {
        let id = ui.scope_id().with(("mg-uikit-unfolded-arrow", &self.name));
        let ctx = ui.ctx().clone();
        let mut open = ctx.data(|d| d.get_temp(id)).unwrap_or(false);
        let (mut out, arrow) = self.show_unfolded_with_arrow(ui, open);
        match arrow {
            Some(UnfoldedArrow { response, popover }) => {
                if response.clicked() {
                    open = !open;
                    if open && opened_by_keyboard(&ctx) {
                        Self::focus_in(&ctx, id);
                    }
                }
                let frame = ctx.content_rect();
                let p = popover.show_hung(&ctx, id, response.rect, frame, &mut open);
                out.changed |= p.changed;
                out.clicked.extend(p.clicked);
            }
            None => open = false,
        }
        ctx.data_mut(|d| d.insert_temp(id, open));
        out
    }

    /// [`Popover::show_unfolded`], its arrow drawn `open` (or shut) and
    /// handed back with the popover of the rows that the row does not show
    /// (disabled where its switch, off, disables them), for the caller to
    /// open and hang: an editor header's own open popover, so that the
    /// keyboard, Escape and one popover open at a time are as its others.
    pub fn show_unfolded_with_arrow(
        self,
        ui: &mut Ui,
        open: bool,
    ) -> (PopoverOutput, Option<UnfoldedArrow<'a>>) {
        let parts = self.unfolded_parts(ui);
        let arrow_rows = self.arrow_rows();
        let has_arrow = !arrow_rows.is_empty();
        let arrow_width = self.arrow_width();
        let marked = self.marked;
        let lone_arrow = self.lone_arrow(open);
        let enabled = self.rows_enabled();
        let whole = self.enabled;
        let mut out = PopoverOutput::default();
        let start = ui.cursor().min;
        let Popover {
            name,
            title,
            switch,
            switch_words,
            switch_tip,
            arrow,
            rows,
            hang,
            min_width,
            ..
        } = self;
        let mut rows: Vec<Option<Row<'a>>> = rows.into_iter().map(Some).collect();
        let mut switch = switch;
        let icon = title.as_ref().and_then(|(i, _)| *i);
        let tip = arrow.unwrap_or_default();
        let mut arrow = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (k, part) in parts.iter().enumerate() {
                if k > 0 {
                    ui.add_space(part.gap_before());
                }
                match part.kind {
                    PartKind::Switch => {
                        let Some((on, switch_name)) = switch.take() else { continue };
                        let mut b = switch_toggle(
                            icon,
                            &switch_name,
                            switch_words.as_deref(),
                            *on && marked != Some(true),
                        )
                        .enabled(whole);
                        if let Some(tip) = &switch_tip {
                            b = b.tip(tip.as_str());
                        }
                        if has_arrow {
                            b = b.joined(true, false);
                        }
                        let r = ui.add(b);
                        if let Some(suspended) = marked
                            && *on
                        {
                            let t = ui.tokens();
                            let color = if suspended { t.text_3 } else { t.on_fill };
                            ui.painter().hline(
                                r.rect.shrink(5.0).x_range(),
                                r.rect.bottom() - 2.0,
                                egui::Stroke::new(1.5, color),
                            );
                            if suspended {
                                ui.ctx().accesskit_node_builder(r.id, |n| {
                                    n.set_toggled(egui::accesskit::Toggled::True)
                                });
                            }
                        }
                        out.parts.push((switch_name.clone(), r.rect));
                        if r.clicked() {
                            *on = !*on;
                            out.changed = true;
                        }
                        if has_arrow {
                            ui.add_space(JOIN_SEAM);
                            arrow = Some(arrow_button(ui, &name, &tip, open, whole, arrow_width));
                        }
                    }
                    PartKind::Arrow => arrow = Some(ui.add(lone_arrow.clone())),
                    PartKind::Separator => {
                        crate::shell::vsep(ui);
                    }
                    PartKind::Row(i) => match rows[i].take() {
                        Some(Row::Check(c)) => {
                            let mut b = c.toggle(enabled && c.enabled);
                            if let Some(at) = part.join {
                                b = at.on(b);
                            }
                            let r = ui.add(b);
                            out.parts.push((c.accessible_name().to_string(), r.rect));
                            if r.clicked() {
                                *c.value = !*c.value;
                                out.changed = true;
                            }
                        }
                        Some(Row::Action(a)) => {
                            if ui.add(a.button(enabled && a.enabled)).clicked() {
                                out.clicked.push(a.words);
                                out.changed = true;
                            }
                        }
                        Some(Row::Custom { unfolded: Some((width, add)), name, .. }) => {
                            let rect = part_ui(ui, width, enabled, |ui| add(ui));
                            if let Some(name) = name {
                                out.parts.push((name, rect));
                            }
                        }
                        Some(Row::UnfoldedOnly { width, add, name, .. }) => {
                            let at = part.join.unwrap_or(JoinedAt::ALONE);
                            let rect = part_ui(ui, width, enabled, |ui| add(ui, at));
                            out.parts.push((name, rect));
                        }
                        _ => {}
                    },
                }
            }
        });
        let end = ui.min_rect().right_bottom();
        out.rect = Some(Rect::from_min_max(start, end));
        let arrow = arrow.map(|response| {
            let mut popover = Popover::new(name).min_width(min_width).hang(hang).enabled(whole);
            popover.title = title;
            for i in arrow_rows {
                if let Some(row) = rows[i].take() {
                    popover.rows.push(if enabled { row } else { row.disabled() });
                }
            }
            UnfoldedArrow { response, popover }
        });
        (out, arrow)
    }

    /// Shown hung from `button` while open, opened and closed by its
    /// clicks (the open state kept under the button's id); [`Hang::Auto`]
    /// against the window's middle.
    pub fn show(self, ui: &mut Ui, button: &Response) -> PopoverOutput {
        let id = Self::id_of(button.id);
        let mut open = Self::is_open(ui.ctx(), button.id);
        if button.clicked() {
            open = !open;
            if open && opened_by_keyboard(ui.ctx()) {
                Self::focus_in(ui.ctx(), id);
            }
        }
        let frame = ui.ctx().content_rect();
        let out = self.show_hung(ui.ctx(), id, button.rect, frame, &mut open);
        ui.ctx().data_mut(|d| d.insert_temp(id, open));
        out
    }

    /// The id under which the popover of the button `button_id` keeps its
    /// state.
    pub fn id_of(button_id: Id) -> Id {
        button_id.with("mg-uikit-popover")
    }

    /// Whether the popover of the button `button_id` is open
    /// ([`Popover::show`]).
    pub fn is_open(ctx: &egui::Context, button_id: Id) -> bool {
        ctx.data(|d| d.get_temp(Self::id_of(button_id))).unwrap_or(false)
    }

    /// Whether a kit popover was open in this pass or the one before
    /// ([`Popover::show_hung`], [`Popover::show`]): the kit's popovers are
    /// not egui popups, so `egui::Popup::is_any_open` does not see them.
    /// What lets Escape or keys through to the window under a popup asks
    /// this too, so that an Escape that closes a popover cancels nothing
    /// else.
    pub fn any_open(ctx: &egui::Context) -> bool {
        let shown: Option<u64> = ctx.data(|d| d.get_temp(any_open_id()));
        shown.is_some_and(|pass| pass + 1 >= ctx.cumulative_pass_nr())
    }

    /// Shown hung from `anchor` (its button's rectangle) while `open`, as
    /// the layer `id`, [`Hang::Auto`] resolved against `frame`; `open` set
    /// false where a click outside it and `anchor`, Escape or an action
    /// row closes it.
    pub fn show_hung(
        self,
        ctx: &egui::Context,
        id: Id,
        anchor: Rect,
        frame: Rect,
        open: &mut bool,
    ) -> PopoverOutput {
        let shown_id = id.with("shown");
        if !*open {
            Self::forget(ctx, id);
            return PopoverOutput::default();
        }
        // (A popup of egui's open over it, a combo box's list opened from
        // a row, takes the click outside and Escape: as it was when this
        // frame began, before the rows ran.)
        let popup_over = egui::Popup::is_any_open(ctx);
        let first = !ctx.data(|d| d.get_temp::<bool>(shown_id)).unwrap_or(false);
        let focus_id = id.with("focus-in");
        let focus_in = ctx.data(|d| d.get_temp::<bool>(focus_id)).unwrap_or(false);
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| d.insert_temp(any_open_id(), pass));
        ctx.data_mut(|d| d.insert_temp(shown_id, true));
        let hang = self.hang.resolved(anchor, frame);
        let (pivot, pin) = hang.pin(anchor);
        // (No taller than the room under its button, or over it where it
        // hangs above, so that it never climbs over its button: what does
        // not fit scrolls.)
        let window = ctx.content_rect();
        let room = match hang {
            Hang::Above => pin.y - window.top(),
            _ => window.bottom() - pin.y,
        };
        let max_height = (room - POPOVER_GAP - 2.0).max(3.0 * metrics::MENU_ROW);
        let name = self.name.clone();
        let area = egui::Area::new(id)
            .kind(egui::UiKind::Popup)
            .order(egui::Order::Foreground)
            .pivot(pivot)
            .fixed_pos(pin)
            // (Kept inside the window: in a narrow one, a popover hung
            // below-right of a button near its left edge is moved right,
            // never flipped.)
            .constrain_to(window)
            .sizing_pass(first);
        let shown = area.show(ctx, |ui| {
            let frame = egui::Frame::menu(ui.style()).inner_margin(crate::menu::MENU_MARGIN);
            frame
                .show(ui, |ui| {
                    crate::icons::name_group(ui, &name);
                    let scroll = egui::ScrollArea::vertical()
                        .id_salt("mg-uikit-popover-scroll")
                        .max_height(max_height - 8.0);
                    scroll
                        .show(ui, |ui| {
                            let scope = ui.scope_builder(UiBuilder::new().closable(), |ui| {
                                self.body(ui, focus_in)
                            });
                            (scope.inner, scope.response.should_close())
                        })
                        .inner
                })
                .inner
        });
        if focus_in && !first {
            ctx.data_mut(|d| d.remove::<bool>(focus_id));
        }
        let (mut out, asked_to_close) = shown.inner;
        let rect = shown.response.rect;
        let outside = ctx.input(|i| {
            i.pointer.any_click()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !rect.contains(p) && !anchor.contains(p))
        });
        let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if (asked_to_close && !first) || (!popup_over && !first && (outside || escape)) {
            *open = false;
            Self::forget(ctx, id);
        }
        out.open = *open;
        out.rect = Some(rect);
        out
    }

    /// Forgets what the popover shown as the layer `id` kept while open
    /// (that it was shown, so that it is measured again when it opens
    /// next; a keyboard focus asked for): every way it closes calls it.
    pub fn forget(ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| {
            d.remove::<bool>(id.with("shown"));
            d.remove::<bool>(id.with("focus-in"));
        });
    }

    /// Has the popover shown as the layer `id` give the keyboard's focus
    /// to its first row that takes it when it is next shown (opened by
    /// the keyboard: Tab then goes on through its rows).
    pub fn focus_in(ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| d.insert_temp(id.with("focus-in"), true));
    }

    /// Drawn in place in `ui` (`.popover.static`: a catalog's), its frame
    /// and shadow as hung.
    pub fn show_in_place(self, ui: &mut Ui) -> PopoverOutput {
        let name = self.name.clone();
        let needed = self.needed_width(ui);
        let frame = egui::Frame::menu(ui.style()).inner_margin(crate::menu::MENU_MARGIN);
        let shown = frame.show(ui, |ui| {
            crate::icons::name_group(ui, &name);
            ui.set_max_width(needed);
            // (Its own closable scope: an action row closes the popover,
            // not a closable parent of the catalog's.)
            ui.scope_builder(UiBuilder::new().closable(), |ui| self.body(ui, false)).inner
        });
        let mut out = shown.inner;
        out.open = true;
        out.rect = Some(shown.response.rect);
        out
    }

    /// The popover's body: the title, then the rows, each the popover's
    /// width (its widest row, at least 220).
    fn body(self, ui: &mut Ui, focus_first: bool) -> PopoverOutput {
        let mut out = PopoverOutput::default();
        crate::theme::kit_sizes(ui.style_mut());
        // (Opened by the keyboard: the focus goes to its first row that
        // takes it, after its button, as Tab would go.)
        let mut focus_first = focus_first && !ui.is_sizing_pass();
        let needed = self.needed_width(ui);
        ui.set_min_width(needed);
        let width = if ui.is_sizing_pass() { needed } else { ui.available_width().max(needed) };
        ui.spacing_mut().item_spacing.y = 0.0;
        let enabled = self.rows_enabled();
        let whole_enabled = self.enabled;
        let Popover { title, title_note, switch, rows, .. } = self;
        let layout = egui::Layout::top_down(egui::Align::Min);
        ui.with_layout(layout, |ui| {
            if let Some((icon, words)) = &title {
                title_row(
                    ui,
                    width,
                    (*icon, words, title_note.as_deref()),
                    switch,
                    whole_enabled,
                    &mut focus_first,
                    &mut out,
                );
            }
            for row in rows {
                match row {
                    Row::Heading(words) => {
                        crate::menu::menu_heading(ui, words);
                    }
                    Row::Separator => {
                        crate::menu::menu_separator(ui);
                    }
                    Row::Check(c) => {
                        let r = check_row(ui, width, &c, enabled && c.enabled);
                        take_focus(&r, &mut focus_first);
                        if r.clicked() {
                            *c.value = !*c.value;
                            out.changed = true;
                        }
                    }
                    Row::Action(a) => {
                        let r = action_row(ui, width, &a, enabled && a.enabled);
                        take_focus(&r, &mut focus_first);
                        if r.clicked() {
                            out.clicked.push(a.words.clone());
                            out.changed = true;
                            ui.close();
                        }
                    }
                    Row::Raw { add, .. } => add(ui, width),
                    Row::UnfoldedOnly { .. } => {}
                    Row::Custom { add, .. } => {
                        let margin = Margin::symmetric(ROW_PADDING as i8, 1);
                        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                            ui.set_width(width - 2.0 * ROW_PADDING);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = ROW_GAP;
                                ui.set_min_height(metrics::CONTROL_HEIGHT);
                                if !enabled {
                                    ui.disable();
                                }
                                add(ui);
                            });
                        });
                    }
                }
            }
        });
        out
    }

    /// The width its title and rows need side by side (at least 220).
    fn needed_width(&self, ui: &Ui) -> f32 {
        let text = |s: &str| words_width(ui, s);
        let mut width = self.min_width;
        if let Some((icon, words)) = &self.title {
            let mut w = 2.0 * ROW_PADDING + text(words);
            if icon.is_some() {
                w += metrics::ICON + ROW_GAP;
            }
            if let Some(note) = &self.title_note {
                w += END_GAP + note_width(ui, note);
            }
            if self.switch.is_some() {
                w += END_GAP + SWITCH.x;
            }
            width = width.max(w);
        }
        for row in &self.rows {
            let w = match row {
                Row::Check(c) => {
                    let lead = if c.sub { SUB_INDENT } else { ROW_PADDING };
                    let icon = if c.icon.is_some() { metrics::ICON + ROW_GAP } else { 0.0 };
                    lead + BOX + ROW_GAP + icon + text(&c.words) + ROW_PADDING
                }
                Row::Action(a) => {
                    let lead = if a.sub { SUB_INDENT } else { ROW_PADDING };
                    let icon = if a.icon.is_some() { metrics::ICON + ROW_GAP } else { 0.0 };
                    let end = a.end.as_deref().map_or(0.0, |e| END_GAP + text(e));
                    lead + icon + text(&a.words) + end + ROW_PADDING
                }
                Row::Heading(h) => 2.0 * ROW_PADDING + text(h),
                Row::Raw { needed, .. } => *needed,
                _ => 0.0,
            };
            width = width.max(w);
        }
        width.ceil()
    }
}

/// Lays out a part of the caller's on a header's row: exactly `width`
/// wide and a control high, disabled where not `enabled`.
fn part_ui(ui: &mut Ui, width: f32, enabled: bool, add: impl FnOnce(&mut Ui)) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(width, metrics::CONTROL_HEIGHT), Sense::hover());
    let builder =
        UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center));
    ui.scope_builder(builder, |ui| {
        if !enabled {
            ui.disable();
        }
        add(ui)
    });
    rect
}

/// An arrow joined to the button before it (`.join`'s last segment,
/// [`ARROW_WIDTH`] wide): `raised`, `raised-hover` under the pointer or
/// while what it opens is `open`, the kit's chevron in `text-2`
/// (`text-off` disabled), its right corners round and its left square
/// (the button before it is drawn [`KitButton::joined`] as the first),
/// an `accent` ring while it has the keyboard's focus. A button named
/// `name`, what it opens, which says whether that is expanded; `tip` its
/// tooltip. An unfolded popover's ([`Popover::unfolded_arrow`]).
pub fn arrow_segment(ui: &mut Ui, name: &str, tip: &str, open: bool, enabled: bool) -> Response {
    arrow_button(ui, name, tip, open, enabled, ARROW_WIDTH)
}

fn arrow_button(
    ui: &mut Ui,
    name: &str,
    tip: &str,
    open: bool,
    enabled: bool,
    width: f32,
) -> Response {
    let t = ui.tokens();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(vec2(width, metrics::CONTROL_HEIGHT), sense);
    let enabled = enabled && ui.is_enabled();
    r.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    ui.ctx().accesskit_node_builder(r.id, |node| node.set_expanded(open));
    if ui.is_rect_visible(rect) {
        let fill = if enabled && (r.hovered() || open) { t.raised_hover } else { t.raised };
        let corners = egui::CornerRadius { nw: 0, sw: 0, ne: metrics::RADIUS, se: metrics::RADIUS };
        ui.painter().rect_filled(rect, corners, fill);
        if enabled && r.has_focus() {
            crate::icons::paint_focus_ring(ui.painter(), &t, rect, corners, false, 0.0);
        }
        let color = if enabled { t.text_2 } else { t.text_off };
        controls::paint_chevron(ui.painter(), rect.center(), 1.0, color);
    }
    if tip.is_empty() { r } else { r.on_hover_text(tip).on_disabled_hover_text(tip) }
}

/// Whether this pass's click was the keyboard's (Enter or Space on a
/// focused button), not the pointer's.
pub(crate) fn opened_by_keyboard(ctx: &egui::Context) -> bool {
    !ctx.input(|i| i.pointer.any_click())
}

/// The id under which the pass a kit popover was last shown open in is
/// kept ([`Popover::any_open`]).
fn any_open_id() -> Id {
    Id::unique("mg-uikit-popover-any-open")
}

/// The width of `words` in the body's font.
fn words_width(ui: &Ui, words: &str) -> f32 {
    let font = FontId::proportional(metrics::BODY_SIZE);
    ui.painter().layout_no_wrap(words.to_string(), font, Color32::WHITE).size().x
}

/// The width of a title's note (`.small`).
fn note_width(ui: &Ui, words: &str) -> f32 {
    let font = FontId::proportional(metrics::SMALL_SIZE);
    ui.painter().layout_no_wrap(words.to_string(), font, Color32::WHITE).size().x
}

/// Paints `words` at `x`, centered on `y`, in `color`; returns where they
/// end.
fn paint_words(painter: &egui::Painter, x: f32, y: f32, words: &str, color: Color32) -> f32 {
    let font = FontId::proportional(metrics::BODY_SIZE);
    let galley = painter.layout_no_wrap(words.to_string(), font, color);
    let width = galley.size().x;
    painter.galley(pos2(x, y - galley.size().y / 2.0), galley, color);
    x + width
}

/// The title row: its icon, its words, the switch at its right, a line
/// under it and 4 px under that.
fn title_row(
    ui: &mut Ui,
    width: f32,
    (icon, words, note): (Option<Icon>, &str, Option<&str>),
    switch: Option<(&mut bool, String)>,
    enabled: bool,
    focus_first: &mut bool,
    out: &mut PopoverOutput,
) {
    let t = ui.tokens();
    let (rect, _) = ui.allocate_exact_size(vec2(width, TITLE_HEIGHT), Sense::hover());
    let y = rect.center().y - 0.5;
    let mut x = rect.left() + ROW_PADDING;
    if let Some(icon) = icon {
        let square =
            Rect::from_min_size(pos2(x, y - metrics::ICON / 2.0), Vec2::splat(metrics::ICON));
        icon.paint(ui.painter(), square, t.text_2);
        x += metrics::ICON + ROW_GAP;
    }
    paint_words(ui.painter(), x, y, words, t.text);
    if let Some(note) = note.filter(|_| switch.is_none()) {
        let font = FontId::proportional(metrics::SMALL_SIZE);
        let at = pos2(rect.right() - ROW_PADDING, y);
        ui.painter().text(at, Align2::RIGHT_CENTER, note, font, t.text_3);
    }
    let line_y = rect.bottom() - 0.5;
    ui.painter().hline(rect.x_range(), line_y, Stroke::new(1.0, t.line_soft));
    if let Some((on, name)) = switch {
        let at = pos2(rect.right() - ROW_PADDING - SWITCH.x, y - SWITCH.y / 2.0);
        let switch_rect = Rect::from_min_size(at, SWITCH);
        let id = ui.scope_id().with(("mg-uikit-switch", &name));
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let response = ui.interact(switch_rect, id, sense);
        let enabled = enabled && ui.is_enabled();
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, *on, &name));
        // (A switch, as accesskit has the role: egui's widget types have
        // none, so the check box's role is replaced; its toggled state and
        // name stay.)
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::Switch);
        });
        take_focus(&response, focus_first);
        if response.clicked() {
            *on = !*on;
            out.changed = true;
        }
        let painter = controls::box_painter(ui, enabled);
        paint_switch_with(&painter, &ui.tokens(), switch_rect, *on, enabled, &response);
        let _ = response.on_hover_text(name.as_str());
    }
    ui.add_space(TITLE_MARGIN);
}

/// Paints a master switch (`.switch`) with `painter`: its track
/// `raised-hover`, or `accent-fill` while on, its 10 px knob 2 px in,
/// `text-2` at the left while off, `on-fill` at the right while on; an
/// `accent` ring while it has the keyboard's focus. Disabled
/// (`accent-fill-off` or `raised`, its knob `on-fill-off` or `text-off`)
/// where not `enabled`.
fn paint_switch_with(
    painter: &egui::Painter,
    t: &crate::tokens::Tokens,
    rect: Rect,
    on: bool,
    enabled: bool,
    response: &Response,
) {
    let track = match (on, enabled) {
        (true, true) => t.accent_fill,
        (true, false) => t.accent_fill_off,
        (false, true) => t.switch_off,
        (false, false) => t.raised,
    };
    painter.rect_filled(rect, rect.height() / 2.0, track);
    let r = 5.0;
    let cx = if on { rect.right() - 2.0 - r } else { rect.left() + 2.0 + r };
    let knob = match (on, enabled) {
        (true, true) => t.on_fill,
        (true, false) => t.on_fill_off,
        (false, true) => t.switch_knob,
        (false, false) => t.text_off,
    };
    painter.circle_filled(pos2(cx, rect.center().y), r, knob);
    if response.has_focus() {
        let ring = Stroke::new(1.0, t.accent);
        painter.rect_stroke(
            rect.expand(2.0),
            rect.height() / 2.0 + 2.0,
            ring,
            egui::StrokeKind::Inside,
        );
    }
}

/// The toggle a master switch is unfolded into: the title's icon alone
/// (an eye where it has none), or with `words` beside it; named as the
/// switch.
fn switch_toggle(icon: Option<Icon>, name: &str, words: Option<&str>, on: bool) -> KitButton {
    let icon = Some(icon.unwrap_or(Icon::Eye));
    match words {
        Some(words) => KitButton::new(icon, words).name(name).toggle(on),
        None => KitButton::new(icon, name).toggle(on).icon_only(true),
    }
}

/// Gives `response` the keyboard's focus where `first` asks for it (the
/// first row that takes it, in a popover opened by the keyboard).
fn take_focus(response: &Response, first: &mut bool) {
    if *first && response.sense.is_focusable() && response.enabled() {
        response.request_focus();
        *first = false;
    }
}

/// A row's rectangle across the popover, 24 px high, lit `hover-row`
/// under the pointer where enabled; and its response.
fn row(ui: &mut Ui, width: f32, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, metrics::MENU_ROW), sense);
    if enabled && (response.hovered() || response.has_focus()) {
        ui.painter().rect_filled(rect, 0.0, ui.tokens().hover_row);
    }
    response
}

fn check_row(ui: &mut Ui, width: f32, c: &PopCheck<'_>, enabled: bool) -> Response {
    let response = row(ui, width, enabled);
    let enabled = enabled && ui.is_enabled();
    response.widget_info(|| {
        WidgetInfo::selected(Role::CheckBox, enabled, *c.value, c.accessible_name())
    });
    let rect = response.rect;
    if ui.is_rect_visible(rect) {
        let t = ui.tokens();
        let y = rect.center().y;
        let mut x = rect.left() + if c.sub { SUB_INDENT } else { ROW_PADDING };
        let square = Rect::from_min_size(pos2(x, y - BOX / 2.0), Vec2::splat(BOX));
        let look = Look::of(ui, &response, *c.value, enabled);
        controls::paint_check_lit(ui, &t, square, look, false);
        x += BOX + ROW_GAP;
        let painter = controls::box_painter(ui, enabled);
        let text = if enabled { t.text } else { t.text_off };
        if let Some(icon) = c.icon {
            let sq =
                Rect::from_min_size(pos2(x, y - metrics::ICON / 2.0), Vec2::splat(metrics::ICON));
            icon.paint(&painter, sq, if enabled { t.text_2 } else { t.text_off });
            x += metrics::ICON + ROW_GAP;
        }
        paint_words(&painter, x, y, &c.words, text);
    }
    match &c.tip {
        Some(tip) => response.on_hover_text(tip).on_disabled_hover_text(tip),
        None => response,
    }
}

fn action_row(ui: &mut Ui, width: f32, a: &PopAction, enabled: bool) -> Response {
    let response = row(ui, width, enabled);
    let enabled = enabled && ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &a.words));
    let rect = response.rect;
    if ui.is_rect_visible(rect) {
        let t = ui.tokens();
        let painter = controls::box_painter(ui, enabled);
        let y = rect.center().y;
        let mut x = rect.left() + if a.sub { SUB_INDENT } else { ROW_PADDING };
        if let Some(icon) = a.icon {
            let sq =
                Rect::from_min_size(pos2(x, y - metrics::ICON / 2.0), Vec2::splat(metrics::ICON));
            icon.paint(&painter, sq, if enabled { t.text_2 } else { t.text_off });
            x += metrics::ICON + ROW_GAP;
        }
        paint_words(&painter, x, y, &a.words, if enabled { t.text } else { t.text_off });
        if let Some(end) = &a.end {
            let w = words_width(ui, end);
            let ex = rect.right() - ROW_PADDING - w;
            paint_words(&painter, ex, y, end, if enabled { t.text_3 } else { t.text_off });
        }
    }
    match &a.tip {
        Some(tip) => response.on_hover_text(tip).on_disabled_hover_text(tip),
        None => response,
    }
}

/// A row of a popover or More that stands for another control, drawn as
/// an action row (`.pop-row`): an icon, words, lit under the pointer
/// (the editor header's buttons moved into More). Its response.
pub(crate) fn plain_row(
    ui: &mut Ui,
    width: f32,
    icon: Option<Icon>,
    words: &str,
    enabled: bool,
) -> Response {
    action_row(ui, width, &PopAction { icon, ..PopAction::new(words) }, enabled)
}

/// A check row standing for a toggle (the editor header's toggles moved
/// into More). Its response; clicked, the caller flips `on`.
pub(crate) fn plain_check(
    ui: &mut Ui,
    width: f32,
    on: &mut bool,
    icon: Option<Icon>,
    words: &str,
    enabled: bool,
) -> Response {
    let words = words.to_string();
    let check = PopCheck { icon, ..PopCheck::new(on, words) };
    check_row(ui, width, &check, enabled)
}

/// The width a plain row ([`plain_row`], [`plain_check`]) of `words`
/// needs.
pub(crate) fn plain_width(ui: &Ui, icon: Option<Icon>, words: &str, check: bool) -> f32 {
    let icon = if icon.is_some() { metrics::ICON + ROW_GAP } else { 0.0 };
    let check = if check { BOX + ROW_GAP } else { 0.0 };
    2.0 * ROW_PADDING + check + icon + words_width(ui, words)
}
