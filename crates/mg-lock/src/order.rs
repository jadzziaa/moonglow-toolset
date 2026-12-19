//! The order of the machine's locks (`docs/locks.md`): the quiet lock,
//! the display, TDoD's rules, plugin and library locks, then a GPU slot.
//! Nobody upgrades a lock, and nobody waits for an earlier lock while
//! holding a later one: two runs doing so could each wait for the other.
//!
//! A lock is known by its name. A lock file of a name not in [`ORDER`]
//! says where it goes (`--after RANK`: just after that one); its path never
//! decides its place.

use std::cell::Cell;

thread_local! {
    /// Whether the calling thread's test holds a place on the GPU (set by
    /// mg-testkit-gpu's hold, which owns the places).
    static GPU: Cell<bool> = const { Cell::new(false) };
}

/// Says whether the calling thread holds a place on the GPU now: the GPU
/// hold calls it as it takes and gives back its places.
pub fn note_gpu(held: bool) {
    GPU.with(|g| g.set(held));
}

/// Whether the calling thread holds a place on the GPU ([`note_gpu`]): the
/// display is never taken while it does.
pub fn gpu_held() -> bool {
    GPU.with(Cell::get)
}

/// The named locks, first to last (TDoD's order for its own three).
pub const ORDER: [&str; 6] = ["quiet", "display", "rules", "plugin", "library", "gpu"];

/// A named lock's place: its index in [`ORDER`], times ten.
fn known(name: &str) -> Option<u32> {
    ORDER.iter().position(|n| *n == name).map(|i| (i as u32 + 1) * 10)
}

/// The place of lock `name`: its own where [`ORDER`] names it, else just
/// after `after` (which [`ORDER`] must name). A name of its own with
/// `after`, a name not in the order without it, and a name that can't be
/// told apart in `MOONGLOW_LOCKS_HELD` are refused.
pub fn rank(name: &str, after: Option<&str>) -> Result<u32, String> {
    if name.is_empty() || name.contains([',', '@']) || name.contains(char::is_whitespace) {
        return Err(format!("{name:?} can't name a lock: no commas, @ or spaces"));
    }
    if name.ends_with("-alone") {
        return Err(format!("{name:?} can't name a lock: -alone says a lock is held alone"));
    }
    match (known(name), after) {
        (Some(_), Some(_)) => Err(format!(
            "{name} has its place in the order already ({}): no --after",
            order_words()
        )),
        (Some(r), None) => Ok(r),
        (None, Some(a)) => known(a)
            .map(|r| r + 5)
            .ok_or_else(|| format!("--after {a}: not a lock of the order ({})", order_words())),
        (None, None) => Err(format!(
            "say where {name} goes in the order of the machine's locks: --after one of {}",
            order_words()
        )),
    }
}

fn order_words() -> String {
    ORDER.join(", ")
}

/// How lock `name` of place `rank` is named in `MOONGLOW_LOCKS_HELD`: a
/// lock of [`ORDER`] by its name alone (what the scripts and TDoD's tools
/// read: `quiet`, `display`), any other with its place, `name@rank`, so a
/// child's check knows where it goes.
pub fn entry(name: &str, rank: u32) -> String {
    if known(name).is_some() { name.to_string() } else { format!("{name}@{rank}") }
}

/// The name and place of an entry of `MOONGLOW_LOCKS_HELD` (not an
/// `-alone` one): a lock of [`ORDER`], or `name@rank`; `None` for a name
/// it doesn't place.
fn placed(entry: &str) -> Option<(&str, u32)> {
    match entry.split_once('@') {
        Some((name, rank)) => rank.parse().ok().map(|r| (name, r)),
        None => known(entry).map(|r| (entry, r)),
    }
}

/// The locks `MOONGLOW_LOCKS_HELD` names: what an ancestor holds.
pub fn held_by_ancestors() -> Vec<String> {
    std::env::var("MOONGLOW_LOCKS_HELD").map(|v| parse_held(&v)).unwrap_or_default()
}

/// The locks a `MOONGLOW_LOCKS_HELD` list names, its entries trimmed and
/// the empty ones passed over: the one reading of the list.
pub fn parse_held(list: &str) -> Vec<String> {
    list.split(',').map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

/// What to do about a lock, given what is held.
#[derive(Debug, PartialEq, Eq)]
pub enum Taking {
    /// Take it.
    Take,
    /// An ancestor holds it as asked (or alone): take nothing.
    Held,
}

/// Whether lock `name` of place `rank` may be taken, alone or shared, under
/// the locks `held` names ([`held_by_ancestors`]): [`Taking::Held`] where
/// an ancestor holds it so; refused where an ancestor shares it and it is
/// asked for alone (nobody upgrades), and where a lock of a later place is
/// held. A lock is named there as [`entry`] gives; a name held without a
/// place (not in [`ORDER`], no `@rank`) is passed over. The display and each GPU
/// slot are only ever held alone.
pub fn check(name: &str, rank: u32, alone: bool, held: &[String]) -> Result<Taking, String> {
    let has = |n: &str| held.iter().any(|h| h == n);
    let me = entry(name, rank);
    if has(&me) {
        if alone && !matches!(name, "display" | "gpu") && !has(&format!("{me}-alone")) {
            return Err(if name == "quiet" {
                crate::quiet::NOT_ALONE.to_string()
            } else {
                format!(
                    "an ancestor shares {name} (MOONGLOW_LOCKS_HELD has {name}, not \
                     {name}-alone), and nobody upgrades a lock: put `hold {name}` outside it; \
                     nothing was run"
                )
            });
        }
        return Ok(Taking::Held);
    }
    for h in held.iter().filter(|h| !h.ends_with("-alone")) {
        let Some((other, at)) = placed(h) else { continue };
        if other == name {
            return Err(format!(
                "an ancestor holds {name} at another place in the order ({h}, not {me}): \
                 one lock has one place; nothing was run"
            ));
        }
        if at > rank {
            return Err(format!(
                "{name} comes before {h} in the order of the machine's locks ({}), and an \
                 ancestor holds {h}: take {name} outside it; nothing was run",
                order_words()
            ));
        }
    }
    Ok(Taking::Take)
}

/// `held` with `taken` put first (each once): what a holder tells what it
/// starts, in `MOONGLOW_LOCKS_HELD`.
pub fn told(taken: &[&str], held: &[String]) -> String {
    let mut out: Vec<String> = taken.iter().map(|t| t.to_string()).collect();
    for h in held {
        if !out.contains(h) {
            out.push(h.clone());
        }
    }
    out.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(list: &str) -> Vec<String> {
        list.split(',').filter(|s| !s.is_empty()).map(String::from).collect()
    }

    #[test]
    fn the_places_are_tdods_order() {
        let r = |n| rank(n, None).unwrap();
        assert!(r("quiet") < r("display") && r("display") < r("rules"));
        assert!(r("rules") < r("plugin") && r("plugin") < r("library") && r("library") < r("gpu"));
        let ours = rank("ours", Some("plugin")).unwrap();
        assert!(r("plugin") < ours && ours < r("library"));
    }

    #[test]
    fn an_unknown_name_needs_after_and_a_known_one_takes_none() {
        let why = rank("ours", None).unwrap_err();
        assert!(why.starts_with("say where ours goes"), "{why}");
        assert!(rank("ours", Some("nowhere")).unwrap_err().starts_with("--after nowhere"));
        assert!(rank("library", Some("quiet")).unwrap_err().contains("no --after"));
        assert!(rank("a,b", None).is_err() && rank("a b", None).is_err());
        assert!(rank("library-alone", None).is_err());
    }

    #[test]
    fn a_later_lock_held_refuses_an_earlier_one() {
        let library = rank("library", None).unwrap();
        let display = rank("display", None).unwrap();
        // The display, then the library: as TDoD takes them.
        assert_eq!(check("library", library, false, &held("display,quiet")), Ok(Taking::Take));
        let why = check("display", display, true, &held("library,quiet")).unwrap_err();
        assert!(why.starts_with("display comes before library"), "{why}");
        let gpu = held("gpu");
        assert!(check("rules", rank("rules", None).unwrap(), false, &gpu).is_err());
        // Names the order doesn't know are passed over.
        assert_eq!(check("display", display, true, &held("theirs")), Ok(Taking::Take));
        // The display is held alone, said as `display` alone.
        assert_eq!(check("display", display, true, &held("quiet,display")), Ok(Taking::Held));
    }

    /// A lock placed with --after is told with its place, so a child
    /// holds to the order under it: `rules` is refused under a held
    /// `ours` after plugin, and `ours` at another place too. The order's
    /// own names stay as they are, for the readers that look for them.
    #[test]
    fn a_lock_placed_after_another_is_told_with_its_place() {
        let ours = rank("ours", Some("plugin")).unwrap();
        assert_eq!(entry("ours", ours), "ours@45");
        assert_eq!(entry("display", 20), "display");
        let under = held("ours@45,quiet");
        let why = check("rules", rank("rules", None).unwrap(), false, &under).unwrap_err();
        assert!(why.starts_with("rules comes before ours@45"), "{why}");
        assert_eq!(
            check("library", rank("library", None).unwrap(), false, &under),
            Ok(Taking::Take)
        );
        assert_eq!(check("ours", ours, false, &under), Ok(Taking::Held));
        let elsewhere = rank("ours", Some("library")).unwrap();
        let why = check("ours", elsewhere, false, &under).unwrap_err();
        assert!(why.starts_with("an ancestor holds ours at another place"), "{why}");
        assert!(rank("a@1", Some("plugin")).is_err());
    }

    #[test]
    fn a_share_is_never_upgraded_and_an_ancestors_hold_is_not_taken_again() {
        let library = rank("library", None).unwrap();
        let why = check("library", library, true, &held("library")).unwrap_err();
        assert!(why.starts_with("an ancestor shares library"), "{why}");
        let quiet = check("quiet", 10, true, &held("quiet")).unwrap_err();
        assert_eq!(quiet, crate::quiet::NOT_ALONE);
        assert_eq!(
            check("library", library, true, &held("library,library-alone")),
            Ok(Taking::Held)
        );
        assert_eq!(check("library", library, false, &held("library")), Ok(Taking::Held));
        assert_eq!(
            told(&["library", "library-alone"], &held("quiet,library")),
            "library,library-alone,quiet"
        );
    }
}
