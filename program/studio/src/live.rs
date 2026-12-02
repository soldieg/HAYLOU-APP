//! Real-device, read-only BLE session. No synthetic values, SET, DFU, pairing, or flash commands.
use btleplug::{api::{Central,CharPropFlags,Characteristic,Manager as _,Peripheral as _,ScanFilter,ValueNotification,WriteType},platform::{Manager,Peripheral}};
use futures::{Stream,StreamExt};
use ls16_protocol_model::{Kind,Data,interpret};
use ls16_protocol_extended::{Kind as XKind,Value as XValue,interpret as xinterpret};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{collections::BTreeMap,fs,io::Write,path::{Path,PathBuf},pin::Pin,sync::{Arc,atomic::{AtomicBool,Ordering},mpsc::Sender},time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
use uuid::Uuid;
use crate::discovery::{Found,Support};

const VENDOR:Uuid=Uuid::from_u128(0x0000600600001000800000805f9b34fb);
const TX:Uuid=Uuid::from_u128(0x0000800100001000800000805f9b34fb);
const ACK:Uuid=Uuid::from_u128(0x0000800200001000800000805f9b34fb);
const DIS:Uuid=Uuid::from_u128(0x0000180a00001000800000805f9b34fb);
const BAS:Uuid=Uuid::from_u128(0x0000180f00001000800000805f9b34fb);
const MODEL:&str="LS16002";
const VERSION:&str="V1.0.0R0.8T0.9H0.0B45";
type StreamBox=Pin<Box<dyn Stream<Item=ValueNotification>+Send>>;
type R<T>=Result<T,&'static str>;
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Reading{Text(String),Number(u32),Percent(u32),Seconds(u32),Kilobytes(u32),Flag(bool),Metric(bool),Hour24(bool),Hex(u32),Count(usize)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum State{Idle,Locating,Connecting,Connected,Disconnecting,Disconnected,Uncertain}
#[derive(Clone,Debug)]
pub struct Log{pub ms:u64,pub direction:&'static str,pub operation:&'static str,pub opcode:Option<u16>,pub selector:Option<u8>,pub bytes:usize,pub result:&'static str}
impl Log{
 fn json(&self)->Value{json!({"relative_ms":self.ms,"direction":self.direction,"operation":self.operation,"opcode":self.opcode,"selector":self.selector,"byte_count":self.bytes,"result":self.result})}
}
#[derive(Debug)]
pub enum Event{State(State),Field(&'static str,Reading),Log(Log),Done(&'static str)}
#[derive(Clone,Copy)]
enum Query{Base(Kind),Extended(XKind),WatchfaceStorage,ProtocolVersion,AlbumStorage,MapsStorage,MusicStorage,WatchfaceVersion}
impl Query{
 fn frame(self)->[u8;7]{match self{Self::Base(k)=>k.request().expect("fixed GET"),Self::Extended(k)=>k.request(),Self::WatchfaceStorage=>[0x6f,0x41,0x70,1,0,15,0x8f],Self::ProtocolVersion=>[0x6f,0x41,0x70,1,0,9,0x8f],Self::AlbumStorage=>[0x6f,0x41,0x70,1,0,4,0x8f],Self::MapsStorage=>[0x6f,0x41,0x70,1,0,14,0x8f],Self::MusicStorage=>[0x6f,0x41,0x70,1,0,3,0x8f],Self::WatchfaceVersion=>[0x6f,0x41,0x70,1,0,10,0x8f]}}
 fn id(self)->&'static str{match self{
 Self::Base(k)=>match k{Kind::Model=>"model",Kind::Firmware=>"firmware",Kind::Battery=>"battery",Kind::Brightness=>"brightness",Kind::Duration=>"duration",Kind::Units=>"units",Kind::TimeFormat=>"time_format",Kind::BatteryState=>"battery_state",Kind::Capabilities=>"capabilities",Kind::WatchfaceId=>"watchface_id",Kind::WatchfaceList=>"watchface_count",Kind::HeartRateInterval=>"heart_interval",Kind::HeartRateAlarm=>"heart_alarm",Kind::FeatureMask=>"feature_mask",_=>"unsupported"},
 Self::Extended(k)=>match k{XKind::DeviceInfoB45=>"module_metadata",XKind::FaceStyles=>"face_styles",XKind::Language=>"language",XKind::SupportedLanguages=>"language_list",XKind::BluetoothIndicator=>"bt_indicator",XKind::Raise=>"raise",XKind::Aod=>"aod",XKind::ReminderCounts=>"reminder_counts",XKind::SocialMask=>"social_mask",_=>"unsupported"},Self::WatchfaceStorage=>"watchface_storage",Self::ProtocolVersion=>"protocol_version",Self::AlbumStorage=>"album_storage",Self::MapsStorage=>"maps_storage",Self::MusicStorage=>"music_storage",Self::WatchfaceVersion=>"watchface_version"}}
}
const IDENTITY:[Query;2]=[Query::Base(Kind::Model),Query::Base(Kind::Firmware)];
// All these exact read-only frames were observed in the local V12 capture corpus.
// No private profile, account, GPS/location, activity/history, serial, contacts or medical samples.
const EXTRA:[Query;28]=[
 Query::Base(Kind::Battery),Query::Base(Kind::Brightness),Query::Base(Kind::Duration),Query::Base(Kind::Units),Query::Base(Kind::TimeFormat),
 Query::Base(Kind::BatteryState),Query::Base(Kind::Capabilities),Query::Base(Kind::WatchfaceId),Query::Base(Kind::WatchfaceList),
 Query::Base(Kind::HeartRateInterval),Query::Base(Kind::HeartRateAlarm),Query::Base(Kind::FeatureMask),
 Query::Extended(XKind::DeviceInfoB45),Query::Extended(XKind::FaceStyles),Query::Extended(XKind::Language),Query::Extended(XKind::SupportedLanguages),
 Query::Extended(XKind::BluetoothIndicator),Query::Extended(XKind::Raise),Query::Extended(XKind::Aod),Query::Extended(XKind::ReminderCounts),Query::Extended(XKind::SocialMask),
 Query::WatchfaceStorage,Query::ProtocolVersion,Query::AlbumStorage,Query::MapsStorage,Query::MusicStorage,Query::WatchfaceVersion,
 // Re-read battery at the end to observe actual latest value.
 Query::Base(Kind::Battery)
];
fn allowed(q:Query)->bool{let f=q.frame();f[0]==0x6f&&f[2]==0x70&&f[3..5]==[1,0]&&f[6]==0x8f&&IDENTITY.iter().chain(EXTRA.iter()).any(|x|x.frame()==f)}
fn text_field(b:&[u8])->Option<String>{
 if b.is_empty()||b.len()>80{return None}
 let s=std::str::from_utf8(b).ok()?.trim_end_matches('\0').trim();
 if s.is_empty()||!s.chars().all(|c|c.is_ascii_graphic()||c==' '){return None}
 Some(s.to_owned())
}
pub fn shareable_version(s:&str)->bool{
 let s=s.strip_prefix('V').or_else(||s.strip_prefix('v')).unwrap_or(s);
 !s.is_empty()&&s.len()<=40&&s.as_bytes()[0].is_ascii_digit()&&s.bytes().all(|b|b.is_ascii_digit()||b".-+_VRTHBvrthb".contains(&b))
}
fn fields(q:Query,rx:&[u8])->R<Vec<(&'static str,Reading)>>{
 let tx=q.frame();let id=q.id();
 let mut v=Vec::new();
 match q{
 Query::Base(k)=>{let d=interpret(&tx,rx).map_err(|_|"invalid_response")?.value;
 match d{
 Data::Text(s) if matches!(k,Kind::Model|Kind::Firmware)=>{let s=text_field(s.as_bytes()).ok_or("invalid_response")?;v.push((id,Reading::Text(s)))},
 Data::Number(n)=>{let x=match k{Kind::Battery|Kind::Brightness=>Reading::Percent(n),Kind::Duration=>Reading::Seconds(n),_=>Reading::Number(n)};v.push((id,x))},
 Data::UnitMetric(x)=>v.push((id,Reading::Metric(x))),
 Data::Hour24(x)=>v.push((id,Reading::Hour24(x))),
 Data::BatteryState{percent,charging,saving}=>{v.push(("battery",Reading::Percent(percent.into())));v.push(("charging",Reading::Flag(charging)));v.push(("saving",Reading::Flag(saving)));},
 Data::Capabilities{words}=>{v.push(("capability_word_1",Reading::Hex(words[0])));v.push(("capability_word_2",Reading::Hex(words[1])));},
 Data::Watchfaces{ids,residual}=>{v.push((id,Reading::Count(ids.len())));if !residual.is_empty(){v.push(("unparsed_watchface_bytes",Reading::Count(residual.len())));}},
 Data::HeartAlarm{upper,lower,enabled}=>{v.push(("heart_alarm",Reading::Flag(enabled)));v.push(("heart_alarm_upper",Reading::Number(upper.into())));v.push(("heart_alarm_lower",Reading::Number(lower.into())));},
 Data::Mask{raw,..}=>{v.push((id,Reading::Hex(raw)));v.push(("energy_bit_11",Reading::Flag(raw&(1<<11)!=0)));},
 Data::Empty=>return Err("empty_response"),_=>return Err("uninterpreted_response")
 }},
 Query::Extended(_)=>{let d=xinterpret(&tx,rx).map_err(|_|"invalid_response")?;
 match d.value{
 XValue::Modules(m)=>{v.push((id,Reading::Count(m.words.len())));},
 XValue::FaceStyles{codes}=>v.push((id,Reading::Text(codes.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(", ")))),
 XValue::LanguageCode(n)=>v.push((id,Reading::Number(n.into()))),
 XValue::LanguageListUnresolved(_)=>return Err("uninterpreted_response"),
 XValue::Indicator(b)=>v.push((id,Reading::Flag(b))),
 XValue::Feature{enabled,..}=>v.push((id,Reading::Flag(enabled))),
 XValue::ReminderCounts{reminders,alarms}=>{v.push(("reminder_count",Reading::Number(reminders.into())));v.push(("alarm_count",Reading::Number(alarms.into())));},
 XValue::SocialMask{set_bits,..}=>v.push(("social_mask",Reading::Number(set_bits))),
 _=>return Err("uninterpreted_response")
 }},
 Query::WatchfaceStorage=>{
  // Ported from the V12 collector's rev38_watchface_storage_strict_sdk_tlv contract.
  if !ls16_protocol_replay::frame(rx,0x80)||rx[1]!=0x41{return Err("invalid_response")}
  let mut body=&rx[5..rx.len()-1];if body.is_empty(){return Err("empty_response")}
  let mut result=None;
  while !body.is_empty(){
   if body.len()<2{return Err("invalid_response")}
   let k=body[0];let n=body[1] as usize;
   let value=body.get(2..2+n).ok_or("invalid_response")?;body=&body[2+n..];
   if k==15{if result.is_some()||!(1..=4).contains(&n){return Err("invalid_response")}let mut b=[0u8;4];b[..n].copy_from_slice(value);let x=u32::from_le_bytes(b);if x>i32::MAX as u32{return Err("invalid_response")}result=Some(x)}
  }
  v.push((id,Reading::Kilobytes(result.ok_or("uninterpreted_response")?)));
 },
 Query::ProtocolVersion|Query::AlbumStorage|Query::MapsStorage|Query::MusicStorage|Query::WatchfaceVersion=>{
  if !ls16_protocol_replay::frame(rx,0x80)||rx[1]!=0x41{return Err("invalid_response")}
  return Err(if rx.len()==6{"empty_response"}else{"uninterpreted_response"})
 }
 }
 if v.is_empty(){Err("uninterpreted_response")}else{Ok(v)}
}
struct Session{out:Sender<Event>,clock:Instant,cancel:Arc<AtomicBool>}
impl Session{
 fn state(&self,x:State){let _=self.out.send(Event::State(x));}
 fn field(&self,k:&'static str,v:Reading){let _=self.out.send(Event::Field(k,v));}
 fn log(&self,direction:&'static str,operation:&'static str,opcode:Option<u16>,selector:Option<u8>,bytes:usize,result:&'static str){let _=self.out.send(Event::Log(Log{ms:self.clock.elapsed().as_millis().min(u128::from(u64::MAX)) as u64,direction,operation,opcode,selector,bytes,result}));}
 fn check(&self)->R<()>{if self.cancel.load(Ordering::Relaxed){Err("cancelled")}else{Ok(())}}
}
async fn bounded<T,E>(secs:u64,f:impl std::future::Future<Output=Result<T,E>>)->R<T>{
 tokio::time::timeout(Duration::from_secs(secs),f).await.map_err(|_|"timeout")?.map_err(|_|"transport_error")
}
#[cfg(windows)]
fn lock()->R<fs::File>{
 use std::os::windows::fs::OpenOptionsExt;
 fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).share_mode(0).open(std::env::temp_dir().join("haylou-ls16-collector.lock")).map_err(|_|"exclusive_reader_busy")
}
#[cfg(not(windows))]
fn lock()->R<fs::File>{Err("unsupported_platform")}
async fn locate(target:&Found,s:&Session)->R<Peripheral>{
 s.state(State::Locating);
 let manager=bounded(8,Manager::new()).await?;
 let adapters=bounded(8,manager.adapters()).await?;
 if adapters.is_empty()||adapters.len()>4{return Err("adapter_unavailable")}
 let mut found=Vec::new();
 for a in adapters{
  s.check()?;bounded(8,a.start_scan(ScanFilter::default())).await?;
  tokio::time::sleep(Duration::from_secs(5)).await;
  let observed=bounded(8,a.peripherals()).await;
  bounded(5,a.stop_scan()).await?;
  for p in observed?{
   if p.address().to_string().eq_ignore_ascii_case(&target.address){
    let prop=bounded(5,p.properties()).await?.ok_or("advertisement_changed")?;
    if prop.local_name.as_deref()!=Some(target.label.as_str()){return Err("advertisement_changed")}
    found.push(p);
   }
  }
 }
 if found.len()!=1{return Err("target_not_unique")}Ok(found.remove(0))
}
fn characteristic(p:&Peripheral,service:Uuid,id:Uuid)->Option<Characteristic>{
 let mut f=p.characteristics().into_iter().filter(|c|c.uuid==id&&c.service_uuid==service);
 let first=f.next()?;if f.next().is_some(){None}else{Some(first)}
}
fn short_uuid(x:u16)->Uuid{Uuid::from_u128(((x as u128)<<96)|0x00001000800000805f9b34fb)}
async fn standard(p:&Peripheral,s:&Session)->R<()>{
 for (service,id,key) in [(DIS,0x2a24,"standard_model"),(DIS,0x2a26,"standard_firmware"),(DIS,0x2a27,"hardware_revision"),(DIS,0x2a28,"software_revision"),(DIS,0x2a29,"manufacturer"),(BAS,0x2a19,"battery")]{
  s.check()?;
  let Some(c)=characteristic(p,service,short_uuid(id))else{continue};
  if !c.properties.contains(CharPropFlags::READ){continue}
  if !bounded(5,p.is_connected()).await?{return Err("link_lost")}
  s.log("pc_to_watch",key,Some(id),None,0,"read_requested");
  match bounded(5,p.read(&c)).await{
   Ok(b)=>{let reading=if id==0x2a19{match b.as_slice(){[n] if *n<=100=>Some(Reading::Percent((*n).into())),_=>None}}else{text_field(&b).map(Reading::Text)};
    s.log("watch_to_pc",key,Some(id),None,b.len(),if reading.is_some(){"validated"}else{"invalid_response"});
    if let Some(x)=reading{s.field(key,x)}
   },
   Err(e)=>s.log("pc_to_watch",key,Some(id),None,0,e)
  }
 }
 Ok(())
}
async fn get(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,q:Query,s:&Session)->R<Vec<(&'static str,Reading)>>{
 s.check()?;if !allowed(q)||!bounded(5,p.is_connected()).await?{return Err("link_or_allowlist_failure")}
 let f=q.frame();let id=q.id();let op=Some(f[1].into());let sel=Some(f[5]);
 // Drain stale notifications; never associate an old frame with the next request.
 let mut quiet=false;
 for _ in 0..128{
  match tokio::time::timeout(Duration::from_millis(100),stream.next()).await{
   Err(_)=>{quiet=true;break},Ok(None)=>return Err("notification_stream_ended"),
   Ok(Some(n))=>s.log("watch_to_pc","unassociated_notification",None,None,n.value.len(),"discarded")
  }
 }
 if !quiet{return Err("notification_queue_busy")}
 s.log("pc_to_watch",id,op,sel,f.len(),"get_requested");
 if let Err(e)=bounded(5,p.write(tx,&f,WriteType::WithoutResponse)).await{s.log("pc_to_watch",id,op,sel,f.len(),e);return Err(e)}
 s.log("pc_to_watch",id,op,sel,f.len(),"transport_accepted");
 tokio::time::sleep(Duration::from_millis(200)).await;
 s.log("pc_to_watch","transport_ack",op,sel,1,"write_requested");
 if let Err(e)=bounded(5,p.write(ack,&[3],WriteType::WithoutResponse)).await{s.log("pc_to_watch","transport_ack",op,sel,1,e);return Err(e)}
 s.log("pc_to_watch","transport_ack",op,sel,1,"transport_accepted");
 let deadline=tokio::time::Instant::now()+Duration::from_millis(3800);
 let mut matches=Vec::new();let mut count=0;
 loop{
  match tokio::time::timeout_at(deadline,stream.next()).await{
   Err(_)=>break,Ok(None)=>return Err("notification_stream_ended"),
   Ok(Some(n))=>{count+=1;if count>128||n.value.len()>4096{return Err("response_limit")}
    let candidate=n.uuid==ACK&&n.value.len()>=2&&n.value[0]==0x6f&&n.value[1]==f[1];
    s.log("watch_to_pc",if candidate{id}else{"unassociated_notification"},if candidate{op}else{None},if candidate{sel}else{None},n.value.len(),if candidate{"candidate"}else{"discarded"});
    if candidate{matches.push(n.value)}
   }
  }
  if tokio::time::Instant::now()>=deadline{break}
 }
 if matches.len()!=1{let e=if matches.is_empty(){"no_response"}else{"ambiguous_response"};s.log("watch_to_pc",id,op,sel,0,e);return Err(e)}
 let v=fields(q,&matches[0]);
 s.log("watch_to_pc",id,op,sel,matches[0].len(),match &v{Ok(_)=>"validated",Err(e)=>*e});
 v
}
async fn vendor(p:&Peripheral,s:&Session)->R<()>{
 let tx=characteristic(p,VENDOR,TX).ok_or("vendor_characteristic_absent")?;
 let ack=characteristic(p,VENDOR,ACK).ok_or("vendor_characteristic_absent")?;
 if !tx.properties.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE)||!ack.properties.contains(CharPropFlags::WRITE_WITHOUT_RESPONSE)||!ack.properties.intersects(CharPropFlags::NOTIFY|CharPropFlags::INDICATE){return Err("vendor_characteristic_absent")}
 let mut stream=bounded(5,p.notifications()).await?;
 bounded(8,p.subscribe(&ack)).await?;s.log("pc_to_watch","subscribe_ack",Some(0x8002),None,0,"transport_accepted");
 let result=async{
  for (i,q) in IDENTITY.into_iter().enumerate(){
   let rows=get(p,&tx,&ack,&mut stream,q,s).await?;
   for (k,v) in &rows{s.field(k,v.clone())}
   let expected=if i==0{MODEL}else{VERSION};
   if !rows.iter().any(|(_,v)|matches!(v,Reading::Text(x) if x==expected)){return Err("model_or_firmware_not_validated")}
  }
  for q in EXTRA{
   s.check()?;
   match get(p,&tx,&ack,&mut stream,q,s).await{
    Ok(rows)=>for(k,v)in rows{s.field(k,v)},
    Err("empty_response"|"invalid_response"|"uninterpreted_response"|"no_response"|"ambiguous_response")=>{},
    Err(e)=>return Err(e)
   }
  }
  Ok(())
 }.await;
 drop(stream);let close=bounded(5,p.unsubscribe(&ack)).await;s.log("pc_to_watch","unsubscribe_ack",Some(0x8002),None,0,if close.is_ok(){"transport_accepted"}else{"cleanup_unconfirmed"});
 if close.is_err(){return Err("cleanup_unconfirmed")}result
}
async fn run(target:&Found,s:&Session)->R<()>{
 let _guard=lock()?;
 let p=locate(target,s).await?;s.check()?;
 if bounded(5,p.is_connected()).await?{return Err("existing_connection")}
 s.state(State::Connecting);s.log("pc_to_watch","connect",None,None,0,"requested");
 if bounded(15,p.connect()).await.is_err(){s.state(State::Uncertain);s.log("pc_to_watch","connect",None,None,0,"connection_unconfirmed");return Err("connection_unconfirmed")}
 s.state(State::Connected);s.log("pc_to_watch","connect",None,None,0,"connected");
 let result=async{
  bounded(12,p.discover_services()).await?;
  s.log("watch_to_pc","gatt_service_discovery",None,None,0,"completed");
  s.field("service_count",Reading::Count(p.services().len()));
  s.field("characteristic_count",Reading::Count(p.characteristics().len()));
  standard(&p,s).await?;
  if target.support==Support::Ls16{vendor(&p,s).await?}
  Ok(())
 }.await;
 s.state(State::Disconnecting);s.log("pc_to_watch","disconnect",None,None,0,"requested");
 let closed=bounded(10,p.disconnect()).await.is_ok()&&matches!(bounded(5,p.is_connected()).await,Ok(false));
 if closed{s.state(State::Disconnected);s.log("pc_to_watch","disconnect",None,None,0,"confirmed");result}else{s.state(State::Uncertain);s.log("pc_to_watch","disconnect",None,None,0,"cleanup_unconfirmed");Err("cleanup_unconfirmed")}
}
pub fn spawn(target:Found,out:Sender<Event>,cancel:Arc<AtomicBool>){
 std::thread::spawn(move||{
  let s=Session{out,clock:Instant::now(),cancel};
  let r=match tokio::runtime::Builder::new_current_thread().enable_all().build(){Ok(rt)=>rt.block_on(run(&target,&s)),Err(_)=>Err("runtime_unavailable")};
  let _=s.out.send(Event::Done(r.err().unwrap_or("completed")));
 });
}
pub fn history(model:&str)->Option<(&'static str,&'static str)>{
 if model.ends_with("(LS16)"){Some(("B45","official OTA"))}
 else if model.ends_with("(LS05)"){Some(("V001947","community corroborated OTA"))}
 else if model.ends_with("(LS11)"){Some(("4.21","official OTA"))}
 else{None}
}
fn known_version<'a>(values:&'a BTreeMap<&'static str,Reading>)->Option<&'a str>{
 ["firmware","standard_firmware"].into_iter().find_map(|k|match values.get(k){Some(Reading::Text(x)) if shareable_version(x)=>Some(x.as_str()),_=>None})
}
pub fn safe_model(target:&Found)->&str{if target.support==Support::Unknown{"Haylou (unidentified model)"}else{target.model.as_str()}}
fn crc32(b:&[u8])->u32{let mut c=!0u32;for &v in b{c^=u32::from(v);for _ in 0..8{c=(c>>1)^(if c&1!=0{0xedb88320}else{0});}}!c}
fn zip_pair(files:&[(&str,&[u8])])->Vec<u8>{
 let mut zip=Vec::new();let mut central=Vec::new();
 fn u16w(b:&mut Vec<u8>,x:u16){b.extend(x.to_le_bytes())}
 fn u32w(b:&mut Vec<u8>,x:u32){b.extend(x.to_le_bytes())}
 for &(name,data) in files{
  let n=name.as_bytes();let offset=zip.len() as u32;let crc=crc32(data);let len=data.len() as u32;
  u32w(&mut zip,0x04034b50);for x in [20,0,0,0,33]{u16w(&mut zip,x)};for x in [crc,len,len]{u32w(&mut zip,x)};u16w(&mut zip,n.len() as u16);u16w(&mut zip,0);zip.extend(n);zip.extend(data);
  u32w(&mut central,0x02014b50);for x in [20,20,0,0,0,33]{u16w(&mut central,x)};for x in [crc,len,len]{u32w(&mut central,x)};for x in [n.len() as u16,0,0,0,0]{u16w(&mut central,x)};u32w(&mut central,0);u32w(&mut central,offset);central.extend(n);
 }
 let offset=zip.len() as u32;let size=central.len() as u32;zip.extend(central);u32w(&mut zip,0x06054b50);for x in [0,0,files.len() as u16,files.len() as u16]{u16w(&mut zip,x)};u32w(&mut zip,size);u32w(&mut zip,offset);u16w(&mut zip,0);zip
}
pub fn export(root:&Path,target:&Found,values:&BTreeMap<&'static str,Reading>,log:&[Log])->R<PathBuf>{
 if log.is_empty(){return Err("no_communication")}
 // Only metadata produced by fixed code. Never serialize raw BLE frames, OS data,
 // advertised names, addresses, user settings or health measurements.
 if log.len()>10000{return Err("log_limit")}
 let mut bin=b"HAYLOG\x01".to_vec();bin.extend((log.len() as u32).to_le_bytes());
 for r in log{
  bin.extend(r.ms.to_le_bytes());bin.extend(r.opcode.unwrap_or(u16::MAX).to_le_bytes());bin.push(r.selector.unwrap_or(255));bin.extend((r.bytes as u32).to_le_bytes());
  for t in [r.direction,r.operation,r.result]{bin.push(t.len() as u8);bin.extend(t.as_bytes())}
 }
 let digest=format!("{:x}",Sha256::digest(&bin));
 let v=json!({"schema":"haylou-communication-metadata-v1","model":safe_model(target),"firmware":known_version(values),
  "latest_collected_ota":history(&target.model).map(|x|x.0),"source":"direct_selected_device_ble_session","firmware_dump":false,
  "binary_format":"HAYLOG v1 communication metadata, not firmware","binary_sha256":digest,"communication":log.iter().map(Log::json).collect::<Vec<_>>()});
 fs::create_dir_all(root).map_err(|_|"export_failed")?;
 let stamp=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|"export_failed")?.as_nanos();
 let dir=root.join(format!("session-{stamp}"));let stage=root.join(format!(".staging-{stamp}"));
 let meta=serde_json::to_vec_pretty(&v).map_err(|_|"export_failed")?;
 let archive=zip_pair(&[("communication.bin",&bin),("communication.json",&meta)]);
 fs::create_dir(&stage).map_err(|_|"export_failed")?;
 let result=(||->R<()>{for(name,bytes)in [("communication.bin",bin),("communication.json",meta),("communication.zip",archive)]{
  let mut f=fs::OpenOptions::new().write(true).create_new(true).open(stage.join(name)).map_err(|_|"export_failed")?;
  f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|_|"export_failed")?;
 }fs::rename(&stage,&dir).map_err(|_|"export_failed")?;Ok(())})();
 if result.is_err(){let _=fs::remove_dir_all(&stage);}result?;Ok(dir)
}
fn pct(s:&str)->String{s.bytes().map(|b|if b.is_ascii_alphanumeric()||b"-_.~".contains(&b){(b as char).to_string()}else{format!("%{b:02X}")}).collect()}
pub fn issue_report(target:&Found,values:&BTreeMap<&'static str,Reading>,log:&[Log])->String{
 let mut text=format!("## Device support report / Relatório de suporte\n\n- Model: {}\n- Firmware: {}\n- Latest collected OTA: {}\n- Source: direct selected-device BLE read\n- Physical firmware dump: **not available**\n- Communication events: {}\n- Application: Haylou Studio Universal 0.4.0\n\nTechnical communication metadata only (no raw payload, addresses, user data or operating-system details).\n\n",safe_model(target),known_version(values).unwrap_or("unknown"),history(&target.model).map(|x|x.0).unwrap_or("unknown"),log.len());
 text.push_str("| relative ms | direction | operation | opcode | selector | bytes | result |\n|---:|---|---|---|---|---:|---|\n");
 for r in log.iter().take(160){text.push_str(&format!("| {} | {} | {} | {} | {} | {} | {} |\n",r.ms,r.direction,r.operation,r.opcode.map(|x|format!("0x{x:02X}")).unwrap_or_else(||"-".into()),r.selector.map(|x|format!("0x{x:02X}")).unwrap_or_else(||"-".into()),r.bytes,r.result))}
 if log.len()>160{text.push_str("\nOnly the first 160 events are included here; the full reviewed communication.zip can be attached manually.\n");}
 text.push_str("\nBIN and JSON are communication metadata, not a firmware dump. No proprietary firmware is uploaded by this report.\n");text
}
pub fn submit_issue(target:Found,values:BTreeMap<&'static str,Reading>,log:Vec<Log>,sender:Sender<Result<String,&'static str>>){
 std::thread::spawn(move||{
  let result=(||->R<String>{
   use std::process::{Command,Stdio};
   use std::io::Read;
   let body=issue_report(&target,&values,&log);
   let title=format!("[Device support] {}",safe_model(&target));
   let mut command=Command::new("gh");
   command.args(["issue","create","--repo","soldieg/HAYLOU-APP","--title",&title,"--body",&body]).env("GH_PROMPT_DISABLED","1").env("GH_HOST","github.com").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
   #[cfg(windows)]{use std::os::windows::process::CommandExt;command.creation_flags(0x08000000);}
   let mut child=command.spawn().map_err(|_|"github_cli_unavailable")?;
   let deadline=Instant::now()+Duration::from_secs(45);
   loop{
    match child.try_wait(){Ok(Some(status))=>{
     if !status.success(){return Err("github_submission_failed")}
     let mut url=String::new();child.stdout.take().ok_or("github_submission_uncertain")?.take(1024).read_to_string(&mut url).map_err(|_|"github_submission_uncertain")?;
     let url=url.trim();let prefix="https://github.com/soldieg/HAYLOU-APP/issues/";
     if !url.strip_prefix(prefix).is_some_and(|x|!x.is_empty()&&x.bytes().all(|b|b.is_ascii_digit())){return Err("github_submission_uncertain")}
     return Ok(url.to_owned())
    },Ok(None)=>{},Err(_)=>return Err("github_submission_uncertain")}
    if Instant::now()>=deadline{let _=child.kill();let _=child.wait();return Err("github_submission_uncertain")}
    std::thread::sleep(Duration::from_millis(100));
   }
  })();
  let _=sender.send(result);
 });
}
pub fn issue_url(target:&Found,values:&BTreeMap<&'static str,Reading>)->String{
 let model=safe_model(target);let fw=known_version(values).unwrap_or("unknown");
 let source=format!("Direct BLE read; firmware dump NOT available. Latest collected OTA: {}. Attach the reviewed communication.zip containing communication.json and communication.bin if available. These are metadata, not firmware.",history(&target.model).map(|x|x.0).unwrap_or("unknown"));
 format!("https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml&title={}&model={}&firmware={}&source={}",pct(&format!("[Device support] {model}")),pct(model),pct(fw),pct(&source))
}
pub fn selfcheck()->bool{
 EXTRA.iter().chain(IDENTITY.iter()).all(|q|allowed(*q))&&history("Solar (LS05)").is_some()&&history("Unknown").is_none()
}
#[cfg(test)]mod tests{
 use super::*;
 fn rx(q:Query,b:&[u8])->Vec<u8>{let mut r=vec![0x6f,q.frame()[1],0x80];r.extend((b.len() as u16).to_le_bytes());r.extend(b);r.push(0x8f);r}
 #[test]fn safe_get_plan(){assert!(selfcheck());assert!(!allowed(Query::Extended(XKind::DeviceId)));assert!(!allowed(Query::Extended(XKind::UserProfile)));assert!(!allowed(Query::Base(Kind::WeatherAmbiguous)));}
 #[test]fn actual_decoders(){let q=Query::Base(Kind::Brightness);assert_eq!(fields(q,&rx(q,&[73])).unwrap(),vec![("brightness",Reading::Percent(73))]);assert!(fields(q,&rx(q,&[101])).is_err());assert!(fields(q,&rx(q,&[])).is_err());}
 #[test]fn mask_partial(){let q=Query::Extended(XKind::Raise);assert_eq!(fields(q,&rx(q,&[0,0x40,0,0])).unwrap()[0],("raise",Reading::Flag(true)));}
 #[test]fn storage_strict(){let q=Query::WatchfaceStorage;assert_eq!(fields(q,&rx(q,&[15,2,0x34,0x12])).unwrap(),vec![("watchface_storage",Reading::Kilobytes(4660))]);assert!(fields(q,&rx(q,&[15,1,0,15,1,1])).is_err());assert!(fields(q,&rx(q,&[])).is_err());assert!(fields(q,&rx(q,&[14,1,1])).is_err());}
 #[test]fn no_fabricated_storage(){let q=Query::MusicStorage;assert_eq!(fields(q,&rx(q,&[])),Err("empty_response"));assert_eq!(fields(q,&rx(q,&[3,1,4])),Err("uninterpreted_response"));}
 #[test]fn zip_metadata(){let b=zip_pair(&[("communication.bin",b"hello"),("communication.json",b"{}")]);assert_eq!(&b[..4],b"PK\x03\x04");assert_eq!(&b[b.len()-22..b.len()-18],b"PK\x05\x06");assert_eq!(crc32(b"123456789"),0xcbf43926);}
 #[test]fn standard_uuid(){assert_eq!(short_uuid(0x2a26).to_string(),"00002a26-0000-1000-8000-00805f9b34fb");}
 #[test]fn version_filter(){assert!(shareable_version(VERSION));assert!(shareable_version("4.21"));assert!(!shareable_version("Alice@home"));assert!(!shareable_version("PrivateName123"));}
 #[test]fn private_export(){let t=Found{label:"Haylou Alice".into(),model:"Haylou".into(),support:Support::Unknown,address:"02:00:00:00:00:16".into()};let mut v=BTreeMap::new();v.insert("standard_firmware",Reading::Text("4.21".into()));v.insert("manufacturer",Reading::Text("secret-user".into()));let l=vec![Log{ms:42,direction:"pc_to_watch",operation:"battery",opcode:Some(8),selector:Some(0),bytes:7,result:"get_requested"}];
 let root=std::env::temp_dir().join(format!("haylou-live-test-{}",std::process::id()));let d=export(&root,&t,&v,&l).unwrap();let j=fs::read_to_string(d.join("communication.json")).unwrap();assert!(!j.contains("Alice")&&!j.contains("02:00")&&!j.contains("secret-user"));assert_eq!(serde_json::from_str::<Value>(&j).unwrap()["firmware_dump"],false);assert!(fs::read(d.join("communication.bin")).unwrap().starts_with(b"HAYLOG\x01"));assert!(!issue_url(&t,&v).contains("Alice"));let report=issue_report(&t,&v,&l);assert!(!report.contains("Alice")&&!report.contains("secret-user")&&!report.contains("02:00"));fs::remove_dir_all(root).unwrap();}
}
