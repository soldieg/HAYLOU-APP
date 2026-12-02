use ls16_boot_lab_h008d::{self as lab,R,N,SaveStatus,Trace,Record};
use serde_json::{json,Value};
use std::{fs::{File,OpenOptions},io::{Read,Write},path::Path};
fn ensure(ok:bool,s:&str)->R<()>{if ok{Ok(())}else{Err(s.into())}}
fn trace(r:&[Record],f:&[usize],prefix:usize,save:SaveStatus)->R<Trace>{
 let t=lab::simulate(r,&lab::inputs(f,save)?,prefix)?;lab::assert_expected(r,f,prefix,&t)?;Ok(t)
}
fn report()->R<Value>{
 let r=lab::evidence()?;let inv=lab::validate(&r)?;
 let all=(0..N).collect::<Vec<_>>();
 let pass=trace(&r,&[],N,SaveStatus::Zero)?;let fail=trace(&r,&all,N,SaveStatus::Zero)?;
 lab::compare_rev75(&pass,&fail)?;
 let mut single=Vec::new();let mut pair_count=0;let mut pair_tail_max=0;let mut pair_distinct_max=0;
 for i in 0..N{
  let t=trace(&r,&[i],N,SaveStatus::Zero)?;
  single.push(json!({"record":i,"totals":t.totals}));
  for j in i+1..N{
   let t=trace(&r,&[i,j],N,SaveStatus::Zero)?;
   pair_count+=1;pair_tail_max=pair_tail_max.max(t.totals.unmodeled_tail_argument_bytes);pair_distinct_max=pair_distinct_max.max(t.totals.distinct_unmodeled_tail_positions);
  }
 }
 let mut tail_patterns=Vec::new();let keys=[12,13,16,30,31];
 for m in 0..32{
  let f=keys.into_iter().enumerate().filter_map(|(i,k)|(m&(1<<i)!=0).then_some(k)).collect::<Vec<_>>();
  let t=trace(&r,&f,N,SaveStatus::Zero)?;tail_patterns.push(json!({"nonzero_read_records":f,"totals":t.totals}));
 }
 let mut prefix_cases=Vec::new();
 for n in 0..=N{
  let t=trace(&r,&all,n,SaveStatus::Zero)?;
  prefix_cases.push(json!({"prefix":n,"local_loop_complete":t.local_loop_complete,"totals":t.totals}));
 }
 let mut return_checks=0;
 for i in 0..N{
  let mut inputs=lab::inputs(&all,SaveStatus::Zero)?;inputs[i].save=SaveStatus::Nonzero;
  let v=lab::simulate(&r,&inputs,N)?;lab::assert_expected(&r,&all,N,&v)?;
  ensure(v.totals==fail.totals&&v.local_loop_complete==fail.local_loop_complete,"save return changed modeled local branching")?;
  for (j,s) in v.steps.iter().enumerate(){
   let mut expected=fail.steps[j].clone();if j==i{expected.save_return_mock=Some(SaveStatus::Nonzero);}
   ensure(*s==expected,"unexpected step difference")?;
  }
  return_checks+=1;
 }
 let all_nonzero=trace(&r,&all,N,SaveStatus::Nonzero)?;
 ensure(all_nonzero.totals==fail.totals,"all save returns changed modeled branch")?;
 ensure(pair_count==861&&return_checks==42,"matrix count mismatch")?;
 Ok(json!({
  "schema":"ls16-boot-lab-h008d-v1",
  "scope":"Symbolic local FTL control flow only; not ARM execution, physical storage access, persistence, boot success or recovery.",
  "source":"Frozen REV75 fixture and result, checked against embedded SHA256",
  "inventory":inv,
  "rev75_aggregate_parity":true,
  "all_zero_read_returns":pass,
  "all_nonzero_read_returns":fail,
  "single_nonzero_cases":single,
  "pair_matrix":{"cases":pair_count,"max_tail_argument_bytes":pair_tail_max,"max_distinct_tail_positions":pair_distinct_max},
  "five_unequal_record_patterns":tail_patterns,
  "artificial_prefix_stops":prefix_cases,
  "save_return_independence":{"individual_mock_changes":return_checks,"all_nonzero_mock_returns":true,"scope":"only local loop increment/branch"},
  "case_executions":2+N+pair_count+32+(N+1)+return_checks+1,
  "actual_device_operations":0
 }))
}
fn bytes(v:&Value)->R<Vec<u8>>{serde_json::to_vec_pretty(v).map_err(|e|e.to_string())}
fn save(path:&Path,b:&[u8])->R<()>{
 let mut f=OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|e.to_string())?;
 f.write_all(b).and_then(|_|f.sync_all()).map_err(|e|e.to_string())
}
fn read_bounded(path:&Path)->R<Vec<u8>>{
 let f=File::open(path).map_err(|e|e.to_string())?;
 let mut b=Vec::new();f.take(1048577).read_to_end(&mut b).map_err(|e|e.to_string())?;
 ensure(b.len()<=1048576,"report exceeds cap")?;Ok(b)
}
fn parse_fail(s:&str)->R<Vec<usize>>{
 match s{
  "none"=>Ok(vec![]),"all"=>Ok((0..N).collect()),
  s if s.len()<=200=>s.split(',').map(|v|v.parse().map_err(|_|"invalid record list".into())).collect(),
  _=>Err("record list too long".into())
 }
}
fn cli()->R<()>{
 let a=std::env::args().skip(1).collect::<Vec<_>>();
 match a.as_slice(){
  [f,p] if f=="--report"=>{let v=report()?;save(Path::new(p),&bytes(&v)?)?;println!("BOOT_LAB_OK: {} case executions; 42 records, 6 dependencies; zero device operations",v["case_executions"]);Ok(())}
  [f,p] if f=="--verify-report"=>{ensure(read_bounded(Path::new(p))?==bytes(&report()?)?,"report differs from recomputed matrix")?;println!("BOOT_LAB_REPORT_VERIFIED: byte identical");Ok(())}
  [f,ids,prefix,ret] if f=="--scenario"=>{
   let failed=parse_fail(ids)?;let prefix=prefix.parse::<usize>().map_err(|_|"invalid prefix")?;
   let save=match ret.as_str(){"zero"=>SaveStatus::Zero,"nonzero"=>SaveStatus::Nonzero,_=>return Err("save return must be zero or nonzero".into())};
   let t=trace(&lab::evidence()?,&failed,prefix,save)?;
   println!("{}",serde_json::to_string_pretty(&t).map_err(|e|e.to_string())?);Ok(())
  }
  _=>Err("Usage: --report NEW_JSON | --verify-report JSON | --scenario none|all|INDEX,INDEX PREFIX zero|nonzero (offline only)".into())
 }
}
fn main(){if let Err(e)=cli(){eprintln!("ERROR: {e}");std::process::exit(1)}}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn report_matrix(){let r=report().unwrap();assert_eq!(r["case_executions"],1023);assert_eq!(r["pair_matrix"]["cases"],861);assert_eq!(r["actual_device_operations"],0);}
 #[test]fn deterministic_report(){assert_eq!(bytes(&report().unwrap()).unwrap(),bytes(&report().unwrap()).unwrap());}
 #[test]fn list_inputs(){assert_eq!(parse_fail("12,13").unwrap(),[12,13]);assert_eq!(parse_fail("all").unwrap().len(),42);assert!(parse_fail("x").is_err());}
}
