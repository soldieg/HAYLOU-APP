// H009: archived configuration responses only; no hardware or command emission.
use ls16_config_transactions_h009::*;
#[test]
fn historical_twelve_logical_changes(){
 let cases: &[(Control,u32,&[u8],&[u8],&[u8])]=&[
  (Control::Duration,10,&[111,37,128,2,0,5,0,143],&[111,1,129,2,0,37,0,143],&[111,37,128,2,0,10,0,143]),
  (Control::Duration,5,&[111,37,128,2,0,10,0,143],&[111,1,129,2,0,37,0,143],&[111,37,128,2,0,5,0,143]),
  (Control::HourFormat,2,&[111,15,128,3,0,1,1,1,143],&[111,1,129,2,0,15,0,143],&[111,15,128,3,0,1,1,2,143]),
  (Control::HourFormat,1,&[111,15,128,3,0,1,1,2,143],&[111,1,129,2,0,15,0,143],&[111,15,128,3,0,1,1,1,143]),
  (Control::Units,1,&[111,12,128,1,0,0,143],&[111,1,129,2,0,12,0,143],&[111,12,128,1,0,1,143]),
  (Control::Units,0,&[111,12,128,1,0,1,143],&[111,1,129,2,0,12,0,143],&[111,12,128,1,0,0,143]),
  (Control::Brightness,40,&[111,7,128,1,0,60,143],&[111,1,129,2,0,7,0,143],&[111,7,128,1,0,40,143]),
  (Control::Brightness,60,&[111,7,128,1,0,40,143],&[111,1,129,2,0,7,0,143],&[111,7,128,1,0,60,143]),
  (Control::Touch,1,&[111,144,128,4,0,248,211,0,0,143],&[111,1,129,2,0,144,0,143],&[111,144,128,4,0,248,211,64,0,143]),
  (Control::Touch,0,&[111,144,128,4,0,248,211,64,0,143],&[111,1,129,2,0,144,0,143],&[111,144,128,4,0,248,211,0,0,143]),
  (Control::Pan,1,&[111,144,128,4,0,248,211,0,0,143],&[111,1,129,2,0,144,0,143],&[111,144,128,4,0,248,211,16,0,143]),
  (Control::Pan,0,&[111,144,128,4,0,248,211,16,0,143],&[111,1,129,2,0,144,0,143],&[111,144,128,4,0,248,211,0,0,143]),
 ];
 for (i,&(control,target,base,ack,back)) in cases.iter().enumerate(){
  let scope=Scope{origin:Origin::Historical,session:1,generation:1,transaction:i as u64+1};
  let mut t=Transaction::new(control,target,scope);
  let e=|phase_id,bytes|Evidence{scope,phase_id,channel:Channel::Response,bytes};
  t.observe_baseline(&[e(0,base)]);assert_eq!(t.phase(),Phase::AwaitConsent);
  t.consent(true);t.record_attempt(scope);t.observe_ack(&[e(1,ack)]);
  assert_eq!(t.phase(),Phase::AwaitReadback);
  t.observe_readback(&[e(2,back)]);assert_eq!(t.result().unwrap().outcome,Outcome::LogicalMatch);
  assert!(!t.result().unwrap().persistence_proved);
 }
 assert_eq!(cases.len(),12);
}
