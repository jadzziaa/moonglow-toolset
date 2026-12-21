//! Answers are per provider and editor target. A pending request owns its
//! cancellation ticket. Dropping a row, even before its index is reused,
//! makes every reply to its old tickets ineligible.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use mg_core::ResRef;
use mg_image::mtr::{MaterialValue, Param};

use super::worker::Ticket;
use super::{JobKey, Providers, Target};
use crate::plugins::PreviewStatus;

const SLOTS: usize = 4096;
/// Reserve space for keys and bookkeeping even for an empty answer.
const SLOT_BYTES: usize = 512;
const DATA: usize = (32 << 20) - SLOTS * SLOT_BYTES;

pub(super) struct Output {
    pub result: Result<Vec<MaterialValue>, String>,
    pub tables: Vec<ResRef>,
}

impl Output {
    fn size(&self) -> usize {
        let data = match &self.result {
            Err(e) => e.capacity(),
            Ok(values) => {
                let mut size = values.capacity() * size_of::<MaterialValue>();
                for value in values {
                    size +=
                        value.name.capacity() + value.material.as_ref().map_or(0, String::capacity);
                    if let Param::Float(v) = &value.value {
                        size += v.capacity() * size_of::<f32>();
                    }
                }
                size
            }
        };
        data + self.tables.capacity() * size_of::<ResRef>()
    }
}

pub(super) enum State {
    Wanted,
    Running(Ticket),
    Done(Output),
    /// Kept at the ordinary look until at least this many bytes are free.
    Deferred(usize),
}

#[derive(Default)]
pub(super) struct Row {
    pub selected: bool,
    /// A plugin ID has one provider. Its rows stay in return order.
    layers: BTreeMap<Arc<str>, State>,
    /// Zero is the ordinary look, even for a successful empty array.
    pub stamp: u64,
}

impl Row {
    fn contributing(&self) -> impl Iterator<Item = (&str, &[MaterialValue])> {
        self.layers.iter().filter_map(|(id, state)| match state {
            State::Done(Output { result: Ok(values), .. }) if !values.is_empty() => {
                Some((id.as_ref(), values.as_slice()))
            }
            _ => None,
        })
    }

    fn changed(&mut self, version: u64) {
        self.stamp = if self.contributing().next().is_none() { 0 } else { version };
    }

    pub(super) fn append(&self, preview: &mut mg_preview::Preview) {
        for (_, values) in self.contributing() {
            mg_preview::append_material_values(preview, values);
        }
    }

    pub(super) fn ids(&self) -> impl Iterator<Item = &str> {
        self.contributing().map(|(id, _)| id)
    }
}

#[derive(Default)]
pub(super) struct Cache {
    pub rows: HashMap<Target, Row>,
    pub version: u64,
    pub wanted: VecDeque<JobKey>,
    overflow: BTreeMap<Arc<str>, usize>,
    bytes: usize,
}

impl Cache {
    pub(super) fn clear(&mut self) {
        let version = self.version.wrapping_add(1);
        *self = Self { version, ..Default::default() };
    }

    pub(super) fn state(&mut self, key: &JobKey) -> Option<&mut State> {
        self.rows.get_mut(&key.target)?.layers.get_mut(&key.plugin)
    }

    pub(super) fn running(&self) -> Vec<JobKey> {
        self.rows
            .iter()
            .flat_map(|(target, row)| {
                row.layers.iter().filter(|(_, state)| matches!(state, State::Running(_))).map(
                    move |(plugin, _)| JobKey { target: target.clone(), plugin: plugin.clone() },
                )
            })
            .collect()
    }

    /// Replace only the providers a change affected. An ongoing read of
    /// an edited table is checked on receipt, when its reads are known.
    pub(super) fn invalidate(
        &mut self,
        changes: &HashSet<Arc<str>>,
        retry: &[String],
        tables: &HashSet<ResRef>,
    ) {
        self.version = self.version.wrapping_add(1);
        for row in self.rows.values_mut() {
            let had = row.layers.len();
            row.layers.retain(|id, state| {
                if changes.contains(id) {
                    return false;
                }
                match state {
                    State::Done(out) => {
                        !(out.tables.iter().any(|t| tables.contains(t))
                            || out.result.is_err() && retry.iter().any(|p| p == id.as_ref()))
                    }
                    State::Deferred(_) => tables.is_empty(),
                    _ => true,
                }
            });
            if row.layers.len() != had {
                row.changed(self.version);
            }
        }
    }

    /// Candidates arrive in priority order. Pin admitted targets, including
    /// empty answers, instead of evicting one visible object for the next
    /// on every redraw. Rebuild only when the set of targets might change.
    pub(super) fn plan(
        &mut self,
        providers: &Providers,
        targets: impl Iterator<Item = (Target, bool)>,
    ) {
        let mut old = std::mem::take(&mut self.rows);
        self.version = self.version.wrapping_add(1);
        self.wanted.clear();
        self.overflow.clear();
        self.bytes = 0;
        let mut slots = 0;
        for (target, selected) in targets {
            if self.rows.contains_key(&target) {
                continue;
            }
            let mut row =
                old.remove(&target).filter(|r| r.selected == selected).unwrap_or_default();
            row.selected = selected;
            let mut kept = BTreeMap::new();
            for (id, provider) in providers {
                if !provider.supports(target.kind()) {
                    continue;
                }
                if slots == SLOTS {
                    *self.overflow.entry(id.clone()).or_default() += 1;
                    continue;
                }
                slots += 1;
                let state = row.layers.remove(id).unwrap_or(State::Wanted);
                if let State::Done(out) = &state {
                    self.bytes += out.size();
                }
                if matches!(state, State::Wanted) {
                    self.wanted.push_back(JobKey { target: target.clone(), plugin: id.clone() });
                }
                kept.insert(id.clone(), state);
            }
            if kept.is_empty() {
                continue;
            }
            let removed = !row.layers.is_empty();
            row.layers = kept;
            if removed {
                row.changed(self.version);
            }
            self.rows.insert(target, row);
        }
        let mut room = DATA.saturating_sub(self.bytes);
        for (target, row) in &mut self.rows {
            for (plugin, state) in &mut row.layers {
                if let State::Deferred(cost) = state
                    && *cost <= room
                {
                    room -= *cost;
                    *state = State::Wanted;
                    self.wanted
                        .push_back(JobKey { target: target.clone(), plugin: plugin.clone() });
                }
            }
        }
    }

    pub(super) fn complete(&mut self, key: &JobKey, output: Output) {
        let row = self.rows.get_mut(&key.target).expect("a current target");
        let state = row.layers.get_mut(&key.plugin).expect("its provider");
        let size = output.size();
        if self.bytes + size > DATA {
            *state = State::Deferred(size);
            return;
        }
        self.bytes += size;
        *state = State::Done(output);
        self.version = self.version.wrapping_add(1);
        row.changed(self.version);
    }

    pub(super) fn bytes(&self) -> usize {
        self.bytes + self.rows.values().map(|r| r.layers.len() * SLOT_BYTES).sum::<usize>()
    }

    pub(super) fn full(&self) -> bool {
        !self.overflow.is_empty()
    }

    pub(super) fn report(&self, status: &mut BTreeMap<String, PreviewStatus>) {
        for (id, count) in &self.overflow {
            if let Some(s) = status.get_mut(id.as_ref()) {
                s.deferred += count;
            }
        }
        for row in self.rows.values() {
            for (id, layer) in &row.layers {
                let Some(s) = status.get_mut(id.as_ref()) else { continue };
                match layer {
                    State::Wanted | State::Running(_) => s.pending += 1,
                    State::Done(out) => match &out.result {
                        Ok(v) => s.contributing += usize::from(!v.is_empty()),
                        Err(error) => {
                            s.failed += 1;
                            if s.error.is_none() {
                                s.error = Some(error.clone());
                            }
                        }
                    },
                    State::Deferred(_) => s.deferred += 1,
                }
            }
        }
    }
}
