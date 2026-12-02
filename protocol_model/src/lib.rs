//! H005d: strict historical interpretation and synthetic GET responses.
//! Never sends BLE messages, writes hardware, or assumes SDK-wide compatibility.
use ls16_core_transport::{decode,Datum,Query};
use ls16_device_model::studio::Studio;
use ls16_protocol_replay::frame;
use std::collections::BTreeSet;
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Kind {Model,Firmware,Battery,Brightness,Duration,Units,TimeFormat,BatteryState,DeviceInfo,Capabilities,WatchfaceId,WatchfaceList,HeartRateInterval,HeartRateAlarm,FeatureMask,PanMask,TouchMask,WeatherAmbiguous,ActivityCounts}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum Data {
 Text(String), Number(u32), UnitMetric(bool), Hour24(bool),
 BatteryState{percent:u8,charging:bool,saving:bool},
 Tlvs(Vec<(u8,Vec<u8>)>), Capabilities{words:[u32;2]},
 Watchfaces{ids:Vec<u32>,residual:Vec<u8>},
 HeartAlarm{upper:u8,lower:u8,enabled:bool},
 Mask{raw:u32,active_sdk_bits:Vec<u8>,unknown_high_bits:u32},
 WeatherUnresolved(Vec<u8>),
 ActivityCounts(Vec<(u8,u32)>),
 Empty, Opaque(Vec<u8>),
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Evidence {SdkAndCapture,Partial,Empty,Opaque}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Parsed{pub kind:Option<Kind>,pub evidence:Evidence,pub value:Data}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Error{BadRequest,BadResponse,BadShape,Offline,Pending,NotModeled}
pub const DYNAMIC:[Kind;7]=[Kind::Model,Kind::Firmware,Kind::Battery,Kind::Brightness,Kind::Duration,Kind::Units,Kind::TimeFormat];
impl Kind {
 pub fn request(self)->Option<[u8;7]>{
  let(op,selector)=match self{
   Self::Model=>(3,0),Self::Firmware=>(3,7),Self::Battery=>(8,0),Self::Brightness=>(7,0),
   Self::Duration=>(0x25,0),Self::Units=>(0x0c,0),Self::TimeFormat=>(0x0f,1),Self::BatteryState=>(8,1),
   Self::DeviceInfo=>(3,8),Self::Capabilities=>(0x41,2),Self::WatchfaceId=>(0x0f,2),Self::WatchfaceList=>(0x1e,0),
   Self::HeartRateInterval=>(0x5c,0),Self::HeartRateAlarm=>(0x5d,0),Self::FeatureMask=>(0x90,0),
   Self::PanMask=>(0x90,0x14),Self::TouchMask=>(0x90,0x16),Self::WeatherAmbiguous=>(0x22,1),
   Self::ActivityCounts=>return None};
  Some([0x6f,op,0x70,1,0,selector,0x8f])
 }
}
pub fn classify(tx:&[u8])->Option<Kind>{
 for k in [Kind::Model,Kind::Firmware,Kind::Battery,Kind::Brightness,Kind::Duration,Kind::Units,Kind::TimeFormat,Kind::BatteryState,Kind::DeviceInfo,Kind::Capabilities,Kind::WatchfaceId,Kind::WatchfaceList,Kind::HeartRateInterval,Kind::HeartRateAlarm,Kind::FeatureMask,Kind::PanMask,Kind::TouchMask,Kind::WeatherAmbiguous] {
  if k.request().as_ref().is_some_and(|v|v.as_slice()==tx){return Some(k)}
 }
 // Only historical activity count request shape: selector zero, tag 2 length 8.
 if frame(tx,0x70)&&tx.len()==17&&tx[1]==0xbe&&tx[5..8]==[0,2,8]{Some(Kind::ActivityCounts)}else{None}
}
fn le(v:&[u8])->Result<u32,Error>{if v.is_empty()||v.len()>4{return Err(Error::BadShape)}let mut b=[0;4];b[..v.len()].copy_from_slice(v);Ok(u32::from_le_bytes(b))}
fn tlvs(mut b:&[u8])->Result<Vec<(u8,Vec<u8>)>,Error>{
 let mut seen=BTreeSet::new();let mut fields=Vec::new();
 while !b.is_empty(){
  if b.len()<2{return Err(Error::BadShape)}
  let k=b[0];let n=usize::from(b[1]);if b.len()<n+2||!seen.insert(k){return Err(Error::BadShape)}
  fields.push((k,b[2..2+n].to_vec()));b=&b[2+n..];
 }Ok(fields)
}
fn exact_tag(b:&[u8],tag:u8,n:usize)->Result<&[u8],Error>{
 if b.len()!=n+2||b[0]!=tag||usize::from(b[1])!=n{return Err(Error::BadShape)}Ok(&b[2..])
}
fn old(q:Query,rx:&[u8])->Result<Data,Error>{match decode(q,rx).map_err(|_|Error::BadShape)?{Datum::Text(s)=>Ok(Data::Text(s)),Datum::Percent(p)=>Ok(Data::Number(u32::from(p)))}}
pub fn interpret(tx:&[u8],rx:&[u8])->Result<Parsed,Error>{
 if !frame(tx,0x70){return Err(Error::BadRequest)}
 if !frame(rx,0x80)||rx[1]!=tx[1]{return Err(Error::BadResponse)}
 let k=classify(tx);let b=&rx[5..rx.len()-1];
 if b.is_empty(){return Ok(Parsed{kind:k,evidence:Evidence::Empty,value:Data::Empty})}
 let Some(kind)=k else{return Ok(Parsed{kind:None,evidence:Evidence::Opaque,value:Data::Opaque(b.to_vec())})};
 let mut evidence=Evidence::SdkAndCapture;
 let value=match kind{
  Kind::Model=>old(Query::Model,rx)?,Kind::Firmware=>old(Query::Firmware,rx)?,Kind::Battery=>old(Query::Battery,rx)?,
  Kind::Brightness=>match b{[v] if *v<=100=>Data::Number(u32::from(*v)),_=>return Err(Error::BadShape)},
  Kind::Duration=>if b.len()==2{Data::Number(le(b)?)}else{return Err(Error::BadShape)},
  Kind::Units=>match b{[0]=>Data::UnitMetric(true),[1]=>Data::UnitMetric(false),_=>return Err(Error::BadShape)},
  Kind::TimeFormat=>match exact_tag(b,1,1)?{[1]=>Data::Hour24(true),[2]=>Data::Hour24(false),_=>return Err(Error::BadShape)},
  Kind::BatteryState=>match b{[c,p,s] if *c<=1&&*p<=100&&*s<=1=>Data::BatteryState{percent:*p,charging:*c==1,saving:*s==1},_=>return Err(Error::BadShape)},
  Kind::DeviceInfo=>{if b[0]!=8{return Err(Error::BadShape)}let f=tlvs(&b[1..])?;if !(1..=5).all(|k|f.iter().any(|(t,v)|*t==k&&!v.is_empty())){return Err(Error::BadShape)}evidence=Evidence::Partial;Data::Tlvs(f)},
  Kind::Capabilities=>{let v=exact_tag(b,2,8)?;evidence=Evidence::Partial;Data::Capabilities{words:[le(&v[..4])?,le(&v[4..])?]}},
  Kind::WatchfaceId=>Data::Number(le(exact_tag(b,2,4)?)?),
  Kind::WatchfaceList=>{let mut chunks=b.chunks_exact(4);let ids=chunks.by_ref().map(le).collect::<Result<Vec<_>,_>>()?;let residual=chunks.remainder().to_vec();if !residual.is_empty(){evidence=Evidence::Partial;}Data::Watchfaces{ids,residual}},
  Kind::HeartRateInterval=>match b{[v]=>Data::Number(u32::from(*v)),_=>return Err(Error::BadShape)},
  Kind::HeartRateAlarm=>match b{[upper,lower,flag] if *flag<=1=>Data::HeartAlarm{upper:*upper,lower:*lower,enabled:*flag==1},_=>return Err(Error::BadShape)},
  Kind::FeatureMask|Kind::PanMask|Kind::TouchMask=>{if b.len()!=4{return Err(Error::BadShape)}let raw=le(b)?;evidence=Evidence::Partial;Data::Mask{raw,active_sdk_bits:(0..30).filter(|i|raw&(1u32<<i)!=0).collect(),unknown_high_bits:raw&0xc0000000}},
  Kind::WeatherAmbiguous=>{evidence=Evidence::Partial;Data::WeatherUnresolved(b.to_vec())},
  Kind::ActivityCounts=>{let f=tlvs(b)?;if f.is_empty(){return Err(Error::BadShape)}let mut counts=Vec::new();for(k,v)in f{if !(1..=6).contains(&k){return Err(Error::BadShape)}counts.push((k,le(&v)?));}Data::ActivityCounts(counts)}
 };Ok(Parsed{kind:Some(kind),evidence,value})
}
/// Synthetic response generation only; no fallback to historical values.
pub fn synthetic(studio:&Studio,kind:Kind)->Result<Vec<u8>,Error>{
 if studio.device().session().is_none(){return Err(Error::Offline)}
 let body=match kind{
  Kind::Model=>return studio.device().read(Query::Model).map(|r|r.raw).map_err(|_|Error::Offline),
  Kind::Firmware=>return studio.device().read(Query::Firmware).map(|r|r.raw).map_err(|_|Error::Offline),
  Kind::Battery=>return studio.device().read(Query::Battery).map(|r|r.raw).map_err(|_|Error::Offline),
  Kind::Brightness|Kind::Duration|Kind::Units|Kind::TimeFormat=>{
   let s=studio.settings().map_err(|_|Error::Pending)?;
   match kind{Kind::Brightness=>vec![s.brightness],Kind::Duration=>u16::from(s.display_secs).to_le_bytes().to_vec(),Kind::Units=>vec![if s.metric{0}else{1}],Kind::TimeFormat=>vec![1,1,if s.hour24{1}else{2}],_=>unreachable!()}
  },
  _=>return Err(Error::NotModeled)
 };let tx=kind.request().ok_or(Error::NotModeled)?;
 let mut rx=vec![0x6f,tx[1],0x80];rx.extend((body.len() as u16).to_le_bytes());rx.extend(body);rx.push(0x8f);Ok(rx)
}
#[cfg(test)]mod tests{
 use super::*;use ls16_device_model::studio::{Settings,TransactionFault};
 fn rx(k:Kind,body:&[u8])->Vec<u8>{let mut r=vec![0x6f,k.request().unwrap()[1],0x80];r.extend((body.len()as u16).to_le_bytes());r.extend(body);r.push(0x8f);r}
 fn p(k:Kind,b:&[u8])->Result<Parsed,Error>{interpret(&k.request().unwrap(),&rx(k,b))}
 fn ready()->Studio{let mut s=Studio::default();s.connect().unwrap();s}
 #[test]fn units_strict(){assert_eq!(p(Kind::Units,&[0]).unwrap().value,Data::UnitMetric(true));assert!(p(Kind::Units,&[2]).is_err());}
 #[test]fn time_format_strict(){assert_eq!(p(Kind::TimeFormat,&[1,1,2]).unwrap().value,Data::Hour24(false));assert!(p(Kind::TimeFormat,&[2,1,2]).is_err());}
 #[test]fn duration_le(){assert_eq!(p(Kind::Duration,&[5,0]).unwrap().value,Data::Number(5));assert!(p(Kind::Duration,&[5]).is_err());}
 #[test]fn brightness_range(){assert!(p(Kind::Brightness,&[101]).is_err());assert_eq!(p(Kind::Brightness,&[60]).unwrap().value,Data::Number(60));}
 #[test]fn battery_state_strict(){assert_eq!(p(Kind::BatteryState,&[0,68,1]).unwrap().value,Data::BatteryState{percent:68,charging:false,saving:true});assert!(p(Kind::BatteryState,&[1]).is_err());}
 #[test]fn unknown_is_opaque(){let tx=[0x6f,0xff,0x70,1,0,0,0x8f];let rx=[0x6f,0xff,0x80,1,0,42,0x8f];assert_eq!(interpret(&tx,&rx).unwrap().evidence,Evidence::Opaque);}
 #[test]fn empty_not_zero(){assert_eq!(p(Kind::Duration,&[]).unwrap().value,Data::Empty);}
 #[test]fn tlv_duplicate_rejected(){assert!(tlvs(&[1,1,0,1,1,1]).is_err());}
 #[test]fn tlv_truncation_rejected(){assert!(tlvs(&[7,4,0]).is_err());}
 #[test]fn capabilities_unmapped(){assert_eq!(p(Kind::Capabilities,&[2,8,0x38,0x89,0xcd,0,3,0,0,0]).unwrap().evidence,Evidence::Partial);}
 #[test]fn watchface_residual(){assert_eq!(p(Kind::WatchfaceList,&[0,0,0,0,42]).unwrap().value,Data::Watchfaces{ids:vec![0],residual:vec![42]});}
 #[test]fn weather_not_coerced(){assert_eq!(p(Kind::WeatherAmbiguous,&[1,0]).unwrap().value,Data::WeatherUnresolved(vec![1,0]));}
 #[test]fn mask_unknown_high_bits(){assert_eq!(p(Kind::FeatureMask,&[1,0,0,0x80]).unwrap().value,Data::Mask{raw:0x80000001,active_sdk_bits:vec![0],unknown_high_bits:0x80000000});}
 #[test]fn alarm_fields(){assert_eq!(p(Kind::HeartRateAlarm,&[150,30,0]).unwrap().value,Data::HeartAlarm{upper:150,lower:30,enabled:false});}
 #[test]fn missing_count_types_not_zero(){let tx=[0x6f,0xbe,0x70,11,0,0,2,8,0,0,0,0,0,0,0,0,0x8f];let rx=[0x6f,0xbe,0x80,4,0,2,2,1,0,0x8f];assert_eq!(interpret(&tx,&rx).unwrap().value,Data::ActivityCounts(vec![(2,1)]));}
 #[test]fn wrong_opcode(){let tx=Kind::Brightness.request().unwrap();assert_eq!(interpret(&tx,&rx(Kind::Battery,&[40])),Err(Error::BadResponse));}
 #[test]fn write_frame_denied(){let mut tx=Kind::Brightness.request().unwrap();tx[2]=0x71;assert_eq!(interpret(&tx,&rx(Kind::Brightness,&[40])),Err(Error::BadRequest));}
 #[test]fn synthetic_requires_link(){assert_eq!(synthetic(&Studio::default(),Kind::Units),Err(Error::Offline));}
 #[test]fn unknown_not_invented(){let s=ready();assert_eq!(synthetic(&s,Kind::WatchfaceId),Err(Error::NotModeled));}
 #[test]fn settings_roundtrip(){let mut s=ready();let id=s.connect().unwrap();s.full_access(id,true,60).unwrap();s.apply(id,Settings{brightness:40,display_secs:10,metric:false,hour24:false},None).unwrap();for(k,value)in [(Kind::Brightness,Data::Number(40)),(Kind::Duration,Data::Number(10)),(Kind::Units,Data::UnitMetric(false)),(Kind::TimeFormat,Data::Hour24(false))]{assert_eq!(interpret(&k.request().unwrap(),&synthetic(&s,k).unwrap()).unwrap().value,value);}}
 #[test]fn pending_blocks_settings_read(){let mut s=ready();let id=s.connect().unwrap();s.full_access(id,true,60).unwrap();let _=s.apply(id,Settings::default(),Some(TransactionFault::TimeoutBeforeCommit));assert_eq!(synthetic(&s,Kind::Units),Err(Error::Pending));assert!(synthetic(&s,Kind::Battery).is_ok());}
}
