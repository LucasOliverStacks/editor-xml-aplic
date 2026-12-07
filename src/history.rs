//! Undo/redo of committed XML mutations. Row indices remain stable until save/reload.
use crate::Xml;
use std::collections::VecDeque;
const MAX_OPS: usize = 1000;
const MAX_BYTES: usize = 16 * 1024 * 1024;
#[derive(Debug)]
pub enum Action {
    Cell { row: usize, key: String, before: String, after: String },
    Delete { rows: Vec<usize> },
    Insert { row: usize },
}
impl Action {
    fn bytes(&self) -> usize {
        std::mem::size_of::<Self>().saturating_add(match self {
            Self::Cell { key, before, after, .. } => key.capacity().saturating_add(before.capacity()).saturating_add(after.capacity()),
            Self::Delete { rows } => rows.capacity().saturating_mul(std::mem::size_of::<usize>()),
            Self::Insert { .. } => 0, // payload belongs to the live document; only the ID is stored in history
        })
    }
    pub fn apply(&self, xml: &mut Xml, redo: bool) -> Option<(usize, usize)> {
        match self {
            Self::Cell { row, key, before, after } => {
                let col = xml.columns.iter().position(|k| k == key)? + 2;
                let cell = xml.rows.get_mut(*row)?.cells.get_mut(key)?;
                cell.value.clone_from(if redo { after } else { before });
                Some((*row, col))
            }
            Self::Insert { row } => {
                let r = xml.rows.get_mut(*row)?;
                r.removed = !redo;
                Some((*row, 2))
            }
            Self::Delete { rows } => {
                for &row in rows { if let Some(r) = xml.rows.get_mut(row) { r.removed = redo; } }
                rows.first().map(|&r| (r, 2))
            }
        }
    }
}
#[derive(Default)]
pub struct History { undo: VecDeque<Action>, redo: Vec<Action>, bytes: usize }
impl History {
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }
    /// Return abandoned insertion IDs so their inactive payload can be released.
    pub fn push(&mut self, action: Action) -> Vec<usize> {
        let mut abandoned = Vec::new();
        for a in self.redo.drain(..) { self.bytes -= a.bytes(); if let Action::Insert { row } = a { abandoned.push(row); } }
        let cost = action.bytes();
        // An untracked mutation must break the history chain.
        if cost > MAX_BYTES {
            // The history chain is broken. Deleted new rows in discarded actions
            // can no longer be recovered; the document may release their payloads.
            for a in &self.undo { if let Action::Delete { rows } = a { abandoned.extend(rows.iter().copied()); } }
            if let Action::Delete { rows } = &action { abandoned.extend(rows.iter().copied()); }
            self.clear(); return abandoned;
        }
        while self.undo.len() >= MAX_OPS || self.bytes > MAX_BYTES - cost {
            if let Some(a) = self.undo.pop_front() {
                self.bytes -= a.bytes();
                if let Action::Delete { rows } = a { abandoned.extend(rows); }
            } else { break; }
        }
        self.bytes += cost;
        self.undo.push_back(action);
        abandoned
    }
    pub fn step(&mut self, xml: &mut Xml, redo: bool) -> Option<(usize, usize)> {
        let action = if redo { self.redo.pop()? } else { self.undo.pop_back()? };
        let target = action.apply(xml, redo);
        if redo { self.undo.push_back(action); } else { self.redo.push(action); }
        target
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn xml() -> Xml { Xml::parse("<DATAPACKET><ROWDATA><ROW A=\"1\"/><ROW A=\"2\"/></ROWDATA></DATAPACKET>".into()).unwrap() }
    fn edit(before: &str, after: &str) -> Action { Action::Cell { row: 0, key: "A".into(), before: before.into(), after: after.into() } }
    #[test] fn edits_and_group_delete_roundtrip() {
        let mut x = xml(); let mut h = History::default();
        let a = edit("1", "3"); a.apply(&mut x, true); h.push(a);
        let a = Action::Delete { rows: vec![0,1] }; a.apply(&mut x,true); h.push(a);
        h.step(&mut x,false); assert!(!x.rows[0].removed && !x.rows[1].removed);
        h.step(&mut x,false); assert!(!x.dirty());
        h.step(&mut x,true); assert_eq!(x.rows[0].cells["A"].value,"3");
        h.step(&mut x,true); assert!(x.rows[0].removed && x.rows[1].removed);
    }
    #[test] fn new_edit_clears_redo_and_limit() {
        let mut x=xml(); let mut h=History::default();
        h.push(edit("1","2")); h.step(&mut x,false); h.push(edit("1","4")); assert!(!h.can_redo());
        for _ in 0..MAX_OPS { h.push(edit("1","2")); }
        assert_eq!(h.undo.len(),MAX_OPS); assert!(h.bytes<=MAX_BYTES);
        h.clear(); assert!(!h.can_undo()&&!h.can_redo());
    }
}
