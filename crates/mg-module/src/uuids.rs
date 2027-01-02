//! Saved object identities. The game reads an area's UUID on its GIT,
//! not its ARE. The module's Mod_UUID is a separate NWSync identifier.

use mg_core::ResType;
use mg_gff::{GffPath, Step, Struct};
use mg_rules::ObjectKind;

use crate::instances::{Held, walk_held};

/// The spelling accepted on load by NWN:EE. The game also accepts UUIDs
/// from versions other than v4. Uppercase hex, braces and omitted dashes
/// all make it discard the field.
pub fn valid(value: &[u8]) -> bool {
    value.len() == 36
        && value.iter().enumerate().all(|(i, &c)| match i {
            8 | 13 | 18 | 23 => c == b'-',
            _ => matches!(c, b'0'..=b'9' | b'a'..=b'f'),
        })
}

/// The objects with a UUID field in a GIT, blueprint or individual
/// placed object. Visit only engine object slots, never arbitrary structs
/// such as variable values, comments or plugin data.
pub fn paths(t: ResType, root: &Struct) -> Vec<GffPath> {
    let mut out = Vec::new();
    let mut record = |at: &Held, object: &Struct| {
        if object.contains("UUID") {
            out.push(GffPath(at.iter().map(|&(l, i)| Step::Item(l.into(), i)).collect()));
        }
    };
    let mut at = Held::new();
    if t == ResType::GIT {
        record(&at, root);
        for kind in ObjectKind::ALL {
            if kind == ObjectKind::Sound {
                continue;
            }
            let list = kind.list();
            for (i, placed) in root.list(list).unwrap_or_default().iter().enumerate() {
                at.push((list, i));
                record(&at, placed);
                walk_held(placed, list, &mut at, 0, &mut record);
                at.pop();
            }
        }
    } else if let Some(kind) = ObjectKind::from_restype(t)
        && kind != ObjectKind::Sound
    {
        record(&at, root);
        walk_held(root, kind.list(), &mut at, 0, &mut record);
    }
    out
}

/// A new copy cannot share the source's identity. Leave the game free
/// to assign one if requested. Return whether any field changed.
pub fn unassign(t: ResType, root: &mut Struct) -> bool {
    let paths = paths(t, root);
    for at in &paths {
        at.get_mut(root).expect("removing a field keeps object paths").remove("UUID");
    }
    !paths.is_empty()
}
