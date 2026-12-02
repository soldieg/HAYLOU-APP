//! H006a. Windows desktop controller, synthetic and historical modes only.
use ls16_device_model::{Sensor,studio::{Studio,Session,Settings,TransactionFault,PacketFault}};
use ls16_digital_twin::{Button,Display,Profile};
use ls16_protocol_model::{Kind,DYNAMIC};
use ls16_protocol_extended::{interpret,Decoded,ScreenGet,ScreenState,ScreenProfile};
use transport::ReadTransport;
use ls16_protocol_replay::{hash,hex};
#[cfg(test)] use ls16_protocol_replay::unhex;
use ls16_core_transport_v2 as transport;
use serde_json::Value;
use std::{collections::VecDeque,path::Path};

const MAX_LOG:usize=128;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Mode{Virtual,Replay}
#[derive(Clone,PartialEq,Eq)]
pub struct PacketView{pub source:&'static str,pub request:Vec<u8>,pub response:Vec<u8>,pub parsed:Decoded,pub hash:String,pub provenance:transport::Source}
impl std::fmt::Debug for PacketView{
 fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.debug_struct("PacketView").field("source",&self.source).field("evidence",&self.parsed.evidence).finish_non_exhaustive()}
}
#[cfg(test)] mod history_replay;
pub mod enhancements; use ls16_protocol_model::Evidence; pub struct History{data:Value,labels:Vec<String>,evidence:Vec<Option<Evidence>>,archive:transport::Archive}
impl History{
 pub fn load(path:&Path)->Result<Self,String>{Self::from_archive(transport::Archive::load(path).map_err(debug)?)}
 pub fn from_bytes(bytes:&[u8])->Result<Self,String>{Self::from_archive(transport::Archive::from_bytes(bytes).map_err(debug)?)}
 fn from_archive(archive:transport::Archive)->Result<Self,String>{
  let data=archive.data().clone();let mut labels=Vec::new();let mut evidence=Vec::new();
  for(i,r)in data["observations"].as_array().ok_or("Lista ausente")?.iter().enumerate(){
   let reading=archive.read_index(i).map_err(debug)?;let tx=reading.request();
   evidence.push(archive.decode(&reading).ok().map(|p|p.evidence));
   let name=if ls16_protocol_history_v4::private_request(tx){if ls16_protocol_history_v4::goal_request(tx){"Metas de atividade (privado)"}else if ls16_protocol_history_v4::is_activity(tx){"Historico de atividade (privado)"}else{"Historico/contagem (privado)"}}else{r["name"].as_str().unwrap_or("desconhecido")};
   labels.push(format!("{:03} | {}",i+1,name.chars().take(90).collect::<String>()));
  }
  Ok(Self{data,labels,evidence,archive})
 }
 pub fn labels(&self)->&[String]{&self.labels}
 pub fn reading(&self,i:usize)->Result<transport::Reading,transport::Fault>{self.archive.read_index(i)}
 pub fn reminder_context(&self,i:usize)->Result<transport::ReminderContext,transport::Fault>{self.archive.reminder_context(&self.reading(i)?)}
 pub fn transport_summary(&self)->Result<Value,String>{self.archive.summary().map_err(debug)}
 pub fn view(&self,i:usize)->Result<PacketView,String>{
  let r=self.reading(i).map_err(debug)?;let parsed=self.archive.decode(&r).map_err(debug)?;
  Ok(PacketView{source:"HISTORICO / REPLAY",request:r.request().to_vec(),hash:hash(r.response()),response:r.response().to_vec(),parsed,provenance:r.source().clone()})
 }
}
pub struct Controller{
 pub mode:Mode,pub studio:Studio,pub draft:Settings,draft_mask:u32,
 session:Option<Session>,return_profile:Option<Profile>,access_deadline:Option<u64>,pub history:Option<History>,pub packet:Option<PacketView>,
 pub status:String,pub log:VecDeque<String>,
 config_transaction_seq:u64,
 history_task_seq:u64,
}
impl Default for Controller{fn default()->Self{Self{mode:Mode::Virtual,studio:Studio::default(),draft:Settings::default(),draft_mask:0,session:None,return_profile:None,access_deadline:None,history:None,packet:None,status:"Pronto. Somente simulacao offline.".into(),log:VecDeque::new(),config_transaction_seq:0,history_task_seq:0}}}
impl Controller{
 fn virtual_only(&self)->Result<(),String>{if self.mode!=Mode::Virtual{Err("Replay e somente leitura".into())}else{Ok(())}}
 pub fn note(&mut self,s:impl Into<String>){let msg=s.into();self.status=msg.clone();if self.log.len()>=MAX_LOG{self.log.pop_front();}self.log.push_back(msg);}
 pub fn result<T:std::fmt::Debug>(&mut self,label:&str,r:Result<T,String>){match r{Ok(v)=>self.note(format!("{label}: {v:?}")),Err(e)=>self.note(format!("{label}: {e}"))}}
 pub fn switch(&mut self,m:Mode){if self.mode!=m{self.studio.disconnect();self.session=None;self.return_profile=None;self.access_deadline=None;self.packet=None;self.mode=m;self.note(match m{Mode::Virtual=>"SIMULACAO: sessao anterior revogada",Mode::Replay=>"REPLAY: somente leitura; virtual desconectado"});}}
 pub fn connected(&self)->bool{self.studio.device().session().is_some()}
 fn token(&self)->Result<Session,String>{self.session.ok_or("Conecte o dispositivo virtual".into())}
 pub fn connect(&mut self)->Result<(),String>{self.virtual_only()?;self.session=Some(self.studio.connect().map_err(debug)?);Ok(())}
 pub fn disconnect(&mut self)->Result<(),String>{self.virtual_only()?;self.studio.disconnect();self.session=None;self.return_profile=None;self.access_deadline=None;self.packet=None;Ok(())}
 pub fn profile(&mut self,p:Profile)->Result<(),String>{self.virtual_only()?;self.studio.profile(p).map_err(debug)?;self.return_profile=None;self.access_deadline=None;Ok(())}
  pub fn access(&mut self,secs:u64,confirmed:bool)->Result<(),String>{
  self.virtual_only()?;let t=self.token()?;let previous=self.studio.device().profile();
  self.studio.full_access(t,confirmed,secs).map_err(debug)?;
  if previous!=Profile::FullAccess{self.return_profile=Some(previous);}self.access_deadline=self.studio.device().now().checked_add(secs);Ok(())
 }
 pub fn access_remaining(&self)->Option<u64>{if self.studio.device().profile()!=Profile::FullAccess{return None}self.access_deadline.map(|t|t.saturating_sub(self.studio.device().now()))} pub fn finish_access(&mut self)->Result<(),String>{
  self.virtual_only()?;self.token()?;
  if self.studio.device().profile()!=Profile::FullAccess{return Err("Acesso completo inativo".into())}
  let prior=self.return_profile.ok_or("Perfil anterior nao registrado")?;
  self.studio.profile(prior).map_err(debug)?;self.return_profile=None;self.access_deadline=None;Ok(())
 }
 fn sync_session(&mut self){
  if !self.connected(){self.session=None;self.packet=None;}
  if self.studio.device().profile()!=Profile::FullAccess{self.return_profile=None;self.access_deadline=None;}
 }
 pub fn apply(&mut self,fault:Option<TransactionFault>)->Result<Settings,String>{self.virtual_only()?;let t=self.token()?;self.packet=None;let r=self.studio.apply_screen(t,self.draft,self.draft_mask,fault).map_err(debug);self.sync_session();r}
 pub fn reconcile(&mut self)->Result<Settings,String>{self.virtual_only()?;let t=self.token()?;let s=self.studio.reconcile(t).map_err(debug)?;self.draft=s;self.draft_mask=self.studio.screen_mask().map_err(debug)?;self.packet=None;Ok(s)}
 pub fn undo(&mut self)->Result<Settings,String>{self.virtual_only()?;let t=self.token()?;let s=self.studio.undo(t).map_err(debug)?;self.draft=s;self.draft_mask=self.studio.screen_mask().map_err(debug)?;self.packet=None;Ok(s)}
 pub fn advance(&mut self,secs:u64)->Result<(),String>{self.virtual_only()?;self.studio.advance(secs).map_err(debug)?;self.sync_session();Ok(())}
 pub fn charge(&mut self,p:u8)->Result<(),String>{self.virtual_only()?;self.studio.set_charge(p).map_err(debug)?;self.sync_session();Ok(())}
 pub fn wrist_raise(&mut self)->Result<bool,String>{self.virtual_only()?;self.studio.wrist_raise().map_err(debug)}
 pub fn press(&mut self,b:Button)->Result<(),String>{self.virtual_only()?;self.studio.press(b).map_err(debug)}
 pub fn display(&mut self,on:bool)->Result<(),String>{self.virtual_only()?;self.studio.display_available(on);Ok(())}
 pub fn enable_sensor(&mut self,on:bool)->Result<(),String>{self.virtual_only()?;self.studio.enable_sensor(on);Ok(())}
 pub fn sample(&mut self,s:Sensor)->Result<(),String>{self.virtual_only()?;self.studio.sample(s).map_err(debug)}
 pub fn notify(&mut self,s:&str)->Result<(),String>{self.virtual_only()?;self.studio.notify(s).map_err(debug)}
 pub fn alarm(&mut self,secs:u64)->Result<u64,String>{self.virtual_only()?;self.studio.alarm(secs).map_err(debug)}
 pub fn save(&self,p:&Path)->Result<(),String>{self.virtual_only()?;self.studio.save_new(p).map_err(debug)}
 pub fn restore(&mut self,p:&Path)->Result<(),String>{self.virtual_only()?;if self.connected()||self.studio.pending(){return Err("Desconecte e reconcilie antes de restaurar".into())}let candidate=Studio::load(p).map_err(debug)?;let draft=candidate.settings().map_err(debug)?;let mask=candidate.screen_mask().map_err(debug)?;self.studio=candidate;self.draft=draft;self.draft_mask=mask;self.session=None;self.return_profile=None;self.access_deadline=None;self.packet=None;Ok(())}
 pub fn load_history(&mut self,p:&Path)->Result<usize,String>{if self.mode!=Mode::Replay{return Err("Selecione replay".into())}self.history=None;self.packet=None;let h=History::load(p)?;let n=h.labels.len();self.history=Some(h);self.packet=None;Ok(n)}
 pub fn replay(&mut self,i:usize)->Result<(),String>{if self.mode!=Mode::Replay{return Err("Selecione replay".into())}self.packet=None;self.packet=Some(self.history.as_ref().ok_or("Carregue um replay")?.view(i)?);Ok(())}
 pub fn confirmed_screen(&self)->Result<ScreenState,String>{
  let s=self.studio.settings().map_err(debug)?;
  ScreenState::new(s.brightness,u16::from(s.display_secs),self.studio.screen_mask().map_err(debug)?).map_err(debug)
 }
 pub fn draft_flag(&self,bit:u8)->bool{matches!(bit,14|24)&&self.draft_mask&(1<<bit)!=0}
 pub fn set_draft_flag(&mut self,bit:u8,on:bool)->Result<(),String>{
  self.virtual_only()?;self.studio.screen_mask().map_err(debug)?;
  if !matches!(bit,14|24){return Err("Bit nao modelado".into())}
  if on{self.draft_mask|=1<<bit}else{self.draft_mask&=!(1<<bit)}Ok(())
 }
 pub fn screen_preset(&mut self,p:ScreenProfile)->Result<(),String>{
  self.virtual_only()?;self.studio.screen_mask().map_err(debug)?;
  let mut state=ScreenState::new(self.draft.brightness,u16::from(self.draft.display_secs),self.draft_mask).map_err(debug)?;
  state.profile(p);self.draft.brightness=state.brightness();self.draft.display_secs=state.duration()as u8;self.draft_mask=state.mask();Ok(())
 }
 pub fn draft_dirty(&self)->bool{self.studio.settings().ok()!=Some(self.draft)||self.studio.screen_mask().ok()!=Some(self.draft_mask)}
 pub fn discard_draft(&mut self)->Result<(),String>{
  self.virtual_only()?;let s=self.studio.settings().map_err(debug)?;let mask=self.studio.screen_mask().map_err(debug)?;
  self.draft=s;self.draft_mask=mask;Ok(())
 }
 fn publish_virtual(&mut self,tx:&[u8])->Result<(),String>{
  let t=self.token()?;
  let r=transport::StudioRead::new(&mut self.studio,t).read(transport::Request{bytes:tx,selection:None}).map_err(debug)?;
  let parsed=interpret(r.request(),r.response()).map_err(debug)?;
  self.packet=Some(PacketView{source:"SINTETICO / VIRTUAL",request:r.request().to_vec(),hash:hash(r.response()),response:r.response().to_vec(),parsed,provenance:r.source().clone()});Ok(())
 }
 pub fn query_screen(&mut self,k:ScreenGet)->Result<(),String>{
  self.virtual_only()?;self.packet=None;self.publish_virtual(&k.request())
 }
 pub fn query(&mut self,k:Kind)->Result<(),String>{
  self.virtual_only()?;self.packet=None;
  if !DYNAMIC.contains(&k){return Err("GET nao modelado".into())}
  self.publish_virtual(&k.request().ok_or("GET nao modelado")?)
 }
 pub fn packet_fault(&mut self,f:PacketFault)->Result<(),String>{
  self.virtual_only()?;self.packet=None;let t=self.token()?;
  let tx=Kind::Battery.request().expect("modeled battery");
  let r=transport::StudioRead::with_fault(&mut self.studio,t,f).read(transport::Request{bytes:&tx,selection:None}).map_err(debug);
  self.sync_session();r.map(|_|())
 }
}
fn debug(e:impl std::fmt::Debug)->String{format!("{e:?}")}
pub fn display_name(d:Display)->&'static str{match d{Display::Unavailable=>"Sem tela",Display::Off=>"Desligada",Display::On=>"Ligada"}}
pub fn kinds()->&'static[Kind]{&DYNAMIC}
pub fn packet_text(p:&PacketView)->String{
 if ls16_protocol_history_v4::private_request(&p.request){
  let message=match &p.parsed.value{
   ls16_protocol_extended::Value::PrivateGoals(_)=>"Metas: cinco campos brutos; cinco bytes sem semantica; dois campos ausentes. Valores privados ocultados.",
   ls16_protocol_extended::Value::PrivateActivity(_)=>"Historico: formato parcial; quantidade de quadros corroborada na captura verificada. Nao comprova historico integral ou estado fisico.",
   _=>"Historico/metas: sem contrato adicional comprovado; dados privados ocultados.",
  };
  return format!("{}\nGET e resposta privados ocultados.\nInterpretacao: {:?}\n{}",p.source,p.parsed.evidence,message)
 }
 if matches!(p.parsed.kind,Some(ls16_protocol_extended::Kind::DeviceId|ls16_protocol_extended::Kind::UserProfile)){
  return format!("{}\nGET: {}\nResposta e digest privados ocultados.\nInterpretacao: {:?}\nLayout SDK verificado; sem expor ID ou perfil.",p.source,hex(&p.request),p.parsed.evidence)
 }
 format!("{}\nGET: {}\nResposta: {}\nSHA-256: {}\nInterpretacao: {:?}\n{:?}",p.source,hex(&p.request),hex(&p.response),p.hash,p.parsed.evidence,p.parsed.value)}

#[cfg(test)]mod tests{
 use super::*;
 use serde_json::json;
 fn data()->Vec<u8>{let raw=unhex("6f078001003c8f").unwrap();serde_json::to_vec(&json!({"schema":"ls16-replay-v1","observations":[{"id":"x","name":"brightness","request_hex":"6f07700100008f","response_hex":hex(&raw),"response_sha256":hash(&raw)}]})).unwrap()}
 #[test]fn mode_revokes_access(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.switch(Mode::Replay);assert!(!c.connected());assert!(c.apply(None).is_err());c.switch(Mode::Virtual);c.connect().unwrap();assert!(c.apply(None).is_err());}
 #[test]fn virtual_changes_get(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.draft.brightness=40;c.apply(None).unwrap();c.query(Kind::Brightness).unwrap();assert_eq!(c.packet.unwrap().response,unhex("6f07800100288f").unwrap());}
 #[test]fn replay_read_only(){let mut c=Controller::default();c.switch(Mode::Replay);c.history=Some(History::from_bytes(&data()).unwrap());c.replay(0).unwrap();assert_eq!(c.packet.as_ref().unwrap().source,"HISTORICO / REPLAY");assert!(c.connect().is_err());assert!(c.charge(1).is_err());assert!(c.query(Kind::Battery).is_err());}
 #[test]fn replay_digest_rejected(){let mut d:Value=serde_json::from_slice(&data()).unwrap();d["observations"][0]["response_sha256"]=json!("bad");assert!(History::from_bytes(&serde_json::to_vec(&d).unwrap()).is_err());}
 #[test]
 fn replay_counts_identical_get_bytes_once_regardless_of_hex_case(){
  let mut input:Value=serde_json::from_slice(&data()).unwrap();
  let mut duplicate=input["observations"][0].clone();
  duplicate["id"]=json!("another-capture");
  duplicate["request_hex"]=json!(duplicate["request_hex"].as_str().unwrap().to_ascii_uppercase());
  input["observations"].as_array_mut().unwrap().push(duplicate);
  let history=History::from_bytes(&serde_json::to_vec(&input).unwrap()).unwrap();
  let coverage=history.coverage();
  assert_eq!((coverage.observations,coverage.distinct_gets,coverage.interpreted_gets,coverage.dynamic_gets),(2,1,1,1));
  assert_eq!(history.transport_summary().unwrap()["typed_gets"],coverage.interpreted_gets);
 }
 #[test]fn replay_duplicate_denied(){let mut d:Value=serde_json::from_slice(&data()).unwrap();let x=d["observations"][0].clone();d["observations"].as_array_mut().unwrap().push(x);assert!(History::from_bytes(&serde_json::to_vec(&d).unwrap()).is_err());}
 #[test]fn failed_query_clears_old_packet(){let mut c=Controller::default();c.connect().unwrap();c.query(Kind::Battery).unwrap();c.disconnect().unwrap();assert!(c.query(Kind::Battery).is_err());assert!(c.packet.is_none());}
 #[test]fn restore_blocked_pending(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();assert!(c.apply(Some(TransactionFault::DisconnectAfterCommit)).is_err());assert!(c.restore(Path::new("missing")).is_err());assert!(c.studio.pending());}
 #[test]fn bounded_log(){let mut c=Controller::default();for i in 0..200{c.note(i.to_string())}assert_eq!(c.log.len(),MAX_LOG);assert_eq!(c.log.front().unwrap(),"72");}
 #[test]fn packet_fault_revokes_session(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();assert!(c.packet_fault(PacketFault::Disconnect).is_err());assert!(!c.connected());assert!(c.apply(None).is_err());}
 #[test]fn history_invalid_index(){assert!(History::from_bytes(&data()).unwrap().view(4).is_err());}
 #[test]fn profile_expiry(){let mut c=Controller::default();c.profile(Profile::Economy).unwrap();c.connect().unwrap();c.access(2,true).unwrap();c.advance(2).unwrap();assert_eq!(c.studio.device().profile(),Profile::Economy);assert!(c.apply(None).is_err());}
}

#[cfg(test)]mod h006b_tests{
 use super::*;
 use crate::enhancements::ReplayFilter;
 #[test]fn finish_returns_economy(){let mut c=Controller::default();c.profile(Profile::Economy).unwrap();c.connect().unwrap();c.access(60,true).unwrap();c.finish_access().unwrap();assert_eq!(c.studio.device().profile(),Profile::Economy);assert!(c.apply(None).is_err());}
 #[test]fn renew_preserves_original(){let mut c=Controller::default();c.profile(Profile::Monitoring).unwrap();c.connect().unwrap();c.access(60,true).unwrap();c.access(120,true).unwrap();c.finish_access().unwrap();assert_eq!(c.studio.device().profile(),Profile::Monitoring);}
 #[test]fn expiry_clears_previous(){let mut c=Controller::default();c.connect().unwrap();c.access(1,true).unwrap();c.advance(1).unwrap();assert!(c.return_profile.is_none());assert!(c.finish_access().is_err());}
 #[test]fn disconnect_clears_previous(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.disconnect().unwrap();assert!(c.return_profile.is_none());}
 #[test]fn explicit_profile_clears_previous(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.profile(Profile::Economy).unwrap();assert!(c.return_profile.is_none());}
 #[test]fn pending_survives_access_end(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();assert!(c.apply(Some(TransactionFault::TimeoutAfterCommit)).is_err());c.finish_access().unwrap();assert!(c.studio.pending());assert!(c.reconcile().is_ok());}
 #[test]fn filter_and_coverage(){
  let tx="6f07700100008f";let rx="6f078001003c8f";let e="6f078000008f";
  let d=serde_json::json!({"schema":"ls16-replay-v1","observations":[
   {"id":"x","name":"brightness","request_hex":tx,"response_hex":rx,"response_sha256":hash(&unhex(rx).unwrap())},
   {"id":"y","name":"empty","request_hex":tx,"response_hex":e,"response_sha256":hash(&unhex(e).unwrap())}
  ]});
  let h=History::from_bytes(&serde_json::to_vec(&d).unwrap()).unwrap();
  assert_eq!(h.filtered("BRIGHT",ReplayFilter::All),vec![0]);assert_eq!(h.filtered("",ReplayFilter::Empty),vec![1]);assert_eq!(h.filtered("6f07",ReplayFilter::All),vec![0,1]);assert!(h.filtered("other",ReplayFilter::All).is_empty());
  let c=h.coverage();assert_eq!((c.observations,c.distinct_gets,c.interpreted_gets,c.dynamic_gets,c.interpreted,c.empty),(2,1,1,1,1,1));
 }
}
#[cfg(test)]mod countdown_tests{
 use super::*;
 #[test]fn remaining_and_renewal(){let mut c=Controller::default();c.connect().unwrap();c.access(20,true).unwrap();c.advance(5).unwrap();assert_eq!(c.access_remaining(),Some(15));c.access(30,true).unwrap();assert_eq!(c.access_remaining(),Some(30));c.advance(30).unwrap();assert_eq!(c.access_remaining(),None);}
 #[test]fn explicit_end_clears_countdown(){let mut c=Controller::default();c.connect().unwrap();c.access(20,true).unwrap();c.finish_access().unwrap();assert_eq!(c.access_remaining(),None);}
}
#[cfg(test)]mod h008b_tests{
 use super::*;
 use ls16_protocol_extended::Value as Ext;
 #[test]fn profile_is_draft_then_commit(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.screen_preset(ScreenProfile::Normal).unwrap();assert!(c.draft_dirty());assert!(!c.confirmed_screen().unwrap().raise());c.apply(None).unwrap();assert!(!c.draft_dirty());assert_eq!(c.confirmed_screen().unwrap().brightness(),60);assert!(c.confirmed_screen().unwrap().raise());c.query_screen(ScreenGet::Raise).unwrap();assert!(matches!(c.packet.as_ref().unwrap().parsed.value,Ext::Feature{enabled:true,..}));}
 #[test]fn mask_failure_reconcile_and_undo(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.set_draft_flag(24,true).unwrap();assert!(c.apply(Some(TransactionFault::TimeoutAfterCommit)).is_err());assert!(c.query_screen(ScreenGet::Aod).is_err());assert!(c.packet.is_none());c.reconcile().unwrap();assert!(c.confirmed_screen().unwrap().aod());c.undo().unwrap();assert!(!c.confirmed_screen().unwrap().aod());assert!(!c.draft_dirty());}
 #[test]fn discard_clears_screen_draft(){let mut c=Controller::default();c.set_draft_flag(14,true).unwrap();assert!(c.draft_dirty());c.discard_draft().unwrap();assert!(!c.draft_flag(14));assert!(!c.draft_dirty());}
 #[test]fn replay_cannot_modify_screen(){let mut c=Controller::default();c.switch(Mode::Replay);assert!(c.set_draft_flag(14,true).is_err());assert!(c.screen_preset(ScreenProfile::Normal).is_err());assert!(c.query_screen(ScreenGet::Mask).is_err());}
 #[test]fn invalid_mask_bit_rejected(){let mut c=Controller::default();assert!(c.set_draft_flag(31,true).is_err());}
 #[test]fn screen_snapshot_controller(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.screen_preset(ScreenProfile::Normal).unwrap();c.apply(None).unwrap();c.disconnect().unwrap();let path=std::env::temp_dir().join(format!("ls16-h008b-{}.json",std::process::id()));c.save(&path).unwrap();let mut restored=Controller::default();restored.restore(&path).unwrap();std::fs::remove_file(path).unwrap();assert!(restored.confirmed_screen().unwrap().raise());assert!(restored.draft_flag(14));assert!(!restored.connected());assert!(!restored.draft_dirty());}
 #[test]fn replay_decodes_contact_count(){let raw=unhex("6f06800400000000008f").unwrap();let d=serde_json::json!({"schema":"ls16-replay-v1","observations":[{"id":"x","name":"screen","request_hex":"6f06700100008f","response_hex":hex(&raw),"response_sha256":hash(&raw)}]});let h=History::from_bytes(&serde_json::to_vec(&d).unwrap()).unwrap();assert_eq!(h.coverage().interpreted,1);assert!(matches!(h.view(0).unwrap().parsed.value,Ext::ContactCount(0)));}
 #[test]fn all_ten_virtual_gets(){let mut c=Controller::default();c.connect().unwrap();for k in kinds(){c.query(*k).unwrap();}for k in [ScreenGet::Mask,ScreenGet::Raise,ScreenGet::Aod]{c.query_screen(k).unwrap();}}
}
#[cfg(test)]mod h008c_tests{
 use super::*;
 use ls16_device_model::studio::ScreenMode;
 #[test]fn wrist_is_virtual_only(){let mut c=Controller::default();c.switch(Mode::Replay);assert!(c.wrist_raise().is_err());}
 #[test]fn controller_wrist_and_aod(){let mut c=Controller::default();c.connect().unwrap();c.access(60,true).unwrap();c.screen_preset(ScreenProfile::Normal).unwrap();c.set_draft_flag(24,true).unwrap();c.apply(None).unwrap();c.disconnect().unwrap();c.display(true).unwrap();assert_eq!(c.studio.screen_mode(),ScreenMode::Ambient);assert!(c.wrist_raise().unwrap());c.advance(5).unwrap();assert_eq!(c.studio.screen_mode(),ScreenMode::Ambient);}
 #[test]fn private_packet_text_redacts_id(){let tx=unhex("6f02700100008f").unwrap();let rx=unhex("6f02800c005445535449443030303030308f").unwrap();let p=PacketView{source:"HISTORICO / REPLAY",request:tx.clone(),response:rx.clone(),hash:hash(&rx),parsed:interpret(&tx,&rx).unwrap(),provenance:transport::Source::Historical{archive_sha256:String::new(),pinned:false,observation_id:"fixture".into(),response_sha256:hash(&rx)}};let s=packet_text(&p);assert!(s.contains("privados ocultados"));assert!(!s.contains(&hex(&rx)));assert!(!s.contains(&p.hash));}
 #[test]fn private_packet_text_redacts_profile(){let tx=unhex("6f30700100008f").unwrap();let rx=unhex("6f30800500011eaa34128f").unwrap();let p=PacketView{source:"HISTORICO / REPLAY",request:tx.clone(),response:rx.clone(),hash:hash(&rx),parsed:interpret(&tx,&rx).unwrap(),provenance:transport::Source::Historical{archive_sha256:String::new(),pinned:false,observation_id:"fixture".into(),response_sha256:hash(&rx)}};let s=packet_text(&p);assert!(s.contains("privados ocultados"));assert!(!s.contains("PrivateUserProfile"));assert!(!s.contains(&hex(&rx)));}
}
pub mod transitions;

pub mod callbacks;

pub mod energy;

#[cfg(test)]mod r02_regression {
 use super::*;
 #[test]fn reject_foreign_session_in_controller(){
  let mut c=Controller::default();c.connect().unwrap();
  let mut other=Studio::default();other.connect().unwrap();
  c.studio=other;
  assert!(c.query(Kind::Battery).is_err(),"foreign token must not read a different Studio instance");
  assert!(c.packet.is_none());
 }
 #[test]fn reject_stale_token_after_external_reconnect(){
  let mut c=Controller::default();c.connect().unwrap();
  c.studio.disconnect();c.studio.connect().unwrap();
  assert!(c.query_screen(ScreenGet::Mask).is_err(),"stale token must not query reconnected model");
  assert!(c.packet.is_none());
 }
}

mod h009;
pub use ls16_config_transactions_h009::{Control as ConfigControl,Outcome as ConfigOutcome,ResultState as ConfigResult};

mod h010;
pub use h010::{HistoryCheck,HistoryDemo};

pub mod h012;
