//! Read-only material values for one blueprint or placed object (API 0.18).

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use mg_core::{Codepage, ResRef};
use mg_gff::{Struct, Value};
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::Settings;

/// The time allowed from loading the entry through reading the result.
pub const PREVIEW_BUDGET: Duration = Duration::from_millis(50);
/// Bytes for a preview's data outside the Luau machine.
pub const PREVIEW_LIMIT: usize = 8 << 20;

/// Resolve a 2DA in load order. The host can track reads, including misses.
pub type PreviewTable = Rc<dyn Fn(ResRef) -> Result<Option<Arc<[u8]>>, String>>;

/// A snapshot of the object being drawn. No workspace or object handles.
#[derive(Clone)]
pub struct PreviewInput {
    pub kind: ObjectKind,
    /// A blueprint, or the area's GIT for a placed object.
    pub resource: ResKey,
    /// Absent for a blueprint.
    pub area: Option<ResRef>,
    pub selected: bool,
    pub fields: Arc<Struct>,
    pub settings: Settings,
    pub codepage: Codepage,
    pub table: PreviewTable,
}

impl std::fmt::Debug for PreviewInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreviewInput")
            .field("kind", &self.kind)
            .field("resource", &self.resource)
            .field("area", &self.area)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

/// Estimate the size of a snapshot before cloning it. Stop at the preview
/// budget or 64 levels of child structs, returning None in either case.
pub fn preview_field_bytes(fields: &Struct) -> Option<usize> {
    fn visit(s: &Struct, left: &mut usize, depth: usize) -> Option<()> {
        if depth > 64 {
            return None;
        }
        *left = left.checked_sub(size_of::<Struct>() + size_of_val(s.fields.as_slice()))?;
        for field in &s.fields {
            match &field.value {
                Value::String(b) | Value::ResRef(b) | Value::Void(b) => {
                    *left = left.checked_sub(b.len())?;
                }
                Value::LocString(s) => {
                    *left = left.checked_sub(size_of_val(s.strings.as_slice()))?;
                    for (_, b) in &s.strings {
                        *left = left.checked_sub(b.len())?;
                    }
                }
                Value::Struct(child) => visit(child, left, depth + 1)?,
                Value::List(list) => {
                    for child in list {
                        visit(child, left, depth + 1)?;
                    }
                }
                _ => {}
            }
        }
        Some(())
    }
    let mut left = PREVIEW_LIMIT;
    visit(fields, &mut left, 0)?;
    Some(PREVIEW_LIMIT - left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_estimate_stops_before_cloning_oversize_or_deep_inputs() {
        let mut fields = Struct::default();
        fields.set("Bytes", Value::Void(Vec::new()));
        let overhead = preview_field_bytes(&fields).unwrap();
        fields.set("Bytes", Value::Void(vec![0; PREVIEW_LIMIT - overhead]));
        assert_eq!(preview_field_bytes(&fields), Some(PREVIEW_LIMIT));
        let mut root = Struct::default();
        root.set("Children", Value::List(vec![fields]));
        assert_eq!(preview_field_bytes(&root), None);

        let mut nested = Struct::default();
        for i in 0..65 {
            let mut parent = Struct::new(i);
            parent.set("Child", Value::Struct(nested));
            nested = parent;
            assert_eq!(preview_field_bytes(&nested).is_some(), i < 64);
        }
    }
}
