//! H009: offline evidence and transaction-state model. No radio, writes, command generation or physical authorization.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1::parse_frame;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Control { Brightness,Duration,HourFormat,Units,Touch,Pan,Raise,Aod,Weather,Watchface }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Value { Scalar(u32), Mask(u32) }
impl Control {
 pub fn opcode(self)->u8{match self{Self::Brightness=>7,Self::Duration=>0x25,Self::HourFormat|Self::Watchface=>0x0f,Self::Units=>0x0c,Self::Touch|Self::Pan|Self::Raise|Self::Aod=>0x90,Self::Weather=>0x22}}
 pub fn bit(self)->Option<u32>{match self{Self::Touch=>Some(22),Self::Pan=>Some(20),Self::Raise=>Some(14),Self::Aod=>Some(24),_=>None}}
 // A narrowly bounded historical pair is evidence, not permission or exhaustive hardware range.
 pub fn reversible_pair(self)->Option<(u32,u32)>{match self{Self::Brightness=>Some((60,40)),Self::Duration=>Some((5,10)),Self::HourFormat=>Some((1,2)),Self::Units|Self::Touch|Self::Pan=>Some((0,1)),_=>None}}
 pub fn decode_read(self,b:&[u8])->Option<Value>{
  use Control::*;
  match (self,b){
   (Brightness,[x]) if *x<=100=>Some(Value::Scalar(*x as u32)),
   (Duration,[a,b])=>Some(Value::Scalar(u16::from_le_bytes([*a,*b]) as u32)),
   (HourFormat,[1,1,x]) if [1,2].contains(x)=>Some(Value::Scalar(*x as u32)),
   (Units,[x]) if *x<=1=>Some(Value::Scalar(*x as u32)),
   (Touch|Pan|Raise|Aod,[a,b,c,d])=>Some(Value::Mask(u32::from_le_bytes([*a,*b,*c,*d]))),
   // Weather semantics unresolved; watchface needs a separate catalogue contract.
   _=>None
  }
 }
 fn scalar(self,v:Value)->Option<u32>{match (self.bit(),v){(None,Value::Scalar(x))=>Some(x),(Some(bit),Value::Mask(x))=>Some((x>>bit)&1),_=>None}}
 fn target(self,baseline:Value,to:u32)->Option<Value>{
  match (self.bit(),baseline){
   (None,Value::Scalar(_))=>Some(Value::Scalar(to)),
   (Some(bit),Value::Mask(x)) if to<=1=>Some(Value::Mask((x&!(1<<bit))|(to<<bit))),
   _=>None
  }
 }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Origin { Synthetic, Historical }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Channel { Response, Event, Other }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Scope {pub origin:Origin,pub session:u64,pub generation:u64,pub transaction:u64}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Evidence<'a>{pub scope:Scope,pub phase_id:u64,pub channel:Channel,pub bytes:&'a[u8]}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Phase {Baseline, AwaitConsent, AwaitRecordedAttempt, AwaitAck, AwaitReadback, Terminal}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Outcome { NoChange, NotAttempted, LogicalMatch, Uncertain, Blocked }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Reason { BaselineInvalid, UnsupportedPair, ConsentMissing, Cancelled, InvalidSequence, MissingOrAmbiguousAck, NonzeroAck, MissingOrAmbiguousReadback, ReadbackMismatch, TransportFault, ConfirmedReadback, AlreadyEqual }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct ResultState {pub outcome:Outcome,pub reason:Reason,pub attempted:bool,pub persistence_proved:bool}
#[derive(Debug)]
pub struct Transaction {control:Control,target:u32,scope:Scope,phase:Phase,baseline:Option<Value>,expected:Option<Value>,attempted:bool,result:Option<ResultState>}
impl Transaction{
 pub fn new(control:Control,target:u32,scope:Scope)->Self{Self{control,target,scope,phase:Phase::Baseline,baseline:None,expected:None,attempted:false,result:None}}
 pub fn phase(&self)->Phase{self.phase}
 pub fn result(&self)->Option<ResultState>{self.result}
 pub fn baseline_value(&self)->Option<Value>{self.baseline}
 pub fn expected_value(&self)->Option<Value>{self.expected}
 fn end(&mut self,outcome:Outcome,reason:Reason){if self.phase!=Phase::Terminal{self.phase=Phase::Terminal;self.result=Some(ResultState{outcome,reason,attempted:self.attempted,persistence_proved:false})}}
 fn fault(&mut self,reason:Reason){self.end(if self.attempted{Outcome::Uncertain}else{Outcome::NotAttempted},reason)}
 fn checked(&self,ev:&[Evidence<'_>],id:u64,op:u8,mode:u8)->Option<Vec<u8>>{
  // Explicit phase scope is supplied by offline fixture/journal; not inferred from opcode.
  // Any unexpected observation in the candidate batch invalidates it conservatively.
  let [e]=ev else{return None};
  if e.scope!=self.scope||e.phase_id!=id||e.channel!=Channel::Response{return None}
  let f=parse_frame(e.bytes).ok()?;
  if f.opcode!=op||f.mode!=mode||f.body.is_empty(){return None}
  Some(f.body.to_vec())
 }
 pub fn observe_baseline(&mut self,ev:&[Evidence<'_>]){
  if self.phase!=Phase::Baseline{self.fault(Reason::InvalidSequence);return}
  let Some(v)=self.checked(ev,0,self.control.opcode(),0x80).and_then(|b|self.control.decode_read(&b))else{self.fault(Reason::BaselineInvalid);return};
  self.baseline=Some(v);
  let Some(old)=self.control.scalar(v)else{self.fault(Reason::BaselineInvalid);return};
  let Some((a,b))=self.control.reversible_pair()else{self.end(Outcome::Blocked,Reason::UnsupportedPair);return};
  if old==self.target{self.end(Outcome::NoChange,Reason::AlreadyEqual);return}
  if !((old==a&&self.target==b)||(old==b&&self.target==a)){self.end(Outcome::Blocked,Reason::UnsupportedPair);return}
  self.expected=self.control.target(v,self.target);self.phase=Phase::AwaitConsent;
 }
 // Consent is only a synthetic/historical fixture flag. This type has no executor.
 pub fn consent(&mut self,accepted:bool){
  if self.phase!=Phase::AwaitConsent{self.fault(Reason::InvalidSequence);return}
  if !accepted{self.fault(Reason::ConsentMissing);return}
  self.phase=Phase::AwaitRecordedAttempt
 }
 // Record that a mock or historical attempt already occurred; cannot emit a SET.
 pub fn record_attempt(&mut self,scope:Scope){
  if self.phase!=Phase::AwaitRecordedAttempt||self.scope!=scope{self.fault(Reason::InvalidSequence);return}
  self.attempted=true;self.phase=Phase::AwaitAck;
 }
 pub fn observe_ack(&mut self,ev:&[Evidence<'_>]){
  if self.phase!=Phase::AwaitAck{self.fault(Reason::InvalidSequence);return}
  match self.checked(ev,1,1,0x81).as_deref(){
   Some([op,0]) if *op==self.control.opcode()=>self.phase=Phase::AwaitReadback,
   Some([op,_]) if *op==self.control.opcode()=>self.fault(Reason::NonzeroAck),
   _=>self.fault(Reason::MissingOrAmbiguousAck)
  }
 }
 pub fn observe_readback(&mut self,ev:&[Evidence<'_>]){
  if self.phase!=Phase::AwaitReadback{self.fault(Reason::InvalidSequence);return}
  let Some(v)=self.checked(ev,2,self.control.opcode(),0x80).and_then(|b|self.control.decode_read(&b))else{self.fault(Reason::MissingOrAmbiguousReadback);return};
  if Some(v)==self.expected{self.end(Outcome::LogicalMatch,Reason::ConfirmedReadback)}else{self.fault(Reason::ReadbackMismatch)}
 }
 pub fn cancel(&mut self){self.fault(Reason::Cancelled)}
 pub fn transport_fault(&mut self){self.fault(Reason::TransportFault)}
}
#[cfg(test)]mod tests{
 use super::*;
 const S:Scope=Scope{origin:Origin::Synthetic,session:1,generation:1,transaction:1};
 fn rx(op:u8,mode:u8,body:&[u8])->Vec<u8>{let mut f=vec![0x6f,op,mode,body.len()as u8,0];f.extend_from_slice(body);f.push(0x8f);f}
 fn ev(id:u64,b:&[u8])->Evidence<'_>{Evidence{scope:S,phase_id:id,channel:Channel::Response,bytes:b}}
 fn body(c:Control,x:u32)->Vec<u8>{match c{Control::Duration=>(x as u16).to_le_bytes().to_vec(),Control::HourFormat=>vec![1,1,x as u8],Control::Pan|Control::Touch=>{let n=0xa50093f8u32|(x<<c.bit().unwrap());n.to_le_bytes().to_vec()},_=>vec![x as u8]}}
 fn ready(c:Control,a:u32,b:u32)->Transaction{let mut t=Transaction::new(c,b,S);let f=rx(c.opcode(),0x80,&body(c,a));t.observe_baseline(&[ev(0,&f)]);assert_eq!(t.phase(),Phase::AwaitConsent);t.consent(true);t.record_attempt(S);assert_eq!(t.phase(),Phase::AwaitAck);t}
 fn good_ack(t:&mut Transaction,c:Control){let f=rx(1,0x81,&[c.opcode(),0]);t.observe_ack(&[ev(1,&f)]);}
 const SIX:[Control;6]=[Control::Brightness,Control::Duration,Control::HourFormat,Control::Units,Control::Touch,Control::Pan];
 #[test]fn six_pairs_both_directions(){for c in SIX{let(a,b)=c.reversible_pair().unwrap();for (a,b) in [(a,b),(b,a)]{let mut t=ready(c,a,b);good_ack(&mut t,c);let f=rx(c.opcode(),0x80,&body(c,b));t.observe_readback(&[ev(2,&f)]);assert_eq!(t.result().unwrap(),ResultState{outcome:Outcome::LogicalMatch,reason:Reason::ConfirmedReadback,attempted:true,persistence_proved:false});}}}
 #[test]fn already_equal(){for c in SIX{let(a,_)=c.reversible_pair().unwrap();let mut t=Transaction::new(c,a,S);let f=rx(c.opcode(),0x80,&body(c,a));t.observe_baseline(&[ev(0,&f)]);assert_eq!(t.result().unwrap().outcome,Outcome::NoChange);assert!(!t.result().unwrap().attempted);}}
 #[test]fn outside_pair_blocked(){for c in SIX{let(a,_)=c.reversible_pair().unwrap();let mut t=Transaction::new(c,255,S);let f=rx(c.opcode(),0x80,&body(c,a));t.observe_baseline(&[ev(0,&f)]);assert_eq!(t.result().unwrap().outcome,Outcome::Blocked);}}
 #[test]fn other_controls_no_permission(){for c in [Control::Raise,Control::Aod,Control::Weather,Control::Watchface]{let mut t=Transaction::new(c,1,S);let f=rx(c.opcode(),0x80,&[0;4]);t.observe_baseline(&[ev(0,&f)]);assert_eq!(t.phase(),Phase::Terminal);assert!(!t.result().unwrap().attempted);}}
 #[test]fn cancel_before_attempt(){let mut t=Transaction::new(Control::Brightness,40,S);let f=rx(7,0x80,&[60]);t.observe_baseline(&[ev(0,&f)]);t.consent(true);t.cancel();t.record_attempt(S);assert_eq!(t.result().unwrap().outcome,Outcome::NotAttempted);}
 #[test]fn denied_consent(){let mut t=Transaction::new(Control::Brightness,40,S);let f=rx(7,0x80,&[60]);t.observe_baseline(&[ev(0,&f)]);t.consent(false);assert_eq!(t.result().unwrap().reason,Reason::ConsentMissing);}
 #[test]fn all_ack_status_values(){for status in 0..=255u8{let mut t=ready(Control::Brightness,60,40);let f=rx(1,0x81,&[7,status]);t.observe_ack(&[ev(1,&f)]);if status==0{assert_eq!(t.phase(),Phase::AwaitReadback)}else{assert_eq!(t.result().unwrap().outcome,Outcome::Uncertain)}}}
 #[test]fn ack_missing_duplicate_wrong_mode_op(){let f=rx(1,0x81,&[7,0]);let wrong=rx(1,0x81,&[8,0]);let mode=rx(1,0x80,&[7,0]);for e in [vec![],vec![ev(1,&f),ev(1,&f)],vec![ev(1,&wrong)],vec![ev(1,&mode)]]{let mut t=ready(Control::Brightness,60,40);t.observe_ack(&e);assert_eq!(t.result().unwrap().reason,Reason::MissingOrAmbiguousAck);}}
 #[test]fn mismatched_scope_and_channel(){let f=rx(1,0x81,&[7,0]);for e in [Evidence{scope:Scope{generation:2,..S},..ev(1,&f)},Evidence{scope:Scope{origin:Origin::Historical,..S},..ev(1,&f)},Evidence{scope:Scope{session:2,..S},..ev(1,&f)},Evidence{scope:Scope{transaction:2,..S},..ev(1,&f)},Evidence{channel:Channel::Event,..ev(1,&f)},ev(0,&f)]{let mut t=ready(Control::Brightness,60,40);t.observe_ack(&[e]);assert_eq!(t.result().unwrap().outcome,Outcome::Uncertain);}}
 #[test]fn readback_mismatch_and_untouched_bits(){let mut t=ready(Control::Touch,0,1);good_ack(&mut t,Control::Touch);let v=(0xa50093f8u32|(1<<22))^1;let f=rx(0x90,0x80,&v.to_le_bytes());t.observe_readback(&[ev(2,&f)]);assert_eq!(t.result().unwrap().reason,Reason::ReadbackMismatch);}
 #[test]fn missing_empty_and_duplicate_readback(){let f=rx(7,0x80,&[40]);let empty=rx(7,0x80,&[]);for e in [vec![],vec![ev(2,&empty)],vec![ev(2,&f),ev(2,&f)]]{let mut t=ready(Control::Brightness,60,40);good_ack(&mut t,Control::Brightness);t.observe_readback(&e);assert_eq!(t.result().unwrap().outcome,Outcome::Uncertain);}}
 #[test]fn no_automatic_retry_after_attempt(){let mut t=ready(Control::Brightness,60,40);t.transport_fault();let r=t.result();t.consent(true);t.record_attempt(S);good_ack(&mut t,Control::Brightness);assert_eq!(t.result(),r);assert_eq!(t.phase(),Phase::Terminal);}
 #[test]fn cancel_after_attempt_or_ack(){for ack in [false,true]{let mut t=ready(Control::Brightness,60,40);if ack{good_ack(&mut t,Control::Brightness)}t.cancel();assert_eq!(t.result().unwrap().outcome,Outcome::Uncertain);}}
 #[test]fn malformed_baseline(){let f=rx(7,0x80,&[60]);for n in 0..f.len(){let mut t=Transaction::new(Control::Brightness,40,S);t.observe_baseline(&[ev(0,&f[..n])]);assert_eq!(t.result().unwrap().reason,Reason::BaselineInvalid);}}
 #[test]fn invalid_sequence(){let mut t=Transaction::new(Control::Brightness,40,S);t.record_attempt(S);assert_eq!(t.result().unwrap().reason,Reason::InvalidSequence);assert!(!t.result().unwrap().attempted);}
}
