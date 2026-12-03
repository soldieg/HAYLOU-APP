//! Shared read-only body codecs. Transport, provenance, presentation and state stay outside.
#![forbid(unsafe_code)]
use ls16_protocol_core_v1 as primitive;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Policy { HistoricalDisplay, Validated }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TextKind { Model,Firmware }
pub fn text(body:&[u8],kind:TextKind,policy:Policy)->Option<String>{
 let (tag,raw)=body.split_first()?;
 if *tag!=match kind{TextKind::Model=>0,TextKind::Firmware=>7}||raw.is_empty(){return None}
 let s=std::str::from_utf8(raw).ok()?;
 let valid=match policy{
 Policy::Validated=>raw.iter().all(|b|b.is_ascii_alphanumeric()||*b==b'.'),
 Policy::HistoricalDisplay=>match kind{
 TextKind::Model=>raw.iter().all(u8::is_ascii_graphic),
 TextKind::Firmware=>{
 if raw.len()>96||!raw.iter().all(u8::is_ascii_graphic){return None}
 let rest=s.strip_prefix('V').or_else(||s.strip_prefix('v'))?;
 rest.as_bytes().first().is_some_and(u8::is_ascii_digit)&&rest.contains('.')&&rest.bytes().filter(u8::is_ascii_digit).count()>=2&&rest.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'))
 }
 }};
 valid.then(||s.to_owned())
}
pub fn raw_byte(b:&[u8])->Option<u8>{match b{[v]=>Some(*v),_=>None}}
pub const B45_BRIGHTNESS_LEVELS: &[u32] = &[20, 40, 60, 80, 100];

pub fn supported_languages(bytes: &[u8]) -> Option<&[u8]> {
    let [current, default, languages @ ..] = bytes else { return None };
    if !(2..=64).contains(&languages.len()) || !languages.contains(current) || !languages.contains(default) {
        return None;
    }
    let mut seen = [false; 256];
    for &code in languages {
        if seen[usize::from(code)] {
            return None;
        }
        seen[usize::from(code)] = true;
    }
    Some(languages)
}

#[cfg(test)]
#[test]
fn single_byte_is_not_a_language_list() {
    assert_eq!(supported_languages(&[11]), None);
    assert_eq!(supported_languages(&[11, 0, 0, 11]), Some(&[0, 11][..]));
    assert_eq!(supported_languages(&[11, 0, 11, 11]), None);
}
pub fn percent(b:&[u8])->Option<u8>{raw_byte(b).filter(|p|*p<=100)}
pub fn brightness(b:&[u8],p:Policy)->Option<u8>{match p{Policy::HistoricalDisplay=>raw_byte(b),Policy::Validated=>percent(b)}}
pub fn duration(b:&[u8])->Option<u16>{Some(u16::from_le_bytes(b.try_into().ok()?))}
pub fn metric(b:&[u8])->Option<bool>{match b{[0]=>Some(true),[1]=>Some(false),_=>None}}
pub fn hour24(b:&[u8])->Option<bool>{match b{[1,1,1]=>Some(true),[1,1,2]=>Some(false),_=>None}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct Battery{pub charging:bool,pub percent:u8,pub saving_raw:u8}
pub fn battery_state(b:&[u8],policy:Policy)->Option<Battery>{
 let [c,p,s]=b else{return None};
 if *c>1||*p>100||(policy==Policy::Validated&&*s>1){return None}
 Some(Battery{charging:*c==1,percent:*p,saving_raw:*s})
}
pub fn indicator(b:&[u8],tag:u8)->Option<bool>{match b{[t,1,v] if *t==tag&&*v<=1=>Some(*v==1),_=>None}}
pub fn contact_count(b:&[u8])->Option<u32>{primitive::word_le(b).ok().filter(|v|*v<=i32::MAX as u32)}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct Profile{pub gender_code:u8,pub age:u8,pub height_raw:u8,pub weight_raw:u16}
pub fn profile(b:&[u8])->Option<Profile>{let [gender,age,height,lo,hi]=b else{return None};Some(Profile{gender_code:*gender,age:*age,height_raw:*height,weight_raw:u16::from_le_bytes([*lo,*hi])})}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct HeartAlarm{pub upper:u8,pub lower:u8,pub flag_raw:u8}
pub fn heart_alarm(b:&[u8],p:Policy)->Option<HeartAlarm>{let [hi,lo,flag]=b else{return None};if p==Policy::Validated&&*flag>1{return None}Some(HeartAlarm{upper:*hi,lower:*lo,flag_raw:*flag})}
pub fn reminder_counts(b:&[u8],p:Policy)->Option<(u8,u8)>{let [r,a]=b else{return None};if p==Policy::Validated&&(*r>127||*a>127){return None}Some((*r,*a))}
pub fn watchface_id(b:&[u8])->Option<u32>{primitive::word_le(primitive::exact_tag(b,2,4).ok()?).ok()}
pub fn mask(b:&[u8])->Option<u32>{primitive::word_le(b).ok()}
pub fn mask_bit(b:&[u8],bit:u8)->Option<(u32,bool)>{let raw=mask(b)?;Some((raw,raw&(1u32.checked_shl(bit.into())?)!=0))}
pub fn social(b:&[u8])->Option<([u8;32],u32)>{let raw:[u8;32]=b.try_into().ok()?;let n=raw.iter().map(|v|v.count_ones()).sum();Some((raw,n))}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct Sedentary{pub interval_raw:u8,pub start:[u8;2],pub end:[u8;2],pub pause_raw:u8,pub pause_start:[u8;2],pub pause_end:[u8;2],pub unknown:[u8;3]}
pub fn sedentary(b:&[u8],policy:Policy)->Option<Sedentary>{
 let [a,i,sh,sm,eh,em,c,d,p,ph,pm,qh,qm]=b else{return None};
 if policy==Policy::Validated&&(*p>1||[*sh,*eh,*ph,*qh].iter().any(|h|*h>=24)||[*sm,*em,*pm,*qm].iter().any(|m|*m>=60)){return None}
 Some(Sedentary{interval_raw:*i,start:[*sh,*sm],end:[*eh,*em],pause_raw:*p,pause_start:[*ph,*pm],pause_end:[*qh,*qm],unknown:[*a,*c,*d]})
}
#[cfg(test)]mod tests{
 use super::*;use Policy::*;
 #[test]fn text_policies(){assert_eq!(text(b"\0LS16002",TextKind::Model,Validated).as_deref(),Some("LS16002"));assert!(text(b"\0LS-1",TextKind::Model,Validated).is_none());assert!(text(b"\0LS-1",TextKind::Model,HistoricalDisplay).is_some());assert!(text(b"\x07V1.0-2",TextKind::Firmware,HistoricalDisplay).is_some());assert!(text(b"\x07V1.0-2",TextKind::Firmware,Validated).is_none());assert!(text(b"\x07A",TextKind::Firmware,Validated).is_some());assert!(text(b"\x07A",TextKind::Firmware,HistoricalDisplay).is_none());for v in [&[][..],&[0][..],&[0,0xff][..],&[0,0][..]]{assert!(text(v,TextKind::Model,Validated).is_none());assert!(text(v,TextKind::Model,HistoricalDisplay).is_none())}}
 #[test]fn brightness_all(){for i in 0..=255{assert_eq!(brightness(&[i],HistoricalDisplay),Some(i));assert_eq!(brightness(&[i],Validated),(i<=100).then_some(i));assert_eq!(percent(&[i]),(i<=100).then_some(i))}assert!(raw_byte(&[]).is_none());assert!(raw_byte(&[1,2]).is_none())}
 #[test]fn duration_all(){for i in 0..=u16::MAX{assert_eq!(duration(&i.to_le_bytes()),Some(i))}assert!(duration(&[1]).is_none());assert!(duration(&[1,2,3]).is_none())}
 #[test]fn units_hours(){for i in 0..=255{assert_eq!(metric(&[i]),match i{0=>Some(true),1=>Some(false),_=>None});assert_eq!(hour24(&[1,1,i]),match i{1=>Some(true),2=>Some(false),_=>None})}assert!(hour24(&[2,1,1]).is_none())}
 #[test]fn battery_policy(){for c in [0,1,2,255]{for p in 0..=255{for s in [0,1,2,255]{assert_eq!(battery_state(&[c,p,s],Validated).is_some(),c<=1&&p<=100&&s<=1);assert_eq!(battery_state(&[c,p,s],HistoricalDisplay).is_some(),c<=1&&p<=100)}}}}
 #[test]fn indicator_all(){for tag in 0..=255{for i in 0..=255{assert_eq!(indicator(&[tag,1,i],tag),(i<=1).then_some(i==1));assert!(indicator(&[tag,1,i],tag.wrapping_add(1)).is_none())}}}
 #[test]fn contacts(){for v in [0,1,i32::MAX as u32,0x80000000,u32::MAX]{assert_eq!(contact_count(&v.to_le_bytes()),(v<=i32::MAX as u32).then_some(v))}assert!(contact_count(&[1,2]).is_none())}
 #[test]fn profile_layout(){assert_eq!(profile(&[9,23,77,0x34,0x12]),Some(Profile{gender_code:9,age:23,height_raw:77,weight_raw:0x1234}));assert!(profile(&[0;6]).is_none())}
 #[test]fn flags_and_counts(){for n in 0..=255{assert_eq!(heart_alarm(&[100,20,n],Validated).is_some(),n<=1);assert_eq!(heart_alarm(&[100,20,n],HistoricalDisplay).unwrap().flag_raw,n);for m in 0..=255{assert_eq!(reminder_counts(&[n,m],Validated).is_some(),n<=127&&m<=127);assert_eq!(reminder_counts(&[n,m],HistoricalDisplay),Some((n,m)))}}}
 #[test]fn masks_and_id(){assert_eq!(watchface_id(&[2,4,1,2,3,4]),Some(0x04030201));assert!(watchface_id(&[3,4,1,2,3,4]).is_none());for i in 0..32{assert_eq!(mask_bit(&(1u32<<i).to_le_bytes(),i),Some((1u32<<i,true)))}assert!(mask_bit(&[0;4],32).is_none());assert_eq!(social(&[255;32]),Some(([255;32],256)));assert!(social(&[0;31]).is_none())}
 #[test]fn sedentary_policy(){let mut a=[9,3,23,59,0,0,8,7,1,1,1,2,2];let x=sedentary(&a,Validated).unwrap();assert_eq!(x.unknown,[9,8,7]);assert_eq!(x.pause_raw,1);for (idx,bad) in [(2,24),(3,60),(4,24),(5,60),(8,2),(9,24),(10,60),(11,24),(12,60)]{let prev=a[idx];a[idx]=bad;assert!(sedentary(&a,Validated).is_none());assert!(sedentary(&a,HistoricalDisplay).is_some());a[idx]=prev;}assert!(sedentary(&a[..12],HistoricalDisplay).is_none())}
}
