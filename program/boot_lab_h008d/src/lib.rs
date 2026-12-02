//! Symbolic local FTL loop only. No ARM execution, ROM implementation,
//! physical addresses, actual payload bytes, storage backend or device I/O.
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};
pub type R<T>=Result<T,String>;
pub const N:usize=42;
const SPAN:usize=1540;
const CSV:&str=include_str!("../evidence/records.csv");
const MAP:&str=include_str!("../evidence/map.json");
const REV75:&str=include_str!("../evidence/rev75_result.json");
fn check(ok:bool,s:&str)->R<()>{if ok{Ok(())}else{Err(s.into())}}
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize)]
pub struct Record{pub index:usize,pub relative:usize,pub read_copy:usize,pub fallback_save:usize}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct Dependency{pub from:usize,pub later_owner:usize,pub argument_bytes:usize}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct Inventory{pub records:usize,pub read_copy_bytes:usize,pub fallback_save_argument_bytes:usize,pub unequal_sizes:usize,pub tail_argument_bytes:usize,pub distinct_tail_positions:usize,pub dependencies:Vec<Dependency>}
pub fn parse_records(csv:&str)->R<Vec<Record>>{
 let mut lines=csv.lines();check(lines.next()==Some("record,relative_buffer_offset,read_copy_bytes,fallback_save_argument_bytes"),"unexpected CSV header")?;
 let mut out=Vec::new();
 for line in lines{
  check(out.len()<N,"record cap exceeded")?;
  let v=line.trim().split(',').map(|s|s.parse::<usize>().map_err(|_|"invalid number".to_owned())).collect::<R<Vec<_>>>()?;
  check(v.len()==4&&v[0]==out.len(),"invalid record shape/order")?;
  out.push(Record{index:v[0],relative:v[1],read_copy:v[2],fallback_save:v[3]});
 }
 validate(&out)?;Ok(out)
}
fn owner_map(rows:&[Record])->R<BTreeMap<usize,usize>>{
 check(rows.len()==N,"expected 42 records")?;
 let mut owners=BTreeMap::new();
 for(i,r)in rows.iter().enumerate(){
  check(r.index==i&&r.relative%4==0&&r.read_copy>0&&r.read_copy%4==0&&r.fallback_save%4==0&&r.read_copy<=r.fallback_save,"invalid order or size")?;
  let end=r.relative.checked_add(r.fallback_save).ok_or("span overflow")?;
  check(end<=SPAN,"relative span exceeds fixture boundary")?;
  for pos in r.relative..r.relative+r.read_copy{check(owners.insert(pos,i).is_none(),"read span overlap")?;}
 }
 for r in rows{
  for pos in r.relative+r.read_copy..r.relative+r.fallback_save{
   check(owners.get(&pos).is_some_and(|&i|i>r.index),"tail does not belong to a later read span")?;
  }
 }
 Ok(owners)
}
pub fn validate(rows:&[Record])->R<Inventory>{
 let owners=owner_map(rows)?;
 let mut tail=BTreeSet::new();let mut deps=BTreeMap::<(usize,usize),usize>::new();
 for r in rows{
  for pos in r.relative+r.read_copy..r.relative+r.fallback_save{
   tail.insert(pos);*deps.entry((r.index,owners[&pos])).or_default()+=1;
  }
 }
 let a=rows.iter().map(|r|r.read_copy).sum::<usize>();let c=rows.iter().map(|r|r.fallback_save).sum::<usize>();
 Ok(Inventory{records:N,read_copy_bytes:a,fallback_save_argument_bytes:c,unequal_sizes:rows.iter().filter(|r|r.read_copy!=r.fallback_save).count(),tail_argument_bytes:c-a,distinct_tail_positions:tail.len(),dependencies:deps.into_iter().map(|((from,later_owner),argument_bytes)|Dependency{from,later_owner,argument_bytes}).collect()})
}
pub fn evidence()->R<Vec<Record>>{
 for(b,h)in [(CSV,"f7bd6f792640e17d197a575fa9a9d3353121427d1832111cc44c3a7609196eba"),(MAP,"50da830d12880afa9c11659caaa4b7f4e515b571d41cd56e6838939da875dc8b"),(REV75,"19867f323afef179c4ecb48cb6517653f3ae051b5e85fca404c1739003731ab1")]{
  check(digest(b.as_bytes())==h,"embedded evidence digest mismatch")?;
 }
 let rows=parse_records(CSV)?;let i=validate(&rows)?;
 let m:Value=serde_json::from_str(MAP).map_err(|e|e.to_string())?;
 check(m["firmware_sha256"]=="30c94c2172c9e63a7c8b0dcf4c6f1fc3d2025e2cf128c450a10dc7637bd2da1c","B45 reference mismatch")?;
 for(k,n)in [("record_count",i.records),("read_copy_bytes",i.read_copy_bytes),("fallback_save_argument_bytes",i.fallback_save_argument_bytes),("unequal_sizes",i.unequal_sizes),("equal_sizes",N-i.unequal_sizes),("extra_bytes",i.tail_argument_bytes),("extra_bytes_in_later_records",i.tail_argument_bytes),("overlapping_tail_pairs",i.dependencies.len())]{
  check(m[k].as_u64()==Some(n as u64),"REV75 aggregate mismatch")?;
 }
 let mut expected=Vec::new();
 for r in m["tail_dependencies"].as_array().ok_or("missing REV75 dependencies")?{
  let from=r["record"].as_u64().ok_or("bad source")? as usize;
  check(from<N&&r["read_copy_bytes"].as_u64()==Some(rows[from].read_copy as u64)&&r["fallback_save_argument_bytes"].as_u64()==Some(rows[from].fallback_save as u64),"REV75 dependency size mismatch")?;
  for(k,v)in r["later_record_byte_counts"].as_object().ok_or("missing later owners")?{
   expected.push(Dependency{from,later_owner:k.parse().map_err(|_|"bad later owner")?,argument_bytes:v.as_u64().ok_or("bad count")? as usize});
  }
 }
 expected.sort_by_key(|d|(d.from,d.later_owner));
 check(expected==i.dependencies&&i.distinct_tail_positions==40,"REV75 dependency mismatch")?;
 check(m["local_selected_instructions"].as_array().is_some_and(|a|a.len()==27),"instruction evidence count mismatch")?;
 Ok(rows)
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize)]pub enum ReadStatus{Zero,Nonzero}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize)]pub enum SaveStatus{Zero,Nonzero}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize)]pub struct MockInput{pub read:ReadStatus,pub save:SaveStatus}
impl Default for MockInput{fn default()->Self{Self{read:ReadStatus::Zero,save:SaveStatus::Zero}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]enum Candidate{Read(usize),Default(usize)}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct Step{
 pub index:usize,pub read_return:ReadStatus,pub read_argument_bytes:usize,
 pub fallback_copy_argument_bytes:usize,pub fallback_save_argument_bytes:usize,
 pub save_return_mock:Option<SaveStatus>,pub tail_unmodeled_bytes:usize,pub tail_dependencies:Vec<Dependency>
}
#[derive(Debug,Default,Clone,PartialEq,Eq,Serialize)]
pub struct Totals{
 pub visited:usize,pub read_calls:usize,pub fallback_copy_calls:usize,pub fallback_save_calls:usize,
 pub copy_argument_bytes:usize,pub save_argument_bytes:usize,pub unmodeled_tail_argument_bytes:usize,
 pub distinct_unmodeled_tail_positions:usize,pub tail_dependency_pairs:usize,
 pub read_candidate_positions:usize,pub default_candidate_positions:usize,pub not_visited_positions:usize
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct Trace{pub scope:&'static str,pub prefix:usize,pub local_loop_complete:bool,pub totals:Totals,pub steps:Vec<Step>}
/// Prefix is an artificial stop between records, not a power-loss or recovery model.
/// Nonzero read branches to copy+save; save return is observed but ignored locally.
/// Labels represent argument spans under a mock, not actual memory or flash contents.
pub fn simulate(rows:&[Record],input:&[MockInput],prefix:usize)->R<Trace>{
 let own=owner_map(rows)?;
 check(input.len()==N&&prefix<=N,"invalid mock statuses or prefix")?;
 let mut origin=BTreeMap::new();let mut distinct=BTreeSet::new();let mut totals=Totals::default();let mut steps=Vec::new();
 for(r,s)in rows.iter().zip(input).take(prefix){
  let fallback=s.read==ReadStatus::Nonzero;
  let candidate=if fallback{Candidate::Default(r.index)}else{Candidate::Read(r.index)};
  for pos in r.relative..r.relative+r.read_copy{origin.insert(pos,candidate);}
  let mut step=Step{index:r.index,read_return:s.read,read_argument_bytes:r.read_copy,fallback_copy_argument_bytes:0,fallback_save_argument_bytes:0,save_return_mock:None,tail_unmodeled_bytes:0,tail_dependencies:Vec::new()};
  totals.visited+=1;totals.read_calls+=1;
  if fallback{
   totals.fallback_copy_calls+=1;totals.fallback_save_calls+=1;totals.copy_argument_bytes+=r.read_copy;totals.save_argument_bytes+=r.fallback_save;
   step.fallback_copy_argument_bytes=r.read_copy;step.fallback_save_argument_bytes=r.fallback_save;step.save_return_mock=Some(s.save);
   let mut deps=BTreeMap::<usize,usize>::new();
   for pos in r.relative+r.read_copy..r.relative+r.fallback_save{
    if !origin.contains_key(&pos){step.tail_unmodeled_bytes+=1;distinct.insert(pos);}
    *deps.entry(own[&pos]).or_default()+=1;
   }
   step.tail_dependencies=deps.into_iter().map(|(later_owner,argument_bytes)|Dependency{from:r.index,later_owner,argument_bytes}).collect();
   totals.unmodeled_tail_argument_bytes+=step.tail_unmodeled_bytes;totals.tail_dependency_pairs+=step.tail_dependencies.len();
  }
  steps.push(step);
 }
 totals.distinct_unmodeled_tail_positions=distinct.len();
 totals.read_candidate_positions=origin.values().filter(|x|matches!(x,Candidate::Read(_))).count();
 totals.default_candidate_positions=origin.values().filter(|x|matches!(x,Candidate::Default(_))).count();
 totals.not_visited_positions=own.len()-origin.len();
 Ok(Trace{scope:"symbolic local loop; no real firmware execution, RAM, flash, or persistence",prefix,local_loop_complete:prefix==N,totals,steps})
}
pub fn inputs(failed:&[usize],save:SaveStatus)->R<Vec<MockInput>>{
 let mut v=vec![MockInput{read:ReadStatus::Zero,save};N];let mut seen=BTreeSet::new();
 for &i in failed{check(i<N&&seen.insert(i),"invalid or duplicate mock record")?;v[i].read=ReadStatus::Nonzero;}
 Ok(v)
}
pub fn compare_rev75(pass:&Trace,fail:&Trace)->R<()>{
 let r:Value=serde_json::from_str(REV75).map_err(|e|e.to_string())?;
 for(k,n)in[("records",N),("all_success_read_calls",pass.totals.read_calls),("all_success_fallback_calls",pass.totals.fallback_copy_calls),("all_failure_fallback_calls",fail.totals.fallback_copy_calls),("all_failure_copy_argument_bytes",fail.totals.copy_argument_bytes),("all_failure_save_argument_bytes",fail.totals.save_argument_bytes),("all_failure_unmodeled_tail_bytes",fail.totals.unmodeled_tail_argument_bytes),("all_failure_later_owner_tail_bytes",fail.totals.unmodeled_tail_argument_bytes),("all_failure_tail_pairs",fail.totals.tail_dependency_pairs),("single_failure_cases",N),("actual_device_operations",0)]{
  check(r[k].as_u64()==Some(n as u64),"REV75 baseline result mismatch")?;
 }
 Ok(())
}
pub fn assert_expected(rows:&[Record],failed:&[usize],prefix:usize,t:&Trace)->R<()>{
 let selected=rows.iter().take(prefix).filter(|r|failed.contains(&r.index)).collect::<Vec<_>>();
 let a=selected.iter().map(|r|r.read_copy).sum::<usize>();let c=selected.iter().map(|r|r.fallback_save).sum::<usize>();
 let visited=rows.iter().take(prefix).map(|r|r.read_copy).sum::<usize>();
 let tail=selected.iter().flat_map(|r|r.relative+r.read_copy..r.relative+r.fallback_save).collect::<BTreeSet<_>>().len();
 let inv=validate(rows)?;
 let pairs=inv.dependencies.iter().filter(|d|d.from<prefix&&failed.contains(&d.from)).count();
 let expected=Totals{visited:prefix,read_calls:prefix,fallback_copy_calls:selected.len(),fallback_save_calls:selected.len(),copy_argument_bytes:a,save_argument_bytes:c,unmodeled_tail_argument_bytes:c-a,distinct_unmodeled_tail_positions:tail,tail_dependency_pairs:pairs,read_candidate_positions:visited-a,default_candidate_positions:a,not_visited_positions:inv.read_copy_bytes-visited};
 check(t.totals==expected&&t.local_loop_complete==(prefix==N)&&t.steps.len()==prefix,"independent totals mismatch")?;
 for (r,s) in rows.iter().zip(&t.steps){
  check(s.index==r.index&&s.read_argument_bytes==r.read_copy&&s.save_return_mock.is_some()==failed.contains(&r.index),"step order or branch mismatch")?;
 }
 Ok(())
}
#[cfg(test)]mod tests{
 use super::*;
 fn rows()->Vec<Record>{evidence().unwrap()}
 fn sim(f:&[usize],prefix:usize)->Trace{let rows=rows();let t=simulate(&rows,&inputs(f,SaveStatus::Zero).unwrap(),prefix).unwrap();assert_expected(&rows,f,prefix,&t).unwrap();t}
 #[test]fn evidence_and_inventory(){let i=validate(&rows()).unwrap();assert_eq!((i.records,i.read_copy_bytes,i.fallback_save_argument_bytes,i.unequal_sizes,i.distinct_tail_positions,i.dependencies.len()),(42,1532,1576,5,40,6));}
 #[test]fn prior_results(){compare_rev75(&sim(&[],N),&sim(&(0..N).collect::<Vec<_>>(),N)).unwrap();}
 #[test]fn no_fallback(){let t=sim(&[],N);assert_eq!(t.totals.read_candidate_positions,1532);assert_eq!(t.totals.fallback_save_calls,0);}
 #[test]fn all_fallback(){let t=sim(&(0..N).collect::<Vec<_>>(),N);assert_eq!(t.totals.unmodeled_tail_argument_bytes,44);assert_eq!(t.totals.distinct_unmodeled_tail_positions,40);}
 #[test]fn all_single_failures(){for i in 0..N{sim(&[i],N);}}
 #[test]fn all_two_failures(){let r=rows();for i in 0..N{for j in i+1..N{let f=[i,j];let t=simulate(&r,&inputs(&f,SaveStatus::Zero).unwrap(),N).unwrap();assert_expected(&r,&f,N,&t).unwrap();}}}
 #[test]fn all_tail_patterns(){let r=rows();let keys=[12,13,16,30,31];for m in 0..32{let f=keys.into_iter().enumerate().filter_map(|(i,k)|(m&(1<<i)!=0).then_some(k)).collect::<Vec<_>>();let t=simulate(&r,&inputs(&f,SaveStatus::Zero).unwrap(),N).unwrap();assert_expected(&r,&f,N,&t).unwrap();}}
 #[test]fn all_prefixes(){for n in 0..=N{let t=sim(&(0..N).collect::<Vec<_>>(),n);assert_eq!(t.local_loop_complete,n==N);}}
 #[test]fn save_return_not_branch(){let r=rows();let f=(0..N).collect::<Vec<_>>();let a=simulate(&r,&inputs(&f,SaveStatus::Zero).unwrap(),N).unwrap();let b=simulate(&r,&inputs(&f,SaveStatus::Nonzero).unwrap(),N).unwrap();assert_eq!(a.totals,b.totals);assert_eq!(a.steps.iter().map(|s|s.index).collect::<Vec<_>>(),b.steps.iter().map(|s|s.index).collect::<Vec<_>>());assert_ne!(a,b);}
 #[test]fn partial_prefix_does_not_execute_next(){let t=sim(&[12,13],13);assert_eq!(t.steps.last().unwrap().index,12);assert_eq!(t.totals.fallback_save_calls,1);assert!(!t.local_loop_complete);}
 #[test]fn repeated_tail_count(){let t=sim(&[30,31],N);assert_eq!(t.totals.unmodeled_tail_argument_bytes,16);assert_eq!(t.totals.distinct_unmodeled_tail_positions,12);assert_eq!(t.totals.tail_dependency_pairs,3);}
 #[test]fn bad_count_and_order(){let mut r=rows();r.pop();assert!(validate(&r).is_err());let mut r=rows();r.swap(1,2);assert!(validate(&r).is_err());}
 #[test]fn bad_size_and_alignment(){let mut r=rows();r[0].read_copy=0;assert!(validate(&r).is_err());let mut r=rows();r[0].relative+=1;assert!(validate(&r).is_err());}
 #[test]fn overlap_denied(){let mut r=rows();r[1].relative=r[0].relative;assert!(validate(&r).is_err());}
 #[test]fn tail_to_earlier_denied(){let mut r=rows();r[1].fallback_save=1044;assert!(validate(&r).is_err());}
 #[test]fn bound_and_overflow(){let mut r=rows();r[0].relative=usize::MAX-3;assert!(validate(&r).is_err());let mut r=rows();r[0].fallback_save=65532;assert!(validate(&r).is_err());}
 #[test]fn bad_inputs(){assert!(inputs(&[42],SaveStatus::Zero).is_err());assert!(inputs(&[1,1],SaveStatus::Zero).is_err());assert!(simulate(&rows(),&[],N).is_err());assert!(simulate(&rows(),&inputs(&[],SaveStatus::Zero).unwrap(),43).is_err());}
 #[test]fn bad_csv(){assert!(parse_records("garbage").is_err());assert!(parse_records("record,relative_buffer_offset,read_copy_bytes,fallback_save_argument_bytes\n0,4,4,4").is_err());}
}
