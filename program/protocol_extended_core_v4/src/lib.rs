//! H008a: additional historical decoders, B45 metadata and isolated screen model.
//! No transport, no physical writes. Unknown codes and aggregate mask bits remain raw.
use ls16_protocol_model::{self as base,Parsed,Evidence};
use ls16_protocol_replay::frame;
use ls16_protocol_common_v2::{self as common,Policy};

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Kind{DeviceId,UserProfile,DeviceInfoB45,FaceStyles,ContactCount,Language,SupportedLanguages,BluetoothIndicator,UserOptions,WorkoutIndicator,SleepIndicator,Sedentary,Binding,ReminderCounts,SocialMask,Raise,Aod}
pub use ls16_protocol_metadata_screen_v3::{ByteOrder,ModuleWord,Modules};
#[derive(Debug,Clone,PartialEq,Eq)]pub enum Value{
 Legacy(Parsed),Modules(Modules),PrivateDeviceId{utf8_bytes:usize},PrivateUserProfile{gender_code:u8,age:u8,height_raw:u8,weight_raw:u16},
 FaceStyles{codes:[u8;8]},ContactCount(u32),LanguageCode(u8),LanguageList{current:u8,default:u8,codes:Vec<u8>},LanguageListUnresolved(Vec<u8>),
 Indicator(bool),Options(Vec<(u8,Vec<u8>)>),
 Sedentary{interval_raw:u8,start:[u8;2],end:[u8;2],pause:bool,pause_start:[u8;2],pause_end:[u8;2],unknown:[u8;3]},
 BindingRaw(u8),ReminderCounts{reminders:u8,alarms:u8},
 SocialMask{raw:[u8;32],set_bits:u32},
 Feature{mask:u32,bit:u8,enabled:bool},
 PrivateGoals(ls16_protocol_history_v4::Goals),PrivateActivity(ls16_protocol_history_v4::Activity)
}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Decoded{pub kind:Option<Kind>,pub evidence:Evidence,pub value:Value}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Error{Request,Response,Shape,Range}
impl Kind{
 pub fn request(self)->[u8;7]{
  let(op,sel)=match self{
   Self::DeviceId=>(2,0),Self::UserProfile=>(0x30,0),Self::DeviceInfoB45=>(3,8),Self::FaceStyles=>(5,0),Self::ContactCount=>(6,0),
   Self::Language=>(0x0b,0),Self::SupportedLanguages=>(0x0b,1),Self::BluetoothIndicator=>(0x19,2),
   Self::UserOptions=>(0x32,0),Self::WorkoutIndicator=>(0x41,0),Self::SleepIndicator=>(0x41,1),
   Self::Sedentary=>(0x5e,0),Self::Binding=>(0x94,0),Self::ReminderCounts=>(0x9c,0),
   Self::SocialMask=>(0x9e,0),Self::Raise=>(0x90,14),Self::Aod=>(0x90,24)
  };[0x6f,op,0x70,1,0,sel,0x8f]
 }
}
pub const KINDS:[Kind;17]=[Kind::DeviceId,Kind::UserProfile,Kind::DeviceInfoB45,Kind::FaceStyles,Kind::ContactCount,Kind::Language,Kind::SupportedLanguages,Kind::BluetoothIndicator,Kind::UserOptions,Kind::WorkoutIndicator,Kind::SleepIndicator,Kind::Sedentary,Kind::Binding,Kind::ReminderCounts,Kind::SocialMask,Kind::Raise,Kind::Aod];
pub fn classify(tx:&[u8])->Option<Kind>{KINDS.into_iter().find(|k|k.request().as_slice()==tx)}
fn tlv(b:&[u8])->Result<Vec<(u8,Vec<u8>)>,Error>{
 ls16_protocol_core_v1::tlvs(b,ls16_protocol_core_v1::TlvPolicy::EXTENDED).map(|v|v.into_iter().map(|(k,b)|(k,b.to_vec())).collect()).map_err(|_|Error::Shape)
}
fn word(b:&[u8])->Result<u32,Error>{ls16_protocol_core_v1::word_le(b).map_err(|_|Error::Shape)}
pub fn modules(body:&[u8])->Result<Modules,Error>{ls16_protocol_metadata_screen_v3::modules(body).map_err(|_|Error::Shape)}
fn indicator(b:&[u8],tag:u8)->Result<bool,Error>{common::indicator(b,tag).ok_or(Error::Shape)}
pub fn interpret(tx:&[u8],rx:&[u8])->Result<Decoded,Error>{
 if !frame(tx,0x70){return Err(Error::Request)}
 if !frame(rx,0x80)||tx[1]!=rx[1]{return Err(Error::Response)}
 let b=&rx[5..rx.len()-1];let kind=classify(tx);
 if ls16_protocol_history_v4::goal_request(tx){if let Some(g)=ls16_protocol_history_v4::goals(b){return Ok(Decoded{kind:None,evidence:Evidence::Partial,value:Value::PrivateGoals(g)})}}
 if b.is_empty()||kind.is_none(){
  let parsed=base::interpret(tx,rx).map_err(|_|Error::Shape)?;
  return Ok(Decoded{kind,evidence:parsed.evidence,value:Value::Legacy(parsed)})
 }
 let k=kind.unwrap();
 let(evidence,value)=match k{
  Kind::DeviceId=>{
   // SDK_GetDeviceID decodes UTF-8. Expose only validated length, never the ID.
   let text=std::str::from_utf8(b).map_err(|_|Error::Shape)?;
   if text.is_empty()||text.chars().any(char::is_control){return Err(Error::Shape)}
   (Evidence::SdkAndCapture,Value::PrivateDeviceId{utf8_bytes:b.len()})
  },
  Kind::UserProfile=>{let v=common::profile(b).ok_or(Error::Shape)?;(Evidence::Partial,Value::PrivateUserProfile{gender_code:v.gender_code,age:v.age,height_raw:v.height_raw,weight_raw:v.weight_raw})},
  Kind::DeviceInfoB45=>(Evidence::Partial,Value::Modules(modules(b)?)),
  Kind::FaceStyles=>(Evidence::Partial,Value::FaceStyles{codes:b.try_into().map_err(|_|Error::Shape)?}),
  Kind::ContactCount=>{let _=word(b)?;let n=common::contact_count(b).ok_or(Error::Range)?;(Evidence::SdkAndCapture,Value::ContactCount(n))},
  Kind::Language=>match b{[n]=>(Evidence::SdkAndCapture,Value::LanguageCode(*n)),_=>return Err(Error::Shape)},
  Kind::SupportedLanguages=>match common::supported_languages(b){
   Some(codes)=>(Evidence::Partial,Value::LanguageList{current:b[0],default:b[1],codes:codes.to_vec()}),
   None=>return Ok(Decoded{kind,evidence:Evidence::Opaque,value:Value::LanguageListUnresolved(b.to_vec())}),
  },
  Kind::BluetoothIndicator=>(Evidence::SdkAndCapture,Value::Indicator(indicator(b,2)?)),
  Kind::WorkoutIndicator=>(Evidence::SdkAndCapture,Value::Indicator(indicator(b,0)?)),
  Kind::SleepIndicator=>(Evidence::SdkAndCapture,Value::Indicator(indicator(b,1)?)),
  Kind::UserOptions=>{
   let f=tlv(b)?;if f.is_empty(){return Err(Error::Shape)}
   (Evidence::Partial,Value::Options(f))
  }
  Kind::Sedentary=>{let v=common::sedentary(b,Policy::Validated).ok_or(Error::Shape)?;(Evidence::Partial,Value::Sedentary{interval_raw:v.interval_raw,start:v.start,end:v.end,pause:v.pause_raw==1,pause_start:v.pause_start,pause_end:v.pause_end,unknown:v.unknown})},
  Kind::Binding=>match b{[v]=>(Evidence::Partial,Value::BindingRaw(*v)),_=>return Err(Error::Shape)},
  Kind::ReminderCounts=>{let (r,a)=common::reminder_counts(b,Policy::Validated).ok_or(Error::Shape)?;(Evidence::SdkAndCapture,Value::ReminderCounts{reminders:r,alarms:a})},
  Kind::SocialMask=>{let (raw,set_bits)=common::social(b).ok_or(Error::Shape)?;(Evidence::Partial,Value::SocialMask{raw,set_bits})},
  Kind::Raise|Kind::Aod=>{let bit=if k==Kind::Raise{14}else{24};let(mask,enabled)=common::mask_bit(b,bit).ok_or(Error::Shape)?;
   (Evidence::Partial,Value::Feature{mask,bit,enabled})}
 };
 Ok(Decoded{kind:Some(k),evidence,value})
}
/// Requires independently verified replay provenance; never a complete-history claim.
pub fn interpret_counted_activity(tx:&[u8],rx:&[u8],ct:&[u8],cr:&[u8])->Result<Decoded,Error>{
 let activity=ls16_protocol_history_v4::counted_activity(tx,rx,ct,cr).map_err(|_|Error::Shape)?;
 Ok(Decoded{kind:None,evidence:Evidence::Partial,value:Value::PrivateActivity(activity)})
}
pub use ls16_protocol_metadata_screen_v3::{clock_payload, ota_evidence, OtaEvidence, ScreenProfile, ScreenGet, FIND_WATCH};
pub use ls16_protocol_common_v2::B45_BRIGHTNESS_LEVELS;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct ScreenState(ls16_protocol_metadata_screen_v3::ScreenState);
impl ScreenState{
 pub fn new(brightness:u8,duration:u16,mask:u32)->Result<Self,Error>{ls16_protocol_metadata_screen_v3::ScreenState::new(brightness,duration,mask).map(Self).map_err(|_|Error::Range)}
 pub fn brightness(self)->u8{self.0.brightness()} pub fn duration(self)->u16{self.0.duration()} pub fn mask(self)->u32{self.0.mask()}
 pub fn raise(self)->bool{self.0.raise()} pub fn aod(self)->bool{self.0.aod()}
 pub fn profile(&mut self,p:ScreenProfile){self.0.profile(p)}
 pub fn response(self,q:ScreenGet)->Vec<u8>{self.0.response(q)}
}
#[cfg(test)]mod tests{
 use super::*;use ls16_protocol_replay::unhex;
 const MODULE:&str="6f0380450008010301000002020008030200090402000005012d0704001650010a04010001130b04010001130c0400683d180d04000000010e0401000000080402d00600090401b016008f";
 fn rx(k:Kind,b:&[u8])->Vec<u8>{let mut v=vec![0x6f,k.request()[1],0x80];v.extend((b.len()as u16).to_le_bytes());v.extend(b);v.push(0x8f);v}
 fn p(k:Kind,b:&[u8])->Result<Decoded,Error>{interpret(&k.request(),&rx(k,b))}
 #[test]fn module_words(){let r=unhex(MODULE).unwrap();let v=interpret(&Kind::DeviceInfoB45.request(),&r).unwrap();let Value::Modules(m)=v.value else{panic!()};assert_eq!(m.words.len(),8);assert_eq!(m.words[0].word,0x00165001);assert_eq!(m.words[6].word,0x0006d002);assert_eq!(m.words[7].word,0x0016b001);assert_eq!(v.evidence,Evidence::Partial);}
 #[test]fn module_wrong_version_rejected(){let mut r=unhex(MODULE).unwrap();r[25]=46;assert!(interpret(&Kind::DeviceInfoB45.request(),&r).is_err());}
 #[test]fn module_wrong_order_rejected(){let mut r=unhex(MODULE).unwrap();r[6]=2;assert!(interpret(&Kind::DeviceInfoB45.request(),&r).is_err());}
 #[test]fn module_word_not_presence(){let mut r=unhex(MODULE).unwrap();r[29]=0x77;let v=interpret(&Kind::DeviceInfoB45.request(),&r);assert!(v.is_ok());}
 #[test]fn contact_count_not_screen(){assert_eq!(p(Kind::ContactCount,&[1,2,0,0]).unwrap().value,Value::ContactCount(513));assert!(p(Kind::ContactCount,&[0xff;4]).is_err());}
 #[test]fn language_code_not_name(){assert_eq!(p(Kind::Language,&[11]).unwrap().value,Value::LanguageCode(11));assert!(p(Kind::Language,&[11,0]).is_err());}
 #[test]fn unsupported_list_opaque(){assert_eq!(p(Kind::SupportedLanguages,&[11]).unwrap().evidence,Evidence::Opaque);}
 #[test]fn flags_require_tag(){assert_eq!(p(Kind::WorkoutIndicator,&[0,1,0]).unwrap().value,Value::Indicator(false));assert!(p(Kind::SleepIndicator,&[0,1,0]).is_err());assert!(p(Kind::BluetoothIndicator,&[2,1,2]).is_err());}
 #[test]fn duplicate_tlv_denied(){assert!(p(Kind::UserOptions,&[1,1,0,1,1,1]).is_err());}
 #[test]fn truncated_tlv_denied(){assert!(p(Kind::UserOptions,&[1,3,0]).is_err());}
 #[test]fn alarm_counts(){assert_eq!(p(Kind::ReminderCounts,&[0,3]).unwrap().value,Value::ReminderCounts{reminders:0,alarms:3});assert!(p(Kind::ReminderCounts,&[0,255]).is_err());}
 #[test]fn binding_raw(){assert_eq!(p(Kind::Binding,&[1]).unwrap().value,Value::BindingRaw(1));assert_eq!(p(Kind::Binding,&[1]).unwrap().evidence,Evidence::Partial);}
 #[test]fn social_mask_preserved(){let mut b=[0;32];b[0]=0x81;assert_eq!(p(Kind::SocialMask,&b).unwrap().value,Value::SocialMask{raw:b,set_bits:2});assert!(p(Kind::SocialMask,&b[..31]).is_err());}
 #[test]fn sedentary_shape(){let b=[255,60,9,0,21,0,20,0,1,12,0,14,0];assert!(p(Kind::Sedentary,&b).is_ok());let mut c=b;c[2]=24;assert!(p(Kind::Sedentary,&c).is_err());}
 #[test]fn face_style_raw(){assert_eq!(p(Kind::FaceStyles,&[0,1,0,0,0,0,0,0]).unwrap().evidence,Evidence::Partial);}
 #[test]fn mask_selection(){assert_eq!(p(Kind::Raise,&[0xf8,0xd3,0,0]).unwrap().value,Value::Feature{mask:0xd3f8,bit:14,enabled:true});assert_eq!(p(Kind::Aod,&[0xf8,0xd3,0,0]).unwrap().value,Value::Feature{mask:0xd3f8,bit:24,enabled:false});}
 #[test]fn screen_transition(){let mut s=ScreenState::new(100,15,0xd3f8).unwrap();s.profile(ScreenProfile::Economy);assert_eq!((s.brightness(),s.duration(),s.mask(),s.raise(),s.aod()),(20,5,0x93f8,false,false));assert_eq!(s.response(ScreenGet::Raise),unhex("6f90800400f89300008f").unwrap());}
 #[test]fn preserve_other_bits(){let mut s=ScreenState::new(100,15,0xffffffff).unwrap();s.profile(ScreenProfile::Economy);assert_eq!(s.mask(),0xffffffff&!((1<<14)|(1<<24)));s.profile(ScreenProfile::Normal);assert!(s.raise()&&!s.aod());assert_eq!(s.mask()&!((1<<14)|(1<<24)),0xffffffff&!((1<<14)|(1<<24)));}
 #[test]fn screen_range(){assert!(ScreenState::new(101,5,0).is_err());assert!(ScreenState::new(20,0,0).is_err());}
 #[test]fn empty_not_zero(){assert_eq!(p(Kind::ContactCount,&[]).unwrap().evidence,Evidence::Empty);}
 #[test]fn unknown_delegated(){let tx=base::Kind::Battery.request().unwrap();let r=unhex("6f08800100448f").unwrap();assert!(matches!(interpret(&tx,&r).unwrap().value,Value::Legacy(_)));}
 #[test]fn response_opcode_mismatch(){assert!(interpret(&Kind::ContactCount.request(),&rx(Kind::Language,&[11])).is_err());}
}

#[cfg(test)]mod private_tests{
 use super::*;
 fn decode(k:Kind,b:&[u8])->Result<Decoded,Error>{
  let mut rx=vec![0x6f,k.request()[1],0x80];rx.extend((b.len()as u16).to_le_bytes());rx.extend(b);rx.push(0x8f);interpret(&k.request(),&rx)
 }
 #[test]fn device_id_redacted(){let d=decode(Kind::DeviceId,b"TESTID000000").unwrap();assert_eq!(d.value,Value::PrivateDeviceId{utf8_bytes:12});assert!(!format!("{d:?}").contains("TESTID"));}
 #[test]fn id_invalid_utf8_rejected(){assert!(decode(Kind::DeviceId,&[255]).is_err());assert!(decode(Kind::DeviceId,b"TEST\n").is_err());}
 #[test]fn profile_layout_le(){let d=decode(Kind::UserProfile,&[1,30,170,0x34,0x12]).unwrap();assert_eq!(d.value,Value::PrivateUserProfile{gender_code:1,age:30,height_raw:170,weight_raw:0x1234});assert_eq!(d.evidence,Evidence::Partial);}
 #[test]fn reject_unknown_profile_layout(){assert!(decode(Kind::UserProfile,&[1,2,3,4]).is_err());assert!(decode(Kind::UserProfile,&[0;9]).is_err());}
 #[test]fn empty_still_empty(){assert_eq!(decode(Kind::UserProfile,&[]).unwrap().evidence,Evidence::Empty);}
}
