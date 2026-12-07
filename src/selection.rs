//! Bulk marking only touches the current filtered record IDs.
use std::collections::BTreeSet;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum State{Disabled,None,Partial,All}
#[derive(Clone,Copy,Debug)]pub enum Action{Mark,Unmark,Invert}
pub fn state(marked:&BTreeSet<usize>,visible:&[usize])->State{if visible.is_empty(){return State::Disabled}let count=visible.iter().filter(|&&i|marked.contains(&i)).count();if count==0{State::None}else if count==visible.len(){State::All}else{State::Partial}}
pub fn apply(marked:&mut BTreeSet<usize>,visible:&[usize],action:Action){for &id in visible{match action{Action::Mark=>{marked.insert(id);},Action::Unmark=>{marked.remove(&id);},Action::Invert=>{if !marked.remove(&id){marked.insert(id);}}}}}
#[cfg(test)]mod tests{use super::*;#[test]fn filtered(){let mut m=BTreeSet::from([3,9]);let v=[1,3,5];assert_eq!(state(&m,&v),State::Partial);apply(&mut m,&v,Action::Mark);assert_eq!(state(&m,&v),State::All);assert!(m.contains(&9));apply(&mut m,&v,Action::Unmark);assert_eq!(m,BTreeSet::from([9]));assert_eq!(state(&m,&v),State::None);apply(&mut m,&v,Action::Invert);assert_eq!(m,BTreeSet::from([1,3,5,9]));assert_eq!(state(&m,&[]),State::Disabled);}}
