//! Offline QA CLI; no hardware transport or device launch.
use ls16_virtual_peripheral_h013::*;
use ls16_ble_readiness_ble001::{Mode,Phase};
use ls16_core_transport::{self as shared,ReadTransport};
use serde_json::{json,Value};
use std::{io::Read,path::Path};
fn self_test()->Result<Value,Fault>{
 let mut rows=Vec::new();
 let mut p=Peripheral::new(1)?;let s=p.open(Mode::Synthetic)?;
 let mut c=Client::new(&mut p,s)?;
 let t:&mut dyn ReadTransport=&mut c;
 for q in shared::Query::ALL{
  let r=t.read(q).map_err(|_|Fault::Integrity)?;
  if r.source!=shared::Provenance::Synthetic{return Err(Fault::Integrity)}
 }
 rows.push(json!({"name":"shared_client","reads":3,"pass":true}));
 for q in Query::SYNTH{let r=p.read(s,&q.request())?;if matches!(r.value,Datum::Empty|Datum::Opaque){return Err(Fault::Integrity)}}
 rows.push(json!({"name":"synthetic_gets","reads":8,"pass":true}));
 p.set_lab_state(Settings{battery:0,..p.settings()})?;
 if p.read(s,&Query::Battery.request())?.value!=Datum::Percent(0){return Err(Fault::Integrity)}
 for (f,want) in [(Injection::Empty,Datum::Empty),(Injection::Opaque,Datum::Opaque)]{
  p.inject_next(s,f)?;if p.read(s,&Query::Battery.request())?.value!=want{return Err(Fault::Integrity)}
 }
 rows.push(json!({"name":"zero_empty_opaque","cases":3,"pass":true}));
 for (f,want) in [(Injection::Absent,Fault::Missing),(Injection::Ambiguous,Fault::Ambiguous),(Injection::WrongChannel,Fault::WrongChannel),(Injection::Truncated,Fault::Malformed),(Injection::WrongOpcode,Fault::Malformed),(Injection::WrongSelector,Fault::BadValue),(Injection::Stale,Fault::Stale)]{
  p.inject_next(s,f)?;if p.read(s,&Query::Model.request())!=Err(want){return Err(Fault::Integrity)}
 }
 rows.push(json!({"name":"faults","cases":7,"pass":true}));
 for k in [EventKind::Button,EventKind::Crown(1),EventKind::Touch{x:123,y:210},EventKind::Vibration,EventKind::DisplayTimeout,EventKind::Battery(42)]{p.advance(1)?;p.emit(s,k)?}
 for i in 1..=6{let e=p.pop_event(s)?.ok_or(Fault::Integrity)?;if e.sequence!=i||e.at!=i||e.context!=s.context(){return Err(Fault::Integrity)}}
 if p.pop_event(s)?.is_some()||p.read(s,&Query::Battery.request())?.value!=Datum::Percent(42){return Err(Fault::Integrity)}
 rows.push(json!({"name":"event_queue","events":6,"pass":true}));
 p.inject_next(s,Injection::LinkLoss)?;
 if p.read(s,&Query::Battery.request())!=Err(Fault::Disconnected){return Err(Fault::Integrity)}
 let n=p.open(Mode::Synthetic)?;
 if p.read(s,&Query::Battery.request())!=Err(Fault::Stale)||p.pop_event(n)?.is_some(){return Err(Fault::Integrity)}
 p.close(n)?;
 rows.push(json!({"name":"loss_and_new_generation","generations":2,"pass":true}));
 let r=strict_mock(2)?;
 if r.phase!=Phase::Closed||r.reads!=3||!r.initialized||r.fresh_physical_data{return Err(Fault::Integrity)}
 rows.push(json!({"name":"ble001_gate","reads":3,"pass":true}));
 let r=synthetic_history()?;
 if !r.task_count_satisfied||r.full_semantics_proved||r.current_device_state_proved||r.frames!=1||r.points!=2{return Err(Fault::Integrity)}
 rows.push(json!({"name":"h010_history","frames":1,"points":2,"pass":true}));
 Ok(json!({"schema":"h013-qa-v1","source":"synthetic","scenarios":rows,"passed":8,"physical_operations":0}))
}
fn audit(path:&Path)->Result<Value,Fault>{
 let mut bytes=Vec::new();
 std::fs::File::open(path).map_err(|_|Fault::Integrity)?.take((MAX_CORPUS+1) as u64).read_to_end(&mut bytes).map_err(|_|Fault::Integrity)?;
 let a=Archive::load(&bytes)?;
 let (t,e,o,n)=a.audit_aggregate()?;
 let groups=a.audit_groups()?;
 if groups.iter().map(|(_,x,_,_)|x).sum::<usize>()!=t||groups.iter().map(|(_,_,x,_)|x).sum::<usize>()!=e||groups.iter().map(|(_,_,_,x)|x).sum::<usize>()!=o||t+e+o+n!=225{return Err(Fault::Integrity)}
 let groups:Vec<_>=groups.into_iter().map(|(q,t,e,o)|json!({"query":format!("{q:?}"),"typed":t,"empty":e,"opaque":o})).collect();
 Ok(json!({"schema":"h013-replay-audit-v1","source":"historical","corpus_records":225,"groups":groups,"typed":t,"empty":e,"opaque":o,"excluded":n,"raw_values_exported":false,"physical_operations":0}))
}
fn main(){
 let a:Vec<_>=std::env::args_os().skip(1).collect();
 let r=match a.as_slice(){
 [f] if f=="--self-test"=>self_test(),
 [f,p] if f=="--audit-historical"=>audit(Path::new(p)),
 _=>Err(Fault::Unsupported)
 };
 match r{Ok(v)=>println!("{}",serde_json::to_string_pretty(&v).unwrap()),Err(e)=>{eprintln!("offline QA rejected: {e:?}");std::process::exit(1)}}
}
