//! Shared historical B45 layout and pure synthetic screen codec. No I/O or hardware.
#![forbid(unsafe_code)]
pub const FIND_WATCH: [u8; 1] = [34];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum OtaEvidence {
    Unverified = 0,
    Corroborated = 1,
    VersionOnly = 2,
    AttributionConflict = 3,
}

pub fn ota_evidence(model: &str) -> OtaEvidence {
    match model.trim().to_ascii_uppercase().as_str() {
        "LS05" | "LS11" | "LS11001" | "LS16" | "LS16002" | "LS18" | "LS24" | "HF006"
        | "R001" | "R001P" | "HSS02" => OtaEvidence::Corroborated,
        "S003" | "HF010" => OtaEvidence::VersionOnly,
        "HSR03" => OtaEvidence::AttributionConflict,
        _ => OtaEvidence::Unverified,
    }
}

#[cfg(test)]
#[test]
fn archive_attribution_requires_an_exact_known_model() {
    assert_eq!(ota_evidence(" ls16002 "), OtaEvidence::Corroborated);
    assert_eq!(ota_evidence("LS16002X"), OtaEvidence::Unverified);
    assert_eq!(ota_evidence("HF010"), OtaEvidence::VersionOnly);
    assert_eq!(ota_evidence("HSR03"), OtaEvidence::AttributionConflict);
}

/// Sets local date/time with an explicit UTC offset while retaining 12/24-hour format.
pub fn clock_payload(year: u16, date_time: [u8; 5], offset_minutes: i16) -> Option<[u8; 12]> {
    let [month, day, hour, minute, second] = date_time;
    if !(2000..=2099).contains(&year) || !(1..=12).contains(&month) || hour > 23
        || minute > 59 || second > 59 || !(-720..=840).contains(&offset_minutes)
    {
        return None;
    }
    let month_days = [31, if year % 4 == 0 { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if day == 0 || day > month_days[usize::from(month - 1)] {
        return None;
    }
    let [lo, hi] = year.to_le_bytes();
    let offset = offset_minutes.unsigned_abs();
    Some([lo, hi, month, day, hour, minute, second, 0, 0, u8::from(offset_minutes > 0),
        (offset / 60) as u8, (offset % 60) as u8])
}

#[cfg(test)]
#[test]
fn clock_encodes_local_time_and_signed_offset() {
    assert_eq!(clock_payload(2026, [12, 3, 9, 15, 4], -180), Some([234, 7, 12, 3, 9, 15, 4, 0, 0, 0, 3, 0]));
    assert_eq!(clock_payload(2028, [2, 29, 9, 15, 4], 345).unwrap()[9..], [1, 5, 45]);
    assert!(clock_payload(2026, [2, 29, 9, 15, 4], 0).is_none());
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ByteOrder{Big,Little}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct ModuleWord{pub tag:u8,pub image_id:u16,pub sdk_name:&'static str,pub wire:[u8;4],pub order:ByteOrder,pub word:u32}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Modules{pub version:&'static str,pub words:Vec<ModuleWord>}
const ORDER:[(u8,usize);13]=[(1,3),(2,2),(3,2),(4,2),(5,1),(7,4),(10,4),(11,4),(12,4),(13,4),(14,4),(8,4),(9,4)];
pub fn modules(body:&[u8])->Result<Modules,ls16_protocol_core_v1::Error>{
 let Some((&8,rest))=body.split_first()else{return Err(ls16_protocol_core_v1::Error::Tag)};
 let fields=ls16_protocol_core_v1::tlvs(rest,ls16_protocol_core_v1::TlvPolicy::EXTENDED)?;
 if fields.len()!=ORDER.len()||!fields.iter().zip(ORDER).all(|((t,v),(tag,n))|*t==tag&&v.len()==n){return Err(ls16_protocol_core_v1::Error::Tag)}
 for ((_,actual),expected) in fields.iter().take(5).zip([&[1,0,0][..],&[0,8],&[0,9],&[0,0],&[45]]){
  if *actual!=expected{return Err(ls16_protocol_core_v1::Error::Tag)}
 }
 let spec=[(7,0x2791,"IMG_SBL",ByteOrder::Big),(10,0x2794,"IMG_DSPSYSTEM",ByteOrder::Big),
  (11,0x2795,"IMG_DSPAPP",ByteOrder::Big),(12,0x2797,"IMG_DSPCONFIG",ByteOrder::Big),
  (13,0x2796,"IMG_MCUCONFIG",ByteOrder::Big),(14,0x2798,"IMG_ANC",ByteOrder::Little),
  (8,0x279d,"IMG_STACKPATCH",ByteOrder::Little),(9,0x279c,"IMG_SYSPATCH",ByteOrder::Little)];
 let mut words=Vec::new();for((tag,image_id,sdk_name,order),(_,v))in spec.into_iter().zip(fields.into_iter().skip(5)){
  let wire:[u8;4]=v.try_into().map_err(|_|ls16_protocol_core_v1::Error::Tag)?;
  let word=match order{ByteOrder::Big=>u32::from_be_bytes(wire),ByteOrder::Little=>u32::from_le_bytes(wire)};
  words.push(ModuleWord{tag,image_id,sdk_name,wire,order,word});
 }
 Ok(Modules{version:"V1.0.0R0.8T0.9H0.0B45",words})
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ScreenError{Range}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ScreenProfile{Economy,Normal}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct ScreenState{brightness:u8,duration:u16,mask:u32}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ScreenGet{Brightness,Duration,Mask,Raise,Aod}
impl ScreenGet{
 pub const ALL:[Self;5]=[Self::Brightness,Self::Duration,Self::Mask,Self::Raise,Self::Aod];
 pub fn request(self)->[u8;7]{let(op,sel)=match self{Self::Brightness=>(7,0),Self::Duration=>(0x25,0),Self::Mask=>(0x90,0),Self::Raise=>(0x90,14),Self::Aod=>(0x90,24)};[0x6f,op,0x70,1,0,sel,0x8f]}
 pub fn classify(tx:&[u8])->Option<Self>{Self::ALL.into_iter().find(|k|k.request().as_slice()==tx)}
}
impl ScreenState{
 pub fn new(brightness:u8,duration:u16,mask:u32)->Result<Self,ScreenError>{
  if brightness>100||!(1..=60).contains(&duration){return Err(ScreenError::Range)}
  Ok(Self{brightness,duration,mask})
 }
 pub fn brightness(self)->u8{self.brightness}pub fn duration(self)->u16{self.duration}pub fn mask(self)->u32{self.mask}
 pub fn raise(self)->bool{self.mask&(1<<14)!=0}pub fn aod(self)->bool{self.mask&(1<<24)!=0}
 /// Pure virtual change, preserving all other bits including unknown bits.
 pub fn profile(&mut self,p:ScreenProfile){
  self.brightness=if p==ScreenProfile::Economy{20}else{60};self.duration=5;
  self.mask&=!((1<<14)|(1<<24));if p==ScreenProfile::Normal{self.mask|=1<<14}
 }
 pub fn response(self,q:ScreenGet)->Vec<u8>{
  let tx=q.request();let body=match q{ScreenGet::Brightness=>vec![self.brightness],ScreenGet::Duration=>self.duration.to_le_bytes().to_vec(),_=>self.mask.to_le_bytes().to_vec()};
  ls16_protocol_core_v1::encode_frame(tx[1],0x80,&body).expect("bounded screen response")
 }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn screen_grid(){for b in [0,1,20,60,100]{for d in [1,5,60]{for mask in [0,1<<14,1<<24,u32::MAX]{let mut s=ScreenState::new(b,d,mask).unwrap();for q in ScreenGet::ALL{let r=s.response(q);assert!(ls16_protocol_core_v1::parse_response(&r,q.request()[1],0x80).is_ok());assert_eq!(ScreenGet::classify(&q.request()),Some(q))}s.profile(ScreenProfile::Economy);assert_eq!(s.mask(),mask&!((1<<14)|(1<<24)));s.profile(ScreenProfile::Normal);assert_eq!(s.mask(),(mask&!((1<<14)|(1<<24)))|1<<14)}}}}
 #[test]fn screen_invalid(){for (b,d) in [(101,5),(255,5),(0,0),(20,61),(0,65535)]{assert_eq!(ScreenState::new(b,d,0),Err(ScreenError::Range))}}
 #[test]fn module_invalid(){assert!(modules(&[]).is_err());assert!(modules(&[8]).is_err());assert!(modules(&[7,1,3,1,0,0]).is_err())}
}
