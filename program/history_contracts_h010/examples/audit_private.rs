//! Local QA bridge: stdin only; never emits payloads, count values or timestamps.
use ls16_history_contracts_h010::*;
use ls16_protocol_core_v1::{unhex,HexPolicy};
use std::io::{self,Read};
fn audit(input:&str)->Result<usize,()>{
 let mut passed=0;
 for line in input.lines(){
  let v:Vec<_>=line.split('\t').collect();
  if v.len()!=4||passed>=3{return Err(())}
  let start=v[0].parse::<u32>().map_err(|_|())?;let end=v[1].parse::<u32>().map_err(|_|())?;
  let c=unhex(v[2],HexPolicy::StrictDigits).map_err(|_|())?;let d=unhex(v[3],HexPolicy::StrictDigits).map_err(|_|())?;
  let s=Scope{session:1,generation:1,task:(passed+1)as u64,origin:Origin::Historical,kind:Kind::Activity,window:Window{start,end}};
  let mut task=SyncTask::new(s,1,1,Some(&c));
  if task.push(s,2,2,&d)!=Outcome::Pending{return Err(())}
  let r=task.finish();
  if r.outcome!=Outcome::StructureMatched||r.frames!=1||r.points==0||!r.task_count_satisfied||r.full_semantics_proved||r.current_device_state_proved{return Err(())}
  passed+=1;
 }
 if passed==3{Ok(passed)}else{Err(())}
}
fn main(){
 let mut s=String::new();let r=io::stdin().take(65537).read_to_string(&mut s);
 if r.is_err()||s.len()>65536{eprintln!("private audit input rejected");std::process::exit(1)}
 match audit(&s){Ok(n)=>println!("HISTORICAL STRUCTURE MATCHED: {n}/3; no private values emitted"),Err(())=>{eprintln!("historical audit rejected");std::process::exit(1)}}
}
