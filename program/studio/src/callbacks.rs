//! REV81 local symbolic predicates. No device, transport, memory access or timing.
use serde_json::{json,Value};
use ls16_protocol_replay::hash;
use crate::transitions;
const DATA:&str=include_str!("../evidence/rev81_contract.json");
const SHA:&str="b1e0d44fcc228d788b067a27ad7a0f21e44dbe4c9e63f0274fa725f5e54ed45c";
pub const LABELS:[&str;8]=["0x10","0x14","0x18","0x4","0x1c","0x20","0x24","0x0"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Gate{pub label:&'static str,pub input:u8,pub body:bool,pub projected:u8,pub path:&'static str}
pub fn gate(label:&str,v:u8)->Result<Gate,String>{
 let (label,body,w,path)=match label{
 "0x10"=>("0x10",v&8==0,v|8,"no_direct_path_resolved"),
 "0x14"=>("0x14",v&16==0,v|16,"suspend_path"),
 "0x18"=>("0x18",v&32==0,v|32,"suspend_path"),
 "0x4"=>("0x4",true,v,"suspend_path"),
 "0x1c"=>("0x1c",true,v&!8,"no_direct_path_resolved"),
 "0x20"=>("0x20",v&16!=0,v&!24,"restore_path"),
 "0x24"=>("0x24",v&32!=0,v&!56,"restore_path"),
 "0x0"=>("0x0",true,v&!56,"restore_path"),
 _=>return Err("Unknown callback label".into())};
 Ok(Gate{label,input:v,body,projected:if body{w}else{v},path:if body{path}else{"early_return"}})
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Post{pub a:bool,pub b:bool,pub bcb:bool,pub mode:u8,pub sub:u8,pub bit:bool}
pub fn event27(p:Post)->bool{p.a&&!p.b&&p.bcb&&p.mode==2&&(p.sub==2||(p.sub==1&&p.bit))}
pub fn null_gate(slots:[bool;3])->bool{slots.into_iter().all(|x|x)}
pub fn helper(state:u8,bit:bool)->Result<(bool,bool),String>{if state>4{return Err("Invalid helper state".into())}let _=bit;Ok((false,state==0))}
pub fn event13(bit605:bool,bit30:bool)->(bool,bool){(false,bit605&&!bit30)}
pub fn late_sample(bit938:bool)->bool{!bit938}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WriteOrder{None,BeforeCallbacks,AfterCallbacks}
#[derive(Debug,PartialEq,Eq)]
pub struct Trace{pub transition:transitions::Transition,pub steps:Vec<Gate>,pub order:WriteOrder}
/// Inputs are independent values at the two local callback gate reads. No
/// assumption that external calls preserve or return a previous projection.
pub fn trace(a:u8,b:u8,f:u8,values:[u8;2])->Result<Trace,String>{
 let t=transitions::evaluate(a,b,f)?;
 let order=if !t.state_write{WriteOrder::None}else if (a,b)==(4,0){WriteOrder::BeforeCallbacks}else{WriteOrder::AfterCallbacks};
 let steps=t.callback_labels.iter().enumerate().map(|(i,l)|gate(l,values[i])).collect::<Result<Vec<_>,_>>()?;
 Ok(Trace{transition:t,steps,order})
}
fn array<'a>(d:&'a Value,key:&str,n:usize)->Result<&'a Vec<Value>,String>{
 let a=d[key].as_array().ok_or_else(||format!("Missing {key}"))?;
 if a.len()!=n{return Err(format!("Wrong count {key}"))}Ok(a)
}
fn num(c:&Value,k:&str)->Result<u8,String>{c[k].as_u64().and_then(|x|u8::try_from(x).ok()).ok_or_else(||format!("Invalid {k}"))}
fn flag(c:&Value,k:&str)->Result<bool,String>{match num(c,k)?{0=>Ok(false),1=>Ok(true),_=>Err(format!("Invalid flag {k}"))}}
pub fn verify()->Result<usize,String>{
 if hash(DATA.as_bytes())!=SHA{return Err("REV81 SHA mismatch".into())}
 let d:Value=serde_json::from_str(DATA).map_err(|e|e.to_string())?;
 if d["id"]!="REV81"||d["schema_version"]!=1||d["physical_effect_verified"]!=false||d["device_operations"]!=0{return Err("REV81 metadata mismatch".into())}
 transitions::verify_contract()?;
 let mut seen=std::collections::BTreeSet::new();
 for c in array(&d,"gate_cases",2048)?{
  let l=c["label"].as_str().ok_or("label")?;let v=num(c,"local_byte_933")?;let g=gate(l,v)?;
  if !seen.insert((l,v))||*c!=json!({"label":l,"local_byte_933":v,"body_reachable":g.body,"projected_byte_933":g.projected,"direct_driver_path":g.path,"physical_effect_verified":false}){return Err(format!("Gate mismatch {l} {v}"))}
 }
 let mut seen=std::collections::BTreeSet::new();
 for c in array(&d,"post_restore_event_cases",256)?{
  let p=Post{a:flag(c,"mock_call_A_nonzero")?,b:flag(c,"mock_call_B_nonzero")?,bcb:flag(c,"field_bcb_nonzero")?,mode:num(c,"field_60d")?,sub:num(c,"field_60b")?,bit:flag(c,"field_605_bit2")?};
  let ok=event27(p);
  if p.mode>3||p.sub>3||!seen.insert((p.a,p.b,p.bcb,p.mode,p.sub,p.bit))||c["message_request_reachable"]!=ok||c["class"]!=json!(ok.then_some(14))||c["subtype"]!=json!(ok.then_some(27))||c["delivery_verified"]!=false{return Err("Event fixture mismatch".into())}
 }
 let mut seen=std::collections::BTreeSet::new();
 for c in array(&d,"message_helper_null_gate_cases",8)?{
  let s=[flag(c,"slot8_nonzero")?,flag(c,"slot4_nonzero")?,flag(c,"slot0_nonzero")?];
  if !seen.insert(s)||c["passes_local_null_gate"]!=null_gate(s)||c["delivery_verified"]!=false{return Err("Null gate mismatch".into())}
 }
 let mut seen=std::collections::BTreeSet::new();
 for c in array(&d,"shared_helper_cases",10)?{
  let state=num(c,"mock_state")?;let bit=flag(c,"field_937_bit2")?;let (v,tail)=helper(state,bit)?;
  if !seen.insert((state,bit))||c["projected_bit2"]!=u8::from(v)||c["tail_call_reachable"]!=tail{return Err("Shared helper mismatch".into())}
 }
 Ok(2322)
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn all_rev81_fixtures(){assert_eq!(verify().unwrap(),2322)}
 #[test]fn all_transition_combinations(){for a in 0..5{for b in 0..5{for f in 0..2{for v in 0..=255{
  let t=trace(a,b,f,[v,!v]).unwrap();assert_eq!(t.steps.len(),t.transition.callback_labels.len());
  for(i,g)in t.steps.iter().enumerate(){assert_eq!(g.input,if i==0{v}else{!v});assert_eq!(g.label,t.transition.callback_labels[i]);}
  assert_eq!(t.order,if !t.transition.state_write{WriteOrder::None}else if(a,b)==(4,0){WriteOrder::BeforeCallbacks}else{WriteOrder::AfterCallbacks});
 }}}}}
 #[test]fn blocked_wake_still_has_second_callback(){let t=trace(2,0,0,[0,0xff]).unwrap();assert!(!t.steps[0].body);assert!(t.steps[1].body);assert_eq!(t.steps[1].projected,247);assert_eq!(t.order,WriteOrder::AfterCallbacks);}
 #[test]fn early_return_preserves_local_bits(){for l in LABELS{for v in 0..=255{let g=gate(l,v).unwrap();if !g.body{assert_eq!(g.input,g.projected)}}}}
 #[test]fn invalid_input(){assert!(trace(5,0,0,[0,0]).is_err());assert!(trace(0,0,2,[0,0]).is_err());assert!(gate("?",0).is_err());assert!(helper(5,false).is_err())}
 #[test]fn secondary_conditions(){for a in [false,true]{for b in [false,true]{assert_eq!(event13(a,b),(false,a&&!b));assert_eq!(late_sample(a),!a)}}}
 #[test]fn no_callback_still_writes(){let t=trace(1,0,1,[255,0]).unwrap();assert!(t.steps.is_empty());assert_eq!(t.order,WriteOrder::AfterCallbacks);assert_eq!(t.transition.projected_state(),0)}
}
