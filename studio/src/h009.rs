use super::*;
use ls16_config_transactions_h009::{Transaction,Scope,Origin,Phase,Channel,Evidence};
impl Controller{
 /// Explicit, single-control H009 experiment on the existing virtual Studio.
 /// No physical SET, channel or persistence claim; ACK is a local simulation only.
 pub fn apply_h009(&mut self,control:ConfigControl,accepted:bool,fault:Option<TransactionFault>)->Result<ConfigResult,String>{
  self.virtual_only()?;self.packet=None;
  let t=self.token()?;let (instance,generation)=self.studio.session_identity(t).map_err(debug)?;
  if self.studio.device().profile()!=Profile::FullAccess{return Err("Acesso virtual completo necessario".into())}
  let mut next=self.studio.settings().map_err(debug)?;let mask=self.studio.screen_mask().map_err(debug)?;
  let (kind,target)=match control{
   ConfigControl::Brightness=>{next.brightness=self.draft.brightness;(Kind::Brightness,u32::from(next.brightness))},
   ConfigControl::Duration=>{next.display_secs=self.draft.display_secs;(Kind::Duration,u32::from(next.display_secs))},
   ConfigControl::HourFormat=>{next.hour24=self.draft.hour24;(Kind::TimeFormat,if next.hour24{1}else{2})},
   ConfigControl::Units=>{next.metric=self.draft.metric;(Kind::Units,if next.metric{0}else{1})},
   _=>return Err("Controle H009 sem modelo virtual correspondente".into())
  };
  self.config_transaction_seq=self.config_transaction_seq.checked_add(1).ok_or("Limite de transacoes")?;
  let scope=Scope{origin:Origin::Synthetic,session:instance,generation,transaction:self.config_transaction_seq};
  let source=transport::Source::StudioSynthetic{instance,generation};
  let request=kind.request().ok_or("GET nao modelado")?;
  let read=|studio:&mut Studio|->Result<transport::Reading,String>{
   let r=transport::StudioRead::new(studio,t).read(transport::Request{bytes:&request,selection:None}).map_err(debug)?;
   if r.source()!=&source||r.request()!=request{return Err("Proveniencia da leitura invalida".into())}
   Ok(r)
  };
  let ev=|phase_id,bytes|Evidence{scope,phase_id,channel:Channel::Response,bytes};
  let mut transaction=Transaction::new(control,target,scope);
  let baseline=read(&mut self.studio)?;
  transaction.observe_baseline(&[ev(0,baseline.response())]);
  if transaction.phase()==Phase::AwaitConsent{transaction.consent(accepted)}
  if transaction.phase()!=Phase::AwaitRecordedAttempt{return transaction.result().ok_or("Estado H009 inesperado".into())}
  // Record an attempt only after calling the existing in-process model once.
  let operation=self.studio.apply_screen(t,next,mask,fault);
  transaction.record_attempt(scope);self.sync_session();
  match operation{
   Ok(_)=>{
    // Synthetic completion marker from local model return, NOT received from a watch.
    let ack=[0x6f,1,0x81,2,0,control.opcode(),0,0x8f];
    transaction.observe_ack(&[ev(1,&ack)]);
    match read(&mut self.studio){
     Ok(readback)=>transaction.observe_readback(&[ev(2,readback.response())]),
     Err(_)=>transaction.transport_fault()
    }
   },
   Err(_)=>transaction.transport_fault()
  }
  transaction.result().ok_or("Transacao H009 sem resultado terminal".into())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 use ConfigControl as C;
 use ConfigOutcome as O;
 const FOUR:[C;4]=[C::Brightness,C::Duration,C::HourFormat,C::Units];
 fn set(s:&mut Settings,c:C,v:u32){match c{
  C::Brightness=>s.brightness=v as u8,C::Duration=>s.display_secs=v as u8,
  C::HourFormat=>s.hour24=v==1,C::Units=>s.metric=v==0,_=>panic!()
 }}
 fn get(s:Settings,c:C)->u32{match c{
  C::Brightness=>u32::from(s.brightness),C::Duration=>u32::from(s.display_secs),
  C::HourFormat=>if s.hour24{1}else{2},C::Units=>if s.metric{0}else{1},_=>panic!()
 }}
 fn ready(c:C,v:u32)->Controller{
  let mut x=Controller::default();x.connect().unwrap();x.access(60,true).unwrap();
  set(&mut x.draft,c,v);x.set_draft_flag(14,true).unwrap();x.apply(None).unwrap();x
 }
 #[test]fn eight_directions_and_explicit_reversal(){
  for c in FOUR{let(a,b)=c.reversible_pair().unwrap();let mut x=ready(c,a);
   let base=x.studio.settings().unwrap();let mask=x.studio.screen_mask().unwrap();
   for (old,new) in [(a,b),(b,a)]{
    assert_eq!(get(x.studio.settings().unwrap(),c),old);set(&mut x.draft,c,new);
    let r=x.apply_h009(c,true,None).unwrap();assert_eq!(r.outcome,O::LogicalMatch);assert!(r.attempted&&!r.persistence_proved);
    let mut expected=base;set(&mut expected,c,new);assert_eq!(x.studio.settings().unwrap(),expected);assert_eq!(x.studio.screen_mask().unwrap(),mask);
   }
  }
 }
 #[test]fn unrelated_draft_and_mask_never_applied(){
  let mut x=ready(C::Brightness,60);let before=x.studio.settings().unwrap();
  x.draft.brightness=40;x.draft.display_secs=42;x.draft.metric=!before.metric;x.set_draft_flag(24,true).unwrap();
  let r=x.apply_h009(C::Brightness,true,None).unwrap();assert_eq!(r.outcome,O::LogicalMatch);
  let mut expected=before;expected.brightness=40;assert_eq!(x.studio.settings().unwrap(),expected);
  assert_eq!(x.studio.screen_mask().unwrap(),1<<14);assert!(x.draft_flag(24)&&x.draft_dirty());assert_eq!(x.draft.display_secs,42);
 }
 #[test]fn no_consent_no_change_and_pair_gate(){
  let mut x=ready(C::Brightness,60);let before=x.studio.snapshot_bytes().err();assert!(before.is_some());
  assert_eq!(x.apply_h009(C::Brightness,true,None).unwrap().outcome,O::NoChange);
  x.draft.brightness=40;let r=x.apply_h009(C::Brightness,false,None).unwrap();assert_eq!(r.outcome,O::NotAttempted);assert!(!r.attempted);
  x.draft.brightness=20;let r=x.apply_h009(C::Brightness,true,None).unwrap();assert_eq!(r.outcome,O::Blocked);assert!(!r.attempted);
  assert_eq!(x.studio.settings().unwrap().brightness,60);
 }
 #[test]fn fault_requires_reconciliation_without_retry(){
  for (f,committed,disconnect) in [(TransactionFault::TimeoutBeforeCommit,false,false),(TransactionFault::TimeoutAfterCommit,true,false),(TransactionFault::DisconnectBeforeCommit,false,true),(TransactionFault::DisconnectAfterCommit,true,true)]{
   let mut x=ready(C::Brightness,60);x.draft.brightness=40;
   let r=x.apply_h009(C::Brightness,true,Some(f)).unwrap();assert_eq!(r.outcome,O::Uncertain);assert!(r.attempted&&!r.persistence_proved);
   assert!(x.studio.pending());assert!(x.apply_h009(C::Brightness,true,None).is_err());assert_eq!(x.connected(),!disconnect);
   if disconnect{x.connect().unwrap();}
   let got=x.reconcile().unwrap();assert_eq!(got.brightness,if committed{40}else{60});assert!(!x.studio.pending());
  }
 }
 #[test]fn malformed_attempt_not_a_success(){
  let mut x=ready(C::Brightness,60);x.draft.brightness=40;
  let r=x.apply_h009(C::Brightness,true,Some(TransactionFault::Malformed)).unwrap();
  assert_eq!(r.outcome,O::Uncertain);assert!(r.attempted&&!r.persistence_proved);assert_eq!(x.studio.settings().unwrap().brightness,60);
 }
 #[test]fn reject_replay_expired_stale_and_unmodeled(){
  let mut x=ready(C::Brightness,60);x.draft.brightness=40;x.advance(60).unwrap();
  assert!(x.apply_h009(C::Brightness,true,None).is_err());
  x.access(60,true).unwrap();for c in [C::Touch,C::Pan,C::Raise,C::Aod,C::Weather,C::Watchface]{assert!(x.apply_h009(c,true,None).is_err())}
  x.studio.disconnect();x.studio.connect().unwrap();assert!(x.apply_h009(C::Brightness,true,None).is_err());
  assert_eq!(x.studio.settings().unwrap().brightness,60);x.switch(Mode::Replay);assert!(x.apply_h009(C::Brightness,true,None).is_err());
 }
}
