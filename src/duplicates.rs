//! Exact, read-only duplicate detection over current values, not XML bytes.
use crate::{Row, Xml};
use std::collections::{HashMap, HashSet, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Criteria {
    /// None compares all data columns; Some contains selected column names.
    pub columns: Option<Vec<String>>,
    pub visible_only: bool,
}
#[derive(Default, Debug)]
pub struct Results {
    pub groups: Vec<Vec<usize>>,
    pub membership: HashMap<usize, usize>,
}
impl Results {
    pub fn involved(&self) -> usize { self.membership.len() }
    pub fn excess(&self) -> usize { self.involved() - self.groups.len() }
    /// Mark visible excess by the active key, retaining the earliest visible row in logical document order.
    pub fn criteria_excess(&self, visible: &[usize]) -> BTreeSet<usize> {
        let visible: BTreeSet<_> = visible.iter().copied().collect();
        self.groups.iter().flat_map(|group| group.iter().copied().filter(|i| visible.contains(i)).skip(1)).collect()
    }
    /// Only mark groups whose entire content agrees, and retain one visible row.
    pub fn safe_excess(&self, xml: &Xml, visible: &[usize]) -> BTreeSet<usize> {
        let visible: BTreeSet<_> = visible.iter().copied().collect();
        let mut marked = BTreeSet::new();
        for group in &self.groups {
            let first = &xml.rows[group[0]];
            if !group.iter().all(|&i| same_row(first, &xml.rows[i])) { continue; }
            marked.extend(group.iter().copied().filter(|i| visible.contains(i)).skip(1));
        }
        marked
    }
}
fn same_row(a: &Row, b: &Row) -> bool {
    a.cells.len() == b.cells.len() && a.cells.iter().zip(b.cells.iter()).all(|((ak,av),(bk,bv))| ak == bk && av.value == bv.value)
}
/// Borrow values: missing attributes remain distinct from empty strings.
/// HashMap uses exact key equality even if internal hashes collide.
pub fn find(xml: &Xml, criteria: &Criteria, base_visible: &[usize]) -> Results {
    let columns = criteria.columns.as_deref().unwrap_or(&xml.columns);
    if columns.is_empty() { return Results::default(); }
    let mut map: HashMap<Vec<Option<&str>>, Vec<usize>> = HashMap::new();
    let scope: HashSet<usize> = if criteria.visible_only { base_visible.iter().copied().collect() } else { HashSet::new() };
    // Always iterate logical order, independent of grid sort or stable IDs.
    let candidates = xml.active_ids().filter(|i| !criteria.visible_only || scope.contains(i));
    for i in candidates {
        let Some(row) = xml.rows.get(i) else { continue; };
        if row.removed { continue; }
        let key = columns.iter().map(|k| row.cells.get(k).map(|c| c.value.as_str())).collect();
        map.entry(key).or_default().push(i);
    }
    let mut groups: Vec<_> = map.into_values().filter(|g| g.len()>1).collect();
    if groups.len()>1 {
        let mut ranks=vec![0usize;xml.rows.len()];
        for (pos,&id) in xml.order.iter().enumerate(){ranks[id]=pos;}
        groups.sort_unstable_by_key(|g|ranks[g[0]]);
    }
    let membership = groups.iter().enumerate().flat_map(|(g,ids)| ids.iter().map(move |&i|(i,g))).collect();
    Results { groups, membership }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample()->Xml { Xml::parse("<DATAPACKET><ROWDATA><ROW A='001' B='x'/><ROW A='001' B='y'/><ROW A='001' B='x'/><ROW A='002'/><ROW A='002' B=''/><ROW A='002'/></ROWDATA></DATAPACKET>".into()).unwrap() }
    #[test] fn simple_composite_all_and_missing() {
        let x=sample(); let ids=[0,1,2,3,4,5];
        let simple=Criteria{columns:Some(vec!["A".into()]),visible_only:false};
        let r=find(&x,&simple,&ids); assert_eq!(r.groups,vec![vec![0,1,2],vec![3,4,5]]);assert_eq!(r.excess(),4);assert!(r.safe_excess(&x,&ids).is_empty());
        let full=Criteria{columns:None,visible_only:false};let r=find(&x,&full,&ids);assert_eq!(r.groups,vec![vec![0,2],vec![3,5]]);assert_eq!(r.safe_excess(&x,&ids),[2,5].into_iter().collect());
        let composite=Criteria{columns:Some(vec!["A".into(),"B".into()]),visible_only:false};assert_eq!(find(&x,&composite,&ids).groups,r.groups);
        assert!(!x.dirty());
    }
    #[test] fn scope_changes_and_safe_visible_survivor(){
        let mut x=sample();let mut c=Criteria{columns:None,visible_only:true};
        assert_eq!(find(&x,&c,&[0,1,3]).involved(),0);c.visible_only=false;
        let r=find(&x,&c,&[2,5]);assert!(r.safe_excess(&x,&[2,5]).is_empty());
        x.rows[2].cells.get_mut("B").unwrap().value="z".into();x.rows[5].removed=true;
        assert_eq!(find(&x,&c,&[]).involved(),0);x.discard_changes();assert_eq!(find(&x,&c,&[]).involved(),4);
    }
    #[test] fn criteria_excess_mixed_groups_and_hidden_survivors(){
        let x=sample();let c=Criteria{columns:Some(vec!["A".into()]),visible_only:false};
        let r=find(&x,&c,&[]);
        assert_eq!(r.criteria_excess(&[0,1,2,3,4,5]),[1,2,4,5].into_iter().collect());
        assert_eq!(r.criteria_excess(&[5,2,1,4]),[2,5].into_iter().collect());
        assert!(r.criteria_excess(&[2,5]).is_empty());
        assert!(r.criteria_excess(&[]).is_empty());
        assert!(r.safe_excess(&x,&[0,1,2,3,4,5]).is_empty());
        assert!(!x.dirty());
    }
    #[test] fn no_normalization_or_concatenation(){
        let x=Xml::parse("<DATAPACKET><ROWDATA><ROW A='ab' B='c'/><ROW A='a' B='bc'/><ROW A='AB' B='c'/><ROW A='ab ' B='c'/></ROWDATA></DATAPACKET>".into()).unwrap();
        assert_eq!(find(&x,&Criteria{columns:None,visible_only:false},&[]).involved(),0);
    }
}
