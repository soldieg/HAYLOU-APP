//! REV80 symbolic dependency projection. No hardware, timing, electrical model or transport.
use serde_json::Value;
use ls16_protocol_replay::hash;
use crate::callbacks;
const DATA:&str=include_str!("../evidence/rev80_power_map.json");
const SHA:&str="1adad4f50654430c64a923b08b640329d9143f9e7a3d408b5a96bf62d8c512f6";
pub const GROUPS:[&str;6]=["PADS","SPIC2","LCD_CLOCK","GDMA_CLOCK","UNRESOLVED_CLOCK","SUSPEND_EXTRA"];
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Status {Candidate,Blocked,NotSelected,ContextOnly}
#[derive(Debug,PartialEq,Eq)]
pub struct Projection {
 pub trace:callbacks::Trace,
 pub suspend:Status,pub restore:Status,
 pub groups:[Status;6],
 pub pad_candidates:usize,pub extra_candidates:usize,
 pub clock_requests:Vec<u8>,
}
impl Projection {
 pub fn physical_effect_verified(&self)->bool{false}
 pub fn actual_clock_mhz(&self)->Option<u32>{None}
 pub fn actual_power_rail(&self)->Option<bool>{None}
}
fn path(t:&callbacks::Trace,labels:&[&str])->Status{
 let mut selected=false;
 for g in &t.steps{
  if labels.contains(&g.label){selected=true;if g.body{return Status::Candidate;}}
 }
 if selected{Status::Blocked}else{Status::NotSelected}
}
pub fn evaluate(a:u8,b:u8,f:u8,bytes:[u8;2])->Result<Projection,String>{
 let t=callbacks::trace(a,b,f,bytes)?;
 let suspend=path(&t,&["0x14","0x18","0x4"]);
 let restore=path(&t,&["0x20","0x24","0x0"]);
 let pads=if suspend==Status::Candidate||restore==Status::Candidate{Status::Candidate}
 else if suspend==Status::Blocked||restore==Status::Blocked{Status::Blocked}else{Status::NotSelected};
 Ok(Projection{trace:t,suspend,restore,groups:[pads,restore,restore,Status::ContextOnly,restore,suspend],
 pad_candidates:if pads==Status::Candidate{6}else{0},
 extra_candidates:if suspend==Status::Candidate{5}else{0},
 clock_requests:if restore==Status::Candidate{vec![0,1]}else{vec![]}})
}
pub fn verify()->Result<usize,String>{
 if hash(DATA.as_bytes())!=SHA{return Err("REV80 digest mismatch".into())}
 let d:Value=serde_json::from_str(DATA).map_err(|e|e.to_string())?;
 let req=|ok:bool,msg:&str|if ok{Ok(())}else{Err(msg.to_string())};
 req(d["revision"]==80&&d["physical_effect_verified"]==false&&d["panel_power_rail_confirmed"]==false&&d["runtime_targets_confirmed"]==false&&d["actual_clock_mhz"].is_null()&&d["actual_device_operations"]==0,"REV80 scope")?;
 req(d["firmware_sha256"]=="30c94c2172c9e63a7c8b0dcf4c6f1fc3d2025e2cf128c450a10dc7637bd2da1c","Firmware identity")?;
 let pads=d["pads"].as_array().ok_or("pads")?;
 req(pads.len()==6,"Pad count")?;
 for (i,p) in pads.iter().enumerate(){
 let n=80+i;req(p["numeric_id"]==n&&p["sdk_name"]==format!("P9_{i}")&&p["sdk_example_role"]==["SIO2","SIO1","CSN","SIO0","CLK","SIO3"][i]&&p["restore_args"]==serde_json::json!([n,1,1,2,0,0])&&p["suspend_args"]==serde_json::json!([n,0,1,0,0,0]),"Pad fixture mismatch")?;
 }
 let extra=d["extra_suspension_arguments"].as_array().ok_or("extra")?;
 req(extra.len()==5,"Extra count")?;
 for (i,n) in [46,22,19,20,55].into_iter().enumerate(){
 let args=if i==4{serde_json::json!([n,0,1,1,1,1])}else{serde_json::json!([n,0,1,0,1,0])};
 req(extra[i]["numeric_id"]==n&&extra[i]["suspend_args"]==args,"Extra pad fixture mismatch")?;
 }
 let groups=d["findings"].as_array().ok_or("findings")?;
 req(groups.len()==6&&groups.iter().zip(GROUPS).all(|(g,id)|g["id"]==id),"Group order")?;
 let blocks=d["blocks"].as_object().ok_or("blocks")?;
 req(blocks.len()==11&&d["unique_checked_instructions"]==210&&d["contiguous_instruction_count"]==259,"Evidence counts")?;
 let checks=d["selected_argument_checks"].as_array().ok_or("checks")?;
 for (a,asm,val) in [
 ("0x20eda0e","ldr r0, [pc, #0x118]",Some("0x40088000")),
 ("0x20d321e","ldr r5, [pc, #0x1b8]",Some("0x60000012")),
 ("0x20d3220","ldr r6, [pc, #0x1b8]",Some("0x8000005")),
 ("0x20d3224","movs r2, #0",None),
 ("0x20d322e","movs r2, #1",None),
 ("0x20d3090","ldr r1, [pc, #0x314]",Some("0x20000010")),
 ("0x20d3092","movs r0, #0xd",None),
 ("0x20d320c","movs r2, #0x15",None),
 ("0x20d3212","movs r0, #4",None),
 ("0x20d339c","movs r0, #2",None)]{
 req(checks.iter().any(|c|c["address"]==a&&c["assembly"]==asm&&val.is_none_or(|v|c["value"]==v)),a)?;
 }
 callbacks::verify()?;
 Ok(groups.len())
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn frozen_evidence(){assert_eq!(verify().unwrap(),6)}
 #[test]fn gated_suspend(){let a=evaluate(0,2,0,[16,0]).unwrap();assert_eq!(a.suspend,Status::Blocked);assert_eq!(a.pad_candidates,0);let b=evaluate(0,2,0,[0,0]).unwrap();assert_eq!(b.suspend,Status::Candidate);assert_eq!((b.pad_candidates,b.extra_candidates),(6,5));assert!(b.clock_requests.is_empty())}
 #[test]fn gated_restore(){let a=evaluate(2,0,0,[0,8]).unwrap();assert_eq!(a.restore,Status::Blocked);assert_eq!(a.trace.steps.len(),2);assert!(a.trace.transition.state_write);assert!(a.clock_requests.is_empty());let b=evaluate(2,0,0,[16,0]).unwrap();assert_eq!(b.restore,Status::Candidate);assert_eq!(b.clock_requests,vec![0,1]);assert_eq!(b.extra_candidates,0)}
 #[test]fn no_invented_path(){for (a,b,f) in [(0,1,0),(1,0,1),(4,1,0)]{let p=evaluate(a,b,f,[255,255]).unwrap();assert_eq!(p.groups,[Status::NotSelected,Status::NotSelected,Status::NotSelected,Status::ContextOnly,Status::NotSelected,Status::NotSelected]);assert!(p.clock_requests.is_empty())}}
 #[test]fn all_12800_samples(){for a in 0..5{for b in 0..5{for f in 0..2{for v in 0..=255{
 let p=evaluate(a,b,f,[v,!v]).unwrap();
 let s=matches!((a,b),(0,4)|(1,4)|(2,4)|(3,4))||matches!((a,b),(0,2)|(1,2))&&v&16==0||matches!((a,b),(0,3)|(2,3))&&v&32==0;
 let r=(a,b)==(4,0)||(a,b)==(2,0)&&v&16!=0||(a,b)==(3,0)&&v&32!=0;
 assert_eq!(p.suspend==Status::Candidate,s);assert_eq!(p.restore==Status::Candidate,r);
 assert_eq!(p.pad_candidates,if s||r{6}else{0});assert_eq!(p.extra_candidates,if s{5}else{0});
 assert_eq!(p.clock_requests,if r{vec![0,1]}else{vec![]});
 assert_eq!(p.groups[3],Status::ContextOnly);
 assert!(!p.physical_effect_verified());assert_eq!(p.actual_clock_mhz(),None);assert_eq!(p.actual_power_rail(),None);
 }}}}}
 #[test]fn invalid(){assert!(evaluate(5,0,0,[0,0]).is_err());assert!(evaluate(0,0,2,[0,0]).is_err())}
}
