//! Real-device BLE session with allowlisted settings and readback. No synthetic values, DFU, pairing, or flash commands.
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
pub enum Reading{Text(String),Number(u32),Percent(u32),Seconds(u32),Kilobytes(u32),Flag(bool),Metric(bool),Hour24(bool),Hex(u32),Count(usize),Ids(Vec<u32>),HeartSample{bpm:u8,unix:u32},Temperature(bool)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum State{Idle,Locating,Connecting,Connected,Disconnecting,Disconnected,Uncertain}
#[derive(Clone,Debug)]
pub struct Log{pub ms:u64,pub direction:&'static str,pub operation:&'static str,pub opcode:Option<u16>,pub selector:Option<u8>,pub bytes:usize,pub result:&'static str}
impl Log{
 fn json(&self)->Value{json!({"relative_ms":self.ms,"direction":self.direction,"operation":self.operation,"opcode":self.opcode,"selector":self.selector,"byte_count":self.bytes,"result":self.result})}
}
#[derive(Debug)]
pub enum Event{State(State),Field(&'static str,Reading),Alarms(Vec<Alarm>),Log(Log),Done(&'static str)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Query{Base(Kind),Extended(XKind),Weather,LatestBpm,AlarmList,WatchfaceStorage,ProtocolVersion,AlbumStorage,MapsStorage,MusicStorage,WatchfaceVersion}
impl Query{
 fn frame(self)->[u8;7]{match self{Self::Base(k)=>k.request().expect("fixed GET"),Self::Extended(k)=>k.request(),Self::Weather=>[0x6f,0x22,0x70,1,0,1,0x8f],Self::LatestBpm=>[0x6f,0x62,0x70,1,0,1,0x8f],Self::AlarmList=>[0x6f,0x9c,0x70,1,0,3,0x8f],Self::WatchfaceStorage=>[0x6f,0x41,0x70,1,0,15,0x8f],Self::ProtocolVersion=>[0x6f,0x41,0x70,1,0,9,0x8f],Self::AlbumStorage=>[0x6f,0x41,0x70,1,0,4,0x8f],Self::MapsStorage=>[0x6f,0x41,0x70,1,0,14,0x8f],Self::MusicStorage=>[0x6f,0x41,0x70,1,0,3,0x8f],Self::WatchfaceVersion=>[0x6f,0x41,0x70,1,0,10,0x8f]}}
 fn id(self)->&'static str{match self{
 Self::Base(k)=>match k{Kind::Model=>"model",Kind::Firmware=>"firmware",Kind::Battery=>"battery",Kind::Brightness=>"brightness",Kind::Duration=>"duration",Kind::Units=>"units",Kind::TimeFormat=>"time_format",Kind::BatteryState=>"battery_state",Kind::Capabilities=>"capabilities",Kind::WatchfaceId=>"watchface_id",Kind::WatchfaceList=>"watchface_count",Kind::HeartRateInterval=>"heart_interval",Kind::HeartRateAlarm=>"heart_alarm",Kind::FeatureMask=>"feature_mask",_=>"unsupported"},
 Self::Extended(k)=>match k{XKind::WorkoutIndicator=>"workout_indicator",XKind::SleepIndicator=>"sleep_indicator",XKind::Sedentary=>"sedentary_schedule",XKind::DeviceInfoB45=>"module_metadata",XKind::FaceStyles=>"face_styles",XKind::Language=>"language",XKind::SupportedLanguages=>"language_list",XKind::BluetoothIndicator=>"bt_indicator",XKind::Raise=>"raise",XKind::Aod=>"aod",XKind::ReminderCounts=>"reminder_counts",XKind::SocialMask=>"social_mask",_=>"unsupported"},Self::Weather=>"weather_unit",Self::LatestBpm=>"latest_bpm",Self::AlarmList=>"alarms",Self::WatchfaceStorage=>"watchface_storage",Self::ProtocolVersion=>"protocol_version",Self::AlbumStorage=>"album_storage",Self::MapsStorage=>"maps_storage",Self::MusicStorage=>"music_storage",Self::WatchfaceVersion=>"watchface_version"}}
}
const IDENTITY:[Query;2]=[Query::Base(Kind::Model),Query::Base(Kind::Firmware)];
const SYNC:[Query;12]=[
 Query::Base(Kind::BatteryState),Query::Base(Kind::Brightness),Query::Base(Kind::Duration),
 Query::Base(Kind::Units),Query::Base(Kind::TimeFormat),Query::Weather,Query::Extended(XKind::Language),
 Query::Base(Kind::FeatureMask),Query::Base(Kind::WatchfaceId),Query::Base(Kind::HeartRateInterval),
 Query::LatestBpm,Query::Base(Kind::Battery),
];
// All these exact read-only frames were observed in the local V12 capture corpus.
// No private profile, account, GPS/location, activity/history, serial, contacts or medical samples.
const EXTRA:[Query;33]=[
 Query::Base(Kind::Battery),Query::Base(Kind::Brightness),Query::Base(Kind::Duration),Query::Base(Kind::Units),Query::Base(Kind::TimeFormat),
 Query::Base(Kind::BatteryState),Query::Base(Kind::Capabilities),Query::Base(Kind::WatchfaceId),Query::Base(Kind::WatchfaceList),
 Query::Base(Kind::HeartRateInterval),Query::Base(Kind::HeartRateAlarm),Query::Base(Kind::FeatureMask),
 Query::Extended(XKind::DeviceInfoB45),Query::Extended(XKind::FaceStyles),Query::Extended(XKind::Language),Query::Extended(XKind::SupportedLanguages),
 Query::Extended(XKind::BluetoothIndicator),Query::Extended(XKind::Raise),Query::Extended(XKind::Aod),Query::Extended(XKind::ReminderCounts),Query::Extended(XKind::SocialMask),
 Query::Extended(XKind::WorkoutIndicator),Query::Extended(XKind::SleepIndicator),Query::Extended(XKind::Sedentary),Query::Weather,Query::LatestBpm,Query::WatchfaceStorage,Query::ProtocolVersion,Query::AlbumStorage,Query::MapsStorage,Query::MusicStorage,Query::WatchfaceVersion,
 // Re-read battery at the end to observe actual latest value.
 Query::Base(Kind::Battery)
];
fn allowed(q:Query)->bool{if !(IDENTITY.iter().chain(EXTRA.iter()).any(|x|*x==q)||q==Query::AlarmList){return false}let f=q.frame();f[0]==0x6f&&f[2]==0x70&&f[3..5]==[1,0]&&f[6]==0x8f&&(IDENTITY.iter().chain(EXTRA.iter()).any(|x|*x==q)||q==Query::AlarmList)}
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
 Data::Watchfaces{ids,residual}=>{v.push((id,Reading::Count(ids.len())));if residual.is_empty(){v.push(("watchface_ids",Reading::Ids(ids.iter().copied().filter(|n|*n>0).collect())));}if !residual.is_empty(){v.push(("unparsed_watchface_bytes",Reading::Count(residual.len())));}},
 Data::HeartAlarm{upper,lower,enabled}=>{v.push(("heart_alarm",Reading::Flag(enabled)));v.push(("heart_alarm_upper",Reading::Number(upper.into())));v.push(("heart_alarm_lower",Reading::Number(lower.into())));},
 Data::Mask{raw,..}=>{v.push((id,Reading::Hex(raw)));v.push(("energy_bit_11",Reading::Flag(raw&(1<<11)!=0)));for (key,bit) in [("pan_vibration",20),("touch_vibration",22),("raise",14),("aod",24),("heart_bit_18",18),("heart_bit_16",16)]{v.push((key,Reading::Flag(raw&(1<<bit)!=0)));}},
 Data::Empty=>return Err("empty_response"),_=>return Err("uninterpreted_response")
 }},
 Query::Extended(_)=>{let d=xinterpret(&tx,rx).map_err(|_|"invalid_response")?;
 match d.value{
 XValue::Modules(m)=>{v.push((id,Reading::Count(m.words.len())));for w in m.words{v.push((w.sdk_name,Reading::Hex(w.word)));}},
 XValue::FaceStyles{codes}=>v.push((id,Reading::Text(codes.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(", ")))),
 XValue::LanguageCode(n)=>v.push((id,Reading::Number(n.into()))),
 XValue::LanguageList{current,default,codes}=>{
  v.push(("language",Reading::Number(current.into())));
  v.push(("language_default",Reading::Number(default.into())));
  v.push(("language_count",Reading::Count(codes.len())));
  v.push(("language_codes",Reading::Ids(codes.into_iter().map(u32::from).collect())));
 },
 XValue::LanguageListUnresolved(_)=>return Err("uninterpreted_response"),
 XValue::Indicator(b)=>v.push((id,Reading::Flag(b))),
 XValue::Sedentary{interval_raw,start,end,pause,pause_start,pause_end,..}=>{
  if [start,end,pause_start,pause_end].iter().all(|t|t[0]<24&&t[1]<60){
   v.push(("sedentary_interval_code",Reading::Number(interval_raw.into())));
   v.push(("sedentary_schedule",Reading::Text(format!("{:02}:{:02} - {:02}:{:02}",start[0],start[1],end[0],end[1]))));
   v.push(("sedentary_pause",Reading::Flag(pause)));
  }else{return Err("uninterpreted_response")}
 },
 XValue::Feature{enabled,..}=>v.push((id,Reading::Flag(enabled))),
 XValue::ReminderCounts{reminders,alarms}=>{v.push(("reminder_count",Reading::Number(reminders.into())));v.push(("alarm_count",Reading::Number(alarms.into())));},
 XValue::SocialMask{set_bits,..}=>v.push(("social_mask",Reading::Number(set_bits))),
 _=>return Err("uninterpreted_response")
 }},
 Query::Weather=>{
  if !ls16_protocol_replay::frame(rx,0x80)||rx[1]!=0x22{return Err("invalid_response")}
  match &rx[5..rx.len()-1]{[1,0]=>v.push((id,Reading::Temperature(true))),[1,1]=>v.push((id,Reading::Temperature(false))),[]=>return Err("empty_response"),_=>return Err("uninterpreted_response")}
 },
 Query::LatestBpm=>{
  if !ls16_protocol_replay::frame(rx,0x80)||rx[1]!=0x62{return Err("invalid_response")}
  match &rx[5..rx.len()-1]{[_,_,a,b,c,d,bpm] if *bpm!=0&&u32::from_le_bytes([*a,*b,*c,*d])!=0=>v.push((id,Reading::HeartSample{bpm:*bpm,unix:u32::from_le_bytes([*a,*b,*c,*d])})),[]=>return Err("empty_response"),_=>return Err("uninterpreted_response")}
 },
 Query::AlarmList=>return Err("uninterpreted_response"),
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
 if let Some((_,p))=&target.link {
  if p.address().to_string().eq_ignore_ascii_case(&target.address) {
   if let Ok(Some(properties))=bounded(4,p.properties()).await {
    if properties.local_name.as_deref()==Some(target.label.as_str()) {return Ok(p.clone());}
   }
  }
 }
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
async fn standard(p:&Peripheral,s:&Session,firmware_only:bool)->R<()>{
 for (service,id,key) in [(DIS,0x2a24,"standard_model"),(DIS,0x2a26,"standard_firmware"),(DIS,0x2a27,"hardware_revision"),(DIS,0x2a28,"software_revision"),(DIS,0x2a29,"manufacturer"),(BAS,0x2a19,"battery")]{
  s.check()?;
  if firmware_only&&!matches!(id,0x2a24|0x2a26|0x2a27|0x2a28){continue}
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
async fn read_frames(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,q:Query,s:&Session)->R<Vec<Vec<u8>>>{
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
 let mut receive_until=deadline;
 let mut matches=Vec::new();let mut count=0;
 loop{
  match tokio::time::timeout_at(receive_until,stream.next()).await{
   Err(_)=>break,Ok(None)=>return Err("notification_stream_ended"),
   Ok(Some(n))=>{count+=1;if count>128||n.value.len()>4096{return Err("response_limit")}
    let candidate=n.uuid==ACK&&n.value.len()>=2&&n.value[0]==0x6f&&n.value[1]==f[1];
    s.log("watch_to_pc",if candidate{id}else{"unassociated_notification"},if candidate{op}else{None},if candidate{sel}else{None},n.value.len(),if candidate{"candidate"}else{"discarded"});
    if candidate{
     if q!=Query::AlarmList&&fields(q,&n.value).is_ok() {
      receive_until=deadline.min(tokio::time::Instant::now()+Duration::from_millis(350));
     }
     matches.push(n.value);
    }
   }
  }
  if tokio::time::Instant::now()>=deadline{break}
 }
 Ok(matches)
}
async fn get(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,q:Query,s:&Session)->R<Vec<(&'static str,Reading)>>{
 let f=q.frame();let id=q.id();let op=Some(f[1].into());let sel=Some(f[5]);let matches=read_frames(p,tx,ack,stream,q,s).await?;
 if matches.len()!=1{let e=if matches.is_empty(){"no_response"}else{"ambiguous_response"};s.log("watch_to_pc",id,op,sel,0,e);return Err(e)}
 let v=fields(q,&matches[0]);
 s.log("watch_to_pc",id,op,sel,matches[0].len(),match &v{Ok(_)=>"validated",Err(e)=>*e});
 v
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Setting{Brightness,Duration,Metric,Hour24,Temperature,Language,Energy,Raise,Aod,PanVibration,TouchVibration,HeartRealtime,HeartMonitor,HeartMode,Watchface}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Action{Sync,Read,FirmwareCheck,ReadHeart,FindWatch,Clock([u8;12]),Change(Setting,u32),Alarm(u8,AlarmEdit)}
impl Setting{
 pub fn key(self)->&'static str{match self{Self::Brightness=>"brightness",Self::Duration=>"duration",Self::Metric=>"units",Self::Hour24=>"time_format",Self::Temperature=>"weather_unit",Self::Language=>"language",Self::Energy=>"energy_bit_11",Self::HeartRealtime=>"heart_bit_16",Self::HeartMonitor=>"heart_bit_18",Self::Raise=>"raise",Self::Aod=>"aod",Self::PanVibration=>"pan_vibration",Self::TouchVibration=>"touch_vibration",Self::HeartMode=>"heart_interval",Self::Watchface=>"watchface_id"}}
 pub fn choices(self)->&'static [u32]{match self{Self::Brightness=>ls16_protocol_extended::B45_BRIGHTNESS_LEVELS,Self::Duration=>&[5,10,15],Self::Metric|Self::Hour24|Self::Temperature|Self::Energy|Self::HeartRealtime|Self::HeartMonitor|Self::Raise|Self::Aod|Self::PanVibration|Self::TouchVibration=>&[0,1],Self::Language=>&[0,11],Self::HeartMode=>&[0,10],Self::Watchface=>&[]}}
 pub fn confirmed(self,v:u32)->bool{match self{Self::Brightness=>matches!(v,20|40),Self::Hour24=>v==0,Self::Temperature=>v==1,Self::HeartMode=>false,_=>false}}
 fn query(self)->Query{match self{Self::Brightness=>Query::Base(Kind::Brightness),Self::Duration=>Query::Base(Kind::Duration),Self::Metric=>Query::Base(Kind::Units),Self::Hour24=>Query::Base(Kind::TimeFormat),Self::Temperature=>Query::Weather,Self::Language=>Query::Extended(XKind::Language),Self::Energy|Self::HeartRealtime|Self::HeartMonitor|Self::Raise|Self::Aod|Self::PanVibration|Self::TouchVibration=>Query::Base(Kind::FeatureMask),Self::HeartMode=>Query::Base(Kind::HeartRateInterval),Self::Watchface=>Query::Base(Kind::WatchfaceId)}}
 fn bit(self)->Option<u8>{match self{Self::Energy=>Some(11),Self::HeartRealtime=>Some(16),Self::HeartMonitor=>Some(18),Self::Raise=>Some(14),Self::Aod=>Some(24),Self::PanVibration=>Some(20),Self::TouchVibration=>Some(22),_=>None}}
 pub fn value(self,r:&Reading)->Option<u32>{match (self,r){(Self::Brightness,Reading::Percent(n))|(Self::Duration,Reading::Seconds(n))|(Self::HeartMode,Reading::Number(n))|(Self::Language,Reading::Number(n))|(Self::Watchface,Reading::Number(n))=>Some(*n),(Self::Metric,Reading::Metric(b))|(Self::Hour24,Reading::Hour24(b))|(Self::Temperature,Reading::Temperature(b))=>Some(*b as u32),(Self::Energy|Self::HeartRealtime|Self::HeartMonitor|Self::Raise|Self::Aod|Self::PanVibration|Self::TouchVibration,Reading::Flag(b))=>Some(*b as u32),_=>None}}
 fn payload(self,value:u32)->R<(u8,Vec<u8>)>{
  if self==Self::Watchface {if value==0{return Err("invalid_setting")}let mut v=vec![2,4];v.extend(value.to_le_bytes());return Ok((0x0f,v))}
  if !self.choices().contains(&value){return Err("invalid_setting")}
  let v=value as u8;Ok(match self{Self::Brightness=>(7,vec![v]),Self::Duration=>(0x25,(value as u16).to_le_bytes().to_vec()),Self::Metric=>(0x0c,vec![1-v]),Self::Hour24=>(0x0f,vec![1,1,if v==1{1}else{2}]),Self::Temperature=>(0x22,vec![1,1-v]),Self::Language=>(0x0b,vec![v]),Self::HeartMode=>(0x5c,vec![v]),_ =>(0x90,vec![1,self.bit().ok_or("invalid_setting")?,v])})
 }
}
pub const SETTINGS:[Setting;15]=[Setting::Brightness,Setting::Duration,Setting::Metric,Setting::Hour24,Setting::Temperature,Setting::Language,Setting::Energy,Setting::Raise,Setting::Aod,Setting::PanVibration,Setting::TouchVibration,Setting::HeartRealtime,Setting::HeartMonitor,Setting::HeartMode,Setting::Watchface];
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Alarm{pub id:u8,pub times:Vec<(u8,u8)>,pub week:u8,pub enabled:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AlarmEdit { Enabled(bool), Time(u8,u8) }
fn decode_alarm(frame:&[u8])->R<(Alarm,Vec<u8>)>{
 if !ls16_protocol_replay::frame(frame,0x80)||frame[1]!=0x9c{return Err("invalid_response")}
 let body=&frame[5..frame.len()-1];if body.len()<2||body[1]==0||body.len()>255{return Err("invalid_response")}
 let mut rest=&body[2..];let(mut times,mut week,mut enabled)=(vec![],None,None);let mut seen=std::collections::BTreeSet::new();
 while !rest.is_empty(){
  if rest.len()<2{return Err("invalid_response")}let tag=rest[0];let n=rest[1] as usize;let value=rest.get(2..2+n).ok_or("invalid_response")?;rest=&rest[2+n..];
  if tag!=4&&!seen.insert(tag){return Err("invalid_response")}
  match(tag,value){(1,v)=>{std::str::from_utf8(v).map_err(|_|"invalid_response")?;},(2,[w])if *w<128=>week=Some(*w),(3,[_,_,_,_])=>{},(4,[h,m])if *h<24&&*m<60=>times.push((*h,*m)),(5,[u,_])if *u<=4=>{},(6,[on])if *on<=1=>enabled=Some(*on==1),(8,[_])=>{},(1..=6|8,_)=>return Err("invalid_response"),_=>{}}
 }
 if times.is_empty(){return Err("invalid_response")}
 Ok((Alarm{id:body[1],times,week:week.ok_or("invalid_response")?,enabled:enabled.ok_or("invalid_response")?},body.to_vec()))
}
fn alarm_list(frames:&[Vec<u8>],expected:usize)->R<Vec<(Alarm,Vec<u8>)>>{
 if expected==0&&frames.iter().all(|f|ls16_protocol_replay::frame(f,0x80)&&f[1]==0x9c&&f.len()==6){return Ok(vec![])}
 let mut out=BTreeMap::new();for f in frames{let(a,b)=decode_alarm(f)?;if out.insert(a.id,(a,b)).is_some(){return Err("alarm_list_incomplete")}}
 if out.len()!=expected{return Err("alarm_list_incomplete")}Ok(out.into_values().collect())
}
fn alarm_payload(body:&[u8],id:u8,edit:AlarmEdit)->R<Vec<u8>>{
 if body.len()<2||body[1]!=id||id==0||body.len()>255{return Err("invalid_setting")}
 let mut out=body.to_vec();out[0]=1;let mut i=2;let mut found=false;
 while i<out.len(){
  if i+2>out.len(){return Err("invalid_setting")}
  let tag=out[i];let n=out[i+1] as usize;let start=i+2;
  let value=out.get_mut(start..start+n).ok_or("invalid_setting")?;
  match (tag,edit){
   (6,AlarmEdit::Enabled(on))=>{
    if found||n!=1||value[0]>1{return Err("invalid_setting")}
    value[0]=on as u8;found=true;
   },
   (4,AlarmEdit::Time(h,m))=>{
    if found||n!=2||h>=24||m>=60{return Err("invalid_setting")}
    value.copy_from_slice(&[h,m]);found=true;
   },
   _=>{},
  }
  i=start+n;
 }
 if !found{return Err("invalid_setting")}Ok(out)
}
async fn alarms(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,s:&Session)->R<Vec<(Alarm,Vec<u8>)>>{
 let rows=get(p,tx,ack,stream,Query::Extended(XKind::ReminderCounts),s).await?;
 let count=rows.iter().find_map(|(k,v)|if *k=="alarm_count"{if let Reading::Number(n)=v{Some(*n as usize)}else{None}}else{None}).ok_or("alarm_list_incomplete")?;
 if count>64{return Err("alarm_list_incomplete")}
 for(k,v)in rows{s.field(k,v)}
 let frames=read_frames(p,tx,ack,stream,Query::AlarmList,s).await?;
 let result=alarm_list(&frames,count);
 s.log("watch_to_pc","alarms",Some(0x9c),Some(3),frames.iter().map(Vec::len).sum(),if result.is_ok(){"validated"}else{"alarm_list_incomplete"});
 result
}
fn ack_ok(frames:&[Vec<u8>],op:u8)->bool{let codes:Vec<u8>=frames.iter().filter_map(|r|if ls16_protocol_replay::frame(r,0x81)&&r.len()==8&&r[1]==1&&r[5]==op{Some(r[6])}else{None}).collect();codes==[0]}
async fn set_frame(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,op:u8,payload:&[u8],operation:&'static str,s:&Session)->R<()>{
 s.check()?;if !bounded(5,p.is_connected()).await?||payload.is_empty()||payload.len()>255{return Err("invalid_setting")}
 let mut quiet=false;for _ in 0..128{match tokio::time::timeout(Duration::from_millis(100),stream.next()).await{Err(_)=>{quiet=true;break},Ok(None)=>return Err("notification_stream_ended"),Ok(Some(n))=>s.log("watch_to_pc","unassociated_notification",None,None,n.value.len(),"discarded")}}
 if !quiet{return Err("notification_queue_busy")}
 let mut f=vec![0x6f,op,0x71,payload.len() as u8,0];f.extend(payload);f.push(0x8f);
 s.log("pc_to_watch",operation,Some(op.into()),None,f.len(),"set_requested");
 // From this point an error is not proof that the value was unchanged. Never retry automatically.
 if bounded(5,p.write(tx,&f,WriteType::WithoutResponse)).await.is_err(){s.log("pc_to_watch",operation,Some(op.into()),None,f.len(),"write_uncertain");return Err("write_uncertain")}
 s.log("pc_to_watch",operation,Some(op.into()),None,f.len(),"transport_accepted");
 tokio::time::sleep(Duration::from_millis(200)).await;
 s.log("pc_to_watch","transport_ack",Some(op.into()),None,1,"write_requested");
 if bounded(5,p.write(ack,&[3],WriteType::WithoutResponse)).await.is_err(){s.log("pc_to_watch","transport_ack",Some(op.into()),None,1,"write_uncertain");return Err("write_uncertain")}
 let deadline=tokio::time::Instant::now()+Duration::from_millis(3800);let mut frames=vec![];let mut count=0;
 loop{match tokio::time::timeout_at(deadline,stream.next()).await{Err(_)=>break,Ok(None)=>return Err("write_uncertain"),Ok(Some(n))=>{count+=1;if count>128||n.value.len()>4096{return Err("write_uncertain")}let matched=n.uuid==ACK&&ls16_protocol_replay::frame(&n.value,0x81)&&n.value.len()==8&&n.value[1]==1&&n.value[5]==op;s.log("watch_to_pc",if matched{operation}else{"unassociated_notification"},if matched{Some(op.into())}else{None},None,n.value.len(),if matched{"candidate"}else{"discarded"});if matched{frames.push(n.value)}}}if tokio::time::Instant::now()>=deadline{break}}
 if !ack_ok(&frames,op){s.log("watch_to_pc",operation,Some(op.into()),None,0,"write_uncertain");return Err("write_uncertain")}
 s.log("watch_to_pc",operation,Some(op.into()),None,8,"set_acknowledged");Ok(())
}
fn verify_change(setting:Setting,value:u32,before:&Vec<(&'static str,Reading)>,after:&Vec<(&'static str,Reading)>)->R<()>{
 let actual=after.iter().find_map(|(k,v)|if *k==setting.key(){setting.value(v)}else{None});
 // A feature toggle must preserve every other bit in the reported mask.
 if let Some(bit)=setting.bit(){
  let mask=|rows:&Vec<(&'static str,Reading)>|rows.iter().find_map(|(k,v)|if *k=="feature_mask"{if let Reading::Hex(n)=v{Some(*n)}else{None}}else{None});
  if !matches!((mask(before),mask(after)),(Some(a),Some(b)) if a&!(1<<bit)==b&!(1<<bit)){return Err("write_uncertain")}
 }
 if actual!=Some(value){return Err("write_uncertain")}
 Ok(())
}
async fn apply_setting(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,setting:Setting,value:u32,s:&Session)->R<()>{
 let(op,payload)=setting.payload(value)?;
 // Watch face selection is only for an installed nonzero ID from a fresh, complete read.
 if setting==Setting::Watchface{
  let ids=get(p,tx,ack,stream,Query::Base(Kind::WatchfaceList),s).await?;
  if !ids.iter().any(|(k,v)|*k=="watchface_ids"&&matches!(v,Reading::Ids(a) if a.contains(&value))){return Err("invalid_setting")}
 }
 let before=get(p,tx,ack,stream,setting.query(),s).await?;
 let old=before.iter().find_map(|(k,v)|if *k==setting.key(){setting.value(v)}else{None}).ok_or("baseline_unavailable")?;
 if (setting==Setting::HeartMode&& ![0,10].contains(&old))||(setting==Setting::Language&& ![0,11].contains(&old)){return Err("baseline_unavailable")}
 if old==value{for(k,v)in before{s.field(k,v)}return Ok(())}
 set_frame(p,tx,ack,stream,op,&payload,setting.key(),s).await?;
 let after=match get(p,tx,ack,stream,setting.query(),s).await{Ok(v)=>v,Err(_)=>{s.log("watch_to_pc",setting.key(),Some(op.into()),None,0,"write_uncertain");return Err("write_uncertain")}};
 if verify_change(setting,value,&before,&after).is_err(){s.log("watch_to_pc",setting.key(),Some(op.into()),None,0,"write_uncertain");return Err("write_uncertain")}
 for(k,v)in after{s.field(k,v)}
 s.log("watch_to_pc",setting.key(),Some(op.into()),None,0,"readback_confirmed");Ok(())
}
async fn apply_alarm(p:&Peripheral,tx:&Characteristic,ack:&Characteristic,stream:&mut StreamBox,id:u8,edit:AlarmEdit,s:&Session)->R<()>{
 let before=alarms(p,tx,ack,stream,s).await?;
 let (_,body)=before.iter().find(|(a,_)|a.id==id).ok_or("alarm_list_incomplete")?;
 let payload=alarm_payload(body,id,edit)?;
 if payload[1..]==body[1..]{let _=s.out.send(Event::Alarms(before.into_iter().map(|(a,_)|a).collect()));return Ok(())}
 set_frame(p,tx,ack,stream,0x9c,&payload,"alarms",s).await?;
 let after=alarms(p,tx,ack,stream,s).await.map_err(|_|"write_uncertain")?;
 if before.len()!=after.len(){s.log("watch_to_pc","alarms",Some(0x9c),None,0,"write_uncertain");return Err("write_uncertain")}
 for (a,b) in &before{
  let (_,new)=after.iter().find(|(x,_)|x.id==a.id).ok_or("write_uncertain")?;
  let expected=if a.id==id{&payload}else{b};
  if new.get(1..)!=expected.get(1..){s.log("watch_to_pc","alarms",Some(0x9c),None,0,"write_uncertain");return Err("write_uncertain")}
 }
 let _=s.out.send(Event::Alarms(after.into_iter().map(|(a,_)|a).collect()));s.log("watch_to_pc","alarms",Some(0x9c),None,0,"readback_confirmed");Ok(())
}
async fn vendor(p:&Peripheral,s:&Session,action:Action)->R<()>{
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
  match action{
   Action::Change(setting,value)=>return apply_setting(p,&tx,&ack,&mut stream,setting,value,s).await,
   Action::Alarm(id,edit)=>return apply_alarm(p,&tx,&ack,&mut stream,id,edit,s).await,
   Action::ReadHeart=>{for(k,v) in get(p,&tx,&ack,&mut stream,Query::LatestBpm,s).await?{s.field(k,v)}return Ok(())},
   Action::FindWatch=>return set_frame(p,&tx,&ack,&mut stream,0x1a,&ls16_protocol_extended::FIND_WATCH,"find_watch",s).await,
   Action::Clock(payload)=>return set_frame(p,&tx,&ack,&mut stream,4,&payload,"sync_clock",s).await,
   Action::FirmwareCheck|Action::Sync|Action::Read=>{}
  }
  let queries:&[Query]=match action {
   Action::Sync=>&SYNC,
   Action::FirmwareCheck=>&[Query::Extended(XKind::DeviceInfoB45),Query::ProtocolVersion,Query::WatchfaceVersion],
   _=>&EXTRA,
  };
  if action!=Action::FirmwareCheck{
   match alarms(p,&tx,&ack,&mut stream,s).await{Ok(rows)=>{let _=s.out.send(Event::Alarms(rows.into_iter().map(|(a,_)|a).collect()));},Err("alarm_list_incomplete"|"invalid_response"|"empty_response"|"uninterpreted_response"|"no_response"|"ambiguous_response")=>{},Err(e)=>return Err(e)}
  }
  for &q in queries{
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
// Presence/properties only: these channels are documented by the local legacy OTA
// helper as PC-to-watch transfer. They do not establish a readback backend.
fn ota_write_channels(control:Option<CharPropFlags>,data:Option<CharPropFlags>)->(bool,bool){
 let writable=|p:Option<CharPropFlags>|p.is_some_and(|x|x.intersects(CharPropFlags::WRITE|CharPropFlags::WRITE_WITHOUT_RESPONSE));
 (writable(control),writable(data))
}
async fn run(target:&Found,s:&Session,action:Action)->R<()>{
 if !matches!(action,Action::Sync|Action::Read|Action::FirmwareCheck)&&target.support!=Support::Ls16{return Err("invalid_setting")}
 let _guard=lock()?;
 let p=locate(target,s).await?;s.check()?;
 if bounded(5,p.is_connected()).await?{
  if !matches!(action,Action::Sync|Action::Read|Action::FirmwareCheck){return Err("existing_connection")}
  s.state(State::Connected);
  s.log("pc_to_watch","connect",None,None,0,"existing_connection");
  bounded(12,p.discover_services()).await?;
  standard(&p,s,action==Action::FirmwareCheck).await?;
  return Err("shared_connection_read_only")
 }
 s.state(State::Connecting);s.log("pc_to_watch","connect",None,None,0,"requested");
 if bounded(15,p.connect()).await.is_err(){s.state(State::Uncertain);s.log("pc_to_watch","connect",None,None,0,"connection_unconfirmed");return Err("connection_unconfirmed")}
 s.state(State::Connected);s.log("pc_to_watch","connect",None,None,0,"connected");
 let result=async{
  bounded(12,p.discover_services()).await?;
  s.log("watch_to_pc","gatt_service_discovery",None,None,0,"completed");
  if action==Action::Sync&&target.support==Support::Ls16{
   return vendor(&p,s,action).await;
  }
  s.field("service_count",Reading::Count(p.services().len()));
  s.field("characteristic_count",Reading::Count(p.characteristics().len()));
  // Read-only capability inspection, not a firmware dump. No arbitrary GATT reads/writes.
  s.field("readable_characteristics",Reading::Count(p.characteristics().iter().filter(|c|c.properties.contains(CharPropFlags::READ)).count()));
  let ota_service=short_uuid(0x1530);
  let ctrl=characteristic(&p,ota_service,short_uuid(0x1531)).map(|c|c.properties);
  let data=characteristic(&p,ota_service,short_uuid(0x1532)).map(|c|c.properties);
  let diagnostic=characteristic(&p,VENDOR,TX).is_some()&&characteristic(&p,VENDOR,ACK).is_some();
  let exposed=p.services().iter().any(|service|service.uuid==ota_service);
  let (control_writable,data_writable)=ota_write_channels(ctrl,data);
  s.field("legacy_diagnostic_channel",Reading::Flag(diagnostic));
  s.field("legacy_ota_service_visible",Reading::Flag(exposed));
  s.field("legacy_ota_control_writable",Reading::Flag(control_writable));
  s.field("legacy_ota_data_writable",Reading::Flag(data_writable));
  s.field("legacy_ota_control_readable",Reading::Flag(ctrl.is_some_and(|flags| flags.contains(CharPropFlags::READ))));
  s.field("legacy_ota_data_readable",Reading::Flag(data.is_some_and(|flags| flags.contains(CharPropFlags::READ))));
  s.log("watch_to_pc","ota_channel_inventory",None,None,0,if exposed{"ota_service_visible"}else{"ota_service_not_visible"});
  s.field("firmware_export_capability_checked",Reading::Flag(true));
  s.field("firmware_export_method_available",Reading::Flag(false));
  standard(&p,s,action==Action::FirmwareCheck).await?;
  if target.support==Support::Ls16{vendor(&p,s,action).await?}
  Ok(())
 }.await;
 s.state(State::Disconnecting);s.log("pc_to_watch","disconnect",None,None,0,"requested");
 let closed=bounded(10,p.disconnect()).await.is_ok()&&matches!(bounded(5,p.is_connected()).await,Ok(false));
 if closed{s.state(State::Disconnected);s.log("pc_to_watch","disconnect",None,None,0,"confirmed");result}else{s.state(State::Uncertain);s.log("pc_to_watch","disconnect",None,None,0,"cleanup_unconfirmed");Err("cleanup_unconfirmed")}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DumpCheck{NotChecked,Checking,Unavailable,Inconclusive,Cancelled}
impl DumpCheck{
 pub fn code(self)->&'static str{match self{Self::NotChecked=>"not_checked",Self::Checking=>"checking",Self::Unavailable=>"dump_method_unavailable",Self::Inconclusive=>"dump_check_inconclusive",Self::Cancelled=>"dump_check_cancelled"}}
 pub fn from_result(result:&str)->Self{match result{"completed"=>Self::Unavailable,"cancelled"=>Self::Cancelled,_=>Self::Inconclusive}}
 pub fn from_fields(values:&BTreeMap<&'static str,Reading>)->Self{
  match values.get("firmware_export_check_status"){Some(Reading::Text(x))=>match x.as_str(){"dump_method_unavailable"=>Self::Unavailable,"dump_check_inconclusive"=>Self::Inconclusive,"dump_check_cancelled"=>Self::Cancelled,_=>Self::NotChecked},_=>Self::NotChecked}
 }
 // A successful GATT inventory never authorizes a flash read.
 // There is currently no validated dump backend in this release.
 #[cfg(test)]
 pub fn extraction_enabled(self)->bool{false}
}
pub fn spawn(target:Found,out:Sender<Event>,cancel:Arc<AtomicBool>,action:Action){
 std::thread::spawn(move||{
  let s=Session{out,clock:Instant::now(),cancel};
  let r=match tokio::runtime::Builder::new_current_thread().enable_all().build(){Ok(rt)=>rt.block_on(run(&target,&s,action)),Err(_)=>Err("runtime_unavailable")};
  let outcome=r.err().unwrap_or("completed");
  if matches!(action,Action::FirmwareCheck|Action::Read){
   let status=DumpCheck::from_result(outcome);
   s.field("firmware_export_check_status",Reading::Text(status.code().into()));
   if status==DumpCheck::Inconclusive{s.field("firmware_export_check_error",Reading::Text(outcome.into()));}
   s.log("watch_to_pc","firmware_export_check",None,None,0,status.code());
  }
  let _=s.out.send(Event::Done(outcome));
 });
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RemoteSupport{pub release:String,pub status:String,pub latest:Option<String>,pub references:Vec<String>,pub dump:bool}
fn lookup_catalog(bytes:&[u8],model:&str)->R<Option<RemoteSupport>>{
 if bytes.len()>65536{return Err("catalog_invalid")}
 let v:Value=serde_json::from_slice(bytes).map_err(|_|"catalog_invalid")?;
 if v["schema"]!=1{return Err("catalog_invalid")}
 let release=v["release"].as_str().filter(|s|s.len()<=24&&shareable_version(s)).ok_or("catalog_invalid")?;
 let rows=v["devices"].as_array().filter(|r|r.len()<=100).ok_or("catalog_invalid")?;
 let mut seen=std::collections::BTreeSet::new();let mut result=None;
 for row in rows{
  let code=row["code"].as_str().filter(|s|!s.is_empty()&&s.len()<=40&&s.bytes().all(|b|b.is_ascii_uppercase()||b.is_ascii_digit()||b" /-".contains(&b))).ok_or("catalog_invalid")?;
  if !seen.insert(code){return Err("catalog_invalid")}
  let status=row["support"].as_str().filter(|s|matches!(*s,"experimental"|"archive_only"|"generic_only")).ok_or("catalog_invalid")?;
  let latest=if row["latest_collected_ota"].is_null(){None}else{Some(row["latest_collected_ota"].as_str().filter(|s|shareable_version(s)||s.strip_prefix('B').is_some_and(|n|!n.is_empty()&&n.len()<=8&&n.bytes().all(|b|b.is_ascii_digit()))).ok_or("catalog_invalid")?.to_string())};
  let mut references=Vec::new();
  if let Some(refs)=row["research_version_references"].as_array(){
   if refs.len()>10{return Err("catalog_invalid")}
   for v in refs{let t=v.as_str().filter(|x|!x.is_empty()&&x.len()<=60&&x.bytes().all(|b|b.is_ascii_alphanumeric()||b"._-".contains(&b))).ok_or("catalog_invalid")?;references.push(t.to_owned());}
  }
  let dump=row["physical_dump"].as_bool().ok_or("catalog_invalid")?;
  if model.ends_with(&format!("({code})")){result=Some(RemoteSupport{release:release.to_owned(),status:status.to_owned(),latest,references,dump});}
 }
 Ok(result)
}
pub fn fetch_catalog(model:String,sender:Sender<R<Option<RemoteSupport>>>){
 std::thread::spawn(move||{
  let r=(||->R<Option<RemoteSupport>>{
   use std::process::{Command,Stdio};
   // Fixed URL: no device identifiers or settings are transmitted. Remote data
   // is display-only and never expands the local command allowlist.
   let mut cmd=Command::new("curl.exe");
   cmd.args(["--disable","--silent","--fail","--max-time","8","--connect-timeout","4","--max-filesize","65536","--proto","=https","https://raw.githubusercontent.com/soldieg/HAYLOU-APP/main/supported-devices.json"]).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped());
   #[cfg(windows)]{use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
   let output=cmd.output().map_err(|_|"catalog_unavailable")?;
   if !output.status.success(){return Err("catalog_unavailable")}
   lookup_catalog(&output.stdout,&model)
  })();let _=sender.send(r);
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
pub fn archive_evidence(target:&Found,values:&BTreeMap<&'static str,Reading>)->u8{
 let name=safe_model(target);
 let suffix=name.rsplit_once('(').and_then(|(_,code)|code.strip_suffix(')')).unwrap_or(name);
 let code=match values.get("model"){Some(Reading::Text(code))=>code.as_str(),_=>suffix};
 ls16_protocol_extended::ota_evidence(code) as u8
}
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
fn observed_flag(values:&BTreeMap<&'static str,Reading>,key:&str)->Option<bool>{
 match values.get(key){Some(Reading::Flag(x))=>Some(*x),_=>None}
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
  "firmware_extraction":{"method":"gatt_capability_inventory_only","verification":DumpCheck::from_fields(values).code(),"capability_scan_completed":matches!(values.get("firmware_export_capability_checked"),Some(Reading::Flag(true))),"verified_export_method_available":false,"physical_dump":false,"legacy_diagnostic_channel":observed_flag(values,"legacy_diagnostic_channel"),"legacy_ota_service_visible":observed_flag(values,"legacy_ota_service_visible"),"legacy_ota_control_writable":observed_flag(values,"legacy_ota_control_writable"),"legacy_ota_data_writable":observed_flag(values,"legacy_ota_data_writable")},"binary_format":"HAYLOG v1 communication metadata, not firmware","binary_sha256":digest,"summary":{"read_requests":summary(log).0,"validated_results":summary(log).1,"confirmed_changes":summary(log).2,"unresolved_events":summary(log).3},"communication":log.iter().map(Log::json).collect::<Vec<_>>()});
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
pub fn summary(log:&[Log])->(usize,usize,usize,usize){
 let gets=log.iter().filter(|r|r.result=="get_requested"||r.result=="read_requested").count();
 let valid=log.iter().filter(|r|r.result=="validated").count();
 let confirmed=log.iter().filter(|r|r.result=="readback_confirmed").count();
 let unresolved=log.iter().filter(|r|matches!(r.result,"empty_response"|"no_response"|"invalid_response"|"uninterpreted_response"|"ambiguous_response"|"alarm_list_incomplete"|"write_uncertain"|"timeout"|"transport_error")).count();
 (gets,valid,confirmed,unresolved)
}
pub fn issue_report(target:&Found,values:&BTreeMap<&'static str,Reading>,log:&[Log])->String{
 let (gets,valid,confirmed,unresolved)=summary(log);
 let mut body=format!("## Device support report / Relatório de suporte\n\n- Model: {}\n- Firmware: {}\n- Source: direct BLE observation\n- Physical flash dump: unavailable\n- Read requests: {gets}\n- Validated results: {valid}\n- Readback-confirmed changes: {confirmed}\n- Unresolved events: {unresolved}\n\n",safe_model(target),known_version(values).unwrap_or("unknown"));
 let archive=match archive_evidence(target,values){1=>"corroborated",2=>"version association only",3=>"attribution conflict",_=>"unverified"};
 body.push_str(&format!("- Archived OTA attribution: {archive}\n\n### Public technical readings\n\n"));
 if let Some(Reading::Number(code))=values.get("language"){
  let name=match code{0=>"English",11=>"Português",_=>"unmapped in this report"};
  body.push_str(&format!("- Current language: {name} ({code})\n"));
 }
 for key in ["battery","brightness","duration","charging","saving","capability_word_1","capability_word_2","feature_mask","watchface_id","watchface_count","watchface_storage","service_count","characteristic_count","readable_characteristics","legacy_diagnostic_channel","legacy_ota_service_visible","legacy_ota_control_writable","legacy_ota_data_writable","legacy_ota_control_readable","legacy_ota_data_readable","language","language_default","language_count","language_codes","time_format","units","weather_unit","raise","aod","module_metadata","IMG_SBL","IMG_DSPSYSTEM","IMG_DSPAPP","IMG_DSPCONFIG","IMG_MCUCONFIG","IMG_ANC","IMG_STACKPATCH","IMG_SYSPATCH"] {
  let public=match values.get(key){
   Some(Reading::Flag(x))=>x.to_string(),Some(Reading::Count(x))=>x.to_string(),
   Some(Reading::Percent(x))=>format!("{x}%"),Some(Reading::Hex(x))=>format!("0x{x:08x}"),
   Some(Reading::Number(x))=>x.to_string(),Some(Reading::Seconds(x))=>format!("{x} s"),
   Some(Reading::Kilobytes(x))=>format!("{x} KB"),Some(Reading::Ids(x))=>x.iter().map(u32::to_string).collect::<Vec<_>>().join(", "),Some(Reading::Metric(x)|Reading::Hour24(x)|Reading::Temperature(x))=>x.to_string(),_=>continue,
  };
  body.push_str(&format!("- {key}: {public}\n"));
 }
 if archive_evidence(target,values)==1&&known_version(values)==Some(VERSION){body.push_str("\nB45 brightness levels: 20%, 40%, 60%, 80%, 100% (known profile).\n");if !values.contains_key("language_count"){body.push_str("Language count: no validated list received.\n");}}
 body.push_str("\n### Communication summary\n\n");
 body.push_str("| Relative ms | Direction | Operation | Bytes | Result |\n|---:|---|---|---:|---|\n");
 let mut included=0;
 for r in log{
  let line=format!("| {} | {} | {} | {} | {} |\n",r.ms,r.direction,r.operation,r.bytes,r.result);
  if body.len()+line.len()>60000{break}
  body.push_str(&line);included+=1;
 }
 if included<log.len() {body.push_str(&format!("\nIncluded {included}/{} events within the issue size limit.\n",log.len()));}
 body
}
pub fn issue_url(target:&Found,values:&BTreeMap<&'static str,Reading>,log:&[Log])->String{
 let model=safe_model(target);let fw=known_version(values).unwrap_or("unknown");
 let report=issue_report(target,values,log);
 let summary=report.split("\n### Communication summary").next().unwrap_or(&report);
 let observations:BTreeMap<_,_>=log.iter().filter(|row| matches!(row.result,
  "validated"|"no_response"|"empty_response"|"uninterpreted_response"|"ambiguous_response"|"invalid_response"|
  "ota_service_visible"|"ota_service_not_visible"|"dump_method_unavailable"|"alarm_list_incomplete"))
  .map(|row|(row.operation,row.result)).collect();
 let mut source=format!("{summary}\n### Probe outcomes\n");
 for (name,result) in observations{source.push_str(&format!("- {name}: {result}\n"));}
 format!("https://github.com/soldieg/HAYLOU-APP/issues/new?template=device-support.yml&title={}&model={}&firmware={}&source={}",pct(&format!("[Device support] {model}")),pct(model),pct(fw),pct(&source))
}
pub fn selfcheck()->bool{
 SETTINGS.iter().all(|s|s.choices().iter().all(|v|s.payload(*v).is_ok()))&&Setting::Brightness.payload(0).is_err()&&Setting::Language.payload(99).is_err()&&
 EXTRA.iter().chain(IDENTITY.iter()).all(|q|allowed(*q))&&allowed(Query::AlarmList)&&!allowed(Query::Base(Kind::WeatherAmbiguous))&&history("Solar (LS05)").is_some()&&history("Unknown").is_none()
}
#[cfg(test)]mod tests{
 use super::*;
 fn rx(q:Query,b:&[u8])->Vec<u8>{let mut r=vec![0x6f,q.frame()[1],0x80];r.extend((b.len() as u16).to_le_bytes());r.extend(b);r.push(0x8f);r}
 #[test]fn safe_get_plan(){assert!(selfcheck());assert!(!allowed(Query::Extended(XKind::DeviceId)));assert!(!allowed(Query::Extended(XKind::UserProfile)));assert!(!allowed(Query::Base(Kind::WeatherAmbiguous)));assert!(allowed(Query::Weather));assert!(allowed(Query::LatestBpm));assert!(allowed(Query::AlarmList));}
 #[test]fn sync_uses_only_current_value_queries(){
  assert!(SYNC.iter().all(|q|EXTRA.contains(q)&&allowed(*q)));
  assert!(!SYNC.contains(&Query::Extended(XKind::DeviceInfoB45)));
  assert!(!SYNC.contains(&Query::Extended(XKind::SupportedLanguages)));
  assert!(!SYNC.contains(&Query::ProtocolVersion));
 }
 #[test]fn actual_decoders(){let q=Query::Base(Kind::Brightness);assert_eq!(fields(q,&rx(q,&[73])).unwrap(),vec![("brightness",Reading::Percent(73))]);assert!(fields(q,&rx(q,&[101])).is_err());assert!(fields(q,&rx(q,&[])).is_err());}
 #[test]fn mask_partial(){let q=Query::Extended(XKind::Raise);assert_eq!(fields(q,&rx(q,&[0,0x40,0,0])).unwrap()[0],("raise",Reading::Flag(true)));}
 #[test]fn storage_strict(){let q=Query::WatchfaceStorage;assert_eq!(fields(q,&rx(q,&[15,2,0x34,0x12])).unwrap(),vec![("watchface_storage",Reading::Kilobytes(4660))]);assert!(fields(q,&rx(q,&[15,1,0,15,1,1])).is_err());assert!(fields(q,&rx(q,&[])).is_err());assert!(fields(q,&rx(q,&[14,1,1])).is_err());}
 #[test]fn no_fabricated_storage(){let q=Query::MusicStorage;assert_eq!(fields(q,&rx(q,&[])),Err("empty_response"));assert_eq!(fields(q,&rx(q,&[3,1,4])),Err("uninterpreted_response"));}
 #[test]fn zip_metadata(){let b=zip_pair(&[("communication.bin",b"hello"),("communication.json",b"{}")]);assert_eq!(&b[..4],b"PK\x03\x04");assert_eq!(&b[b.len()-22..b.len()-18],b"PK\x05\x06");assert_eq!(crc32(b"123456789"),0xcbf43926);}
 #[test]fn local_health_and_temperature(){
 let b=Query::LatestBpm;assert_eq!(fields(b,&rx(b,&[1,2,10,0,0,0,73])).unwrap(),vec![("latest_bpm",Reading::HeartSample{bpm:73,unix:10})]);
 assert!(fields(b,&rx(b,&[1,2,0,0,0,0,73])).is_err());let q=Query::Weather;assert_eq!(fields(q,&rx(q,&[1,0])).unwrap(),vec![("weather_unit",Reading::Temperature(true))]);assert!(fields(q,&rx(q,&[1,3])).is_err());
 }
 #[test]fn settings_allowlist(){assert_eq!(Setting::Brightness.payload(40).unwrap(),(7,vec![40]));assert!(Setting::Brightness.payload(0).is_err());assert!(Setting::Duration.payload(99).is_err());assert_eq!(Setting::Metric.payload(1).unwrap(),(12,vec![0]));assert_eq!(Setting::Hour24.payload(0).unwrap(),(15,vec![1,1,2]));assert_eq!(Setting::Raise.payload(1).unwrap(),(0x90,vec![1,14,1]));assert_eq!(Setting::Language.payload(11).unwrap(),(0x0b,vec![11]));assert!(Setting::Language.payload(99).is_err());assert_eq!(Setting::Energy.payload(1).unwrap(),(0x90,vec![1,11,1]));assert!(Setting::Watchface.payload(0).is_err());}
 #[test]fn edit_alarm_preserves_unknown_fields_and_rejects_multiple_times(){
    let a=[3,5,4,2,7,19,6,1,0,99,2,13,17];
    assert_eq!(alarm_payload(&a,5,AlarmEdit::Time(22,30)).unwrap(),
       [1,5,4,2,22,30,6,1,0,99,2,13,17]);
    assert!(alarm_payload(&a,7,AlarmEdit::Time(22,30)).is_err());
    assert!(alarm_payload(&a,5,AlarmEdit::Time(24,0)).is_err());
    assert!(alarm_payload(&[3,5,4,2,7,19,4,2,22,30],5,AlarmEdit::Time(22,0)).is_err());
 }
 #[test]fn ota_channels_are_not_dump_methods(){
 assert_eq!(ota_write_channels(Some(CharPropFlags::READ),None),(false,false));
 assert_eq!(ota_write_channels(Some(CharPropFlags::WRITE),Some(CharPropFlags::WRITE_WITHOUT_RESPONSE)),(true,true));
 assert!(!DumpCheck::Unavailable.extraction_enabled());
 let values=BTreeMap::new();assert_eq!(observed_flag(&values,"legacy_ota_service_visible"),None);
 }
 #[test]fn extraction_check_never_claims_dump(){
 assert_eq!(DumpCheck::from_result("completed"),DumpCheck::Unavailable);
 assert_eq!(DumpCheck::from_result("timeout"),DumpCheck::Inconclusive);
 assert_eq!(DumpCheck::from_result("cancelled"),DumpCheck::Cancelled);
 for state in [DumpCheck::NotChecked,DumpCheck::Checking,DumpCheck::Unavailable,DumpCheck::Inconclusive,DumpCheck::Cancelled]{assert!(!state.extraction_enabled());}
 let mut fields=BTreeMap::new();
 fields.insert("firmware_export_capability_checked",Reading::Flag(true));
 assert_eq!(DumpCheck::from_fields(&fields),DumpCheck::NotChecked);
 fields.insert("firmware_export_check_status",Reading::Text("dump_method_unavailable".into()));
 assert_eq!(DumpCheck::from_fields(&fields),DumpCheck::Unavailable);
 fields.insert("firmware_export_check_status",Reading::Text("available".into()));
 assert_eq!(DumpCheck::from_fields(&fields),DumpCheck::NotChecked);
 }
 #[test]fn readback_gate(){
 let a=vec![("brightness",Reading::Percent(20))];let b=vec![("brightness",Reading::Percent(40))];
 assert!(verify_change(Setting::Brightness,40,&a,&b).is_ok());assert!(verify_change(Setting::Brightness,60,&a,&b).is_err());
 let x=vec![("raise",Reading::Flag(false)),("feature_mask",Reading::Hex(3))];
 let y=vec![("raise",Reading::Flag(true)),("feature_mask",Reading::Hex(3|(1<<14)))];
 let z=vec![("raise",Reading::Flag(true)),("feature_mask",Reading::Hex(2|(1<<14)))];
 assert!(verify_change(Setting::Raise,1,&x,&y).is_ok());assert!(verify_change(Setting::Raise,1,&x,&z).is_err());
 }
 #[test]fn ack_strict(){let a=vec![0x6f,1,0x81,2,0,7,0,0x8f];assert!(ack_ok(&[a.clone()],7));assert!(!ack_ok(&[a.clone(),a.clone()],7));assert!(!ack_ok(&[a.clone()],8));let mut b=a;b[6]=1;assert!(!ack_ok(&[b],7));}
 #[test]fn alarm_preserves_fields(){let b=vec![2,9,0,1,4,2,1,31,4,2,7,30,6,1,0,8,1,10];let mut rx=vec![0x6f,0x9c,0x80,b.len() as u8,0];rx.extend(&b);rx.push(0x8f);let(a,raw)=decode_alarm(&rx).unwrap();assert_eq!(a.times,vec![(7,30)]);assert!(!a.enabled);let mut want=b;want[0]=1;want[14]=1;assert_eq!(alarm_payload(&raw,9,AlarmEdit::Enabled(true)).unwrap(),want);assert!(alarm_list(&[rx.clone(),rx],2).is_err());}
 #[test]fn public_catalog_is_display_only(){
 let b=include_bytes!("../../../supported-devices.json");
 let r=lookup_catalog(b,"Solar Plus / RT3 (LS16)").unwrap().unwrap();assert_eq!(r.latest.as_deref(),Some("B45"));assert!(!r.dump);
 assert!(lookup_catalog(b,"Haylou").unwrap().is_none());assert!(lookup_catalog(b,"Solar LS05-1 (research variant) (LS05-1)").unwrap().unwrap().latest.is_none());assert!(lookup_catalog(b,"RS4 (LS12)").unwrap().unwrap().references.contains(&"V21.05.010.2.1.1.4.30".to_owned()));assert!(lookup_catalog(b"{}", "Solar (LS05)").is_err());
 }
 #[test]fn standard_uuid(){assert_eq!(short_uuid(0x2a26).to_string(),"00002a26-0000-1000-8000-00805f9b34fb");}
 #[test]fn version_filter(){assert!(shareable_version(VERSION));assert!(shareable_version("4.21"));assert!(!shareable_version("Alice@home"));assert!(!shareable_version("PrivateName123"));}
 #[test]fn private_export(){let t=Found{label:"Haylou Alice".into(),model:"Haylou".into(),support:Support::Unknown,address:"02:00:00:00:00:16".into(),link:None,seen_in_scan:false};let mut v=BTreeMap::new();v.insert("standard_firmware",Reading::Text("4.21".into()));v.insert("manufacturer",Reading::Text("secret-user".into()));v.insert("latest_bpm",Reading::HeartSample{bpm:213,unix:1234567890});let l=vec![Log{ms:42,direction:"pc_to_watch",operation:"battery",opcode:Some(8),selector:Some(0),bytes:7,result:"get_requested"}];
 let root=std::env::temp_dir().join(format!("haylou-live-test-{}",std::process::id()));let d=export(&root,&t,&v,&l).unwrap();let j=fs::read_to_string(d.join("communication.json")).unwrap();assert!(!j.contains("Alice")&&!j.contains("02:00")&&!j.contains("secret-user")&&!j.contains("1234567890")&&!j.contains("213"));assert_eq!(serde_json::from_str::<Value>(&j).unwrap()["firmware_dump"],false);assert!(fs::read(d.join("communication.bin")).unwrap().starts_with(b"HAYLOG\x01"));assert!(!issue_url(&t,&v,&l).contains("Alice"));let report=issue_report(&t,&v,&l);assert!(!report.contains("Alice")&&!report.contains("secret-user")&&!report.contains("02:00"));fs::remove_dir_all(root).unwrap();}
}
