//! Pure LS16 byte codecs. No device I/O, replay storage, transport, state or dependencies.
#![forbid(unsafe_code)]
use std::{fmt,num::ParseIntError};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error{ShortFrame,StartMarker,EndMarker,Length,Mode,Opcode,EmptyInteger,IntegerWidth,TruncatedTlv,ZeroTlv,DuplicateTlv,Tag}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Frame<'a>{pub opcode:u8,pub mode:u8,pub body:&'a[u8]}
pub fn parse_frame(raw:&[u8])->Result<Frame<'_>,Error>{
 if raw.len()<6{return Err(Error::ShortFrame)}
 if raw[0]!=0x6f{return Err(Error::StartMarker)}
 if raw.last()!=Some(&0x8f){return Err(Error::EndMarker)}
 let n=usize::from(u16::from_le_bytes([raw[3],raw[4]]));
 if raw.len()-6!=n{return Err(Error::Length)}
 Ok(Frame{opcode:raw[1],mode:raw[2],body:&raw[5..raw.len()-1]})
}
pub fn parse_mode(raw:&[u8],mode:u8)->Result<Frame<'_>,Error>{
 let f=parse_frame(raw)?;if f.mode!=mode{return Err(Error::Mode)}Ok(f)
}
pub fn parse_response(raw:&[u8],opcode:u8,mode:u8)->Result<Frame<'_>,Error>{
 let f=parse_mode(raw,mode)?;if f.opcode!=opcode{return Err(Error::Opcode)}Ok(f)
}
/// Pure byte construction; this does not send or authorize any packet.
pub fn encode_frame(opcode:u8,mode:u8,body:&[u8])->Result<Vec<u8>,Error>{
 let n=u16::try_from(body.len()).map_err(|_|Error::Length)?;
 let mut out=Vec::with_capacity(body.len()+6);
 out.extend_from_slice(&[0x6f,opcode,mode]);out.extend_from_slice(&n.to_le_bytes());out.extend_from_slice(body);out.push(0x8f);Ok(out)
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum HexPolicy{LegacyRadix,StrictDigits}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum HexError{InvalidHex,Digit(ParseIntError)}
impl fmt::Display for HexError{
 fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{match self{Self::InvalidHex=>f.write_str("invalid hex"),Self::Digit(e)=>fmt::Display::fmt(e,f)}}
}
impl std::error::Error for HexError{}
pub fn hex(raw:&[u8])->String{
 const DIGITS:&[u8;16]=b"0123456789abcdef";
 let mut s=String::with_capacity(raw.len().saturating_mul(2));for &x in raw{s.push(DIGITS[(x>>4)as usize]as char);s.push(DIGITS[(x&15)as usize]as char)}s
}
pub fn unhex(s:&str,policy:HexPolicy)->Result<Vec<u8>,HexError>{
 if !s.is_ascii()||s.len()%2!=0{return Err(HexError::InvalidHex)}
 if policy==HexPolicy::StrictDigits&&!s.bytes().all(|b|b.is_ascii_hexdigit()){return Err(HexError::InvalidHex)}
 (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).map_err(HexError::Digit)).collect()
}
pub fn le_u32(raw:&[u8])->Result<u32,Error>{
 if raw.is_empty(){return Err(Error::EmptyInteger)}
 if raw.len()>4{return Err(Error::IntegerWidth)}
 let mut b=[0;4];b[..raw.len()].copy_from_slice(raw);Ok(u32::from_le_bytes(b))
}
pub fn word_le(raw:&[u8])->Result<u32,Error>{Ok(u32::from_le_bytes(raw.try_into().map_err(|_|Error::IntegerWidth)?))}
pub fn word_be(raw:&[u8])->Result<u32,Error>{Ok(u32::from_be_bytes(raw.try_into().map_err(|_|Error::IntegerWidth)?))}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ZeroLength{Allow,Reject}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Duplicates{Allow,Reject}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct TlvPolicy{pub zero:ZeroLength,pub duplicates:Duplicates}
impl TlvPolicy{
 pub const BASE:TlvPolicy=Self{zero:ZeroLength::Allow,duplicates:Duplicates::Reject};
 pub const EXTENDED:TlvPolicy=Self{zero:ZeroLength::Reject,duplicates:Duplicates::Reject};
}
pub type Tlv<'a>=(u8,&'a[u8]);
pub fn tlvs(mut body:&[u8],policy:TlvPolicy)->Result<Vec<Tlv<'_>>,Error>{
 let mut seen=[false;256];let mut fields=Vec::new();
 while !body.is_empty(){
  if body.len()<2{return Err(Error::TruncatedTlv)}
  let tag=body[0];let n=usize::from(body[1]);
  if body.len()-2<n{return Err(Error::TruncatedTlv)}
  if n==0&&policy.zero==ZeroLength::Reject{return Err(Error::ZeroTlv)}
  if seen[tag as usize]&&policy.duplicates==Duplicates::Reject{return Err(Error::DuplicateTlv)}
  seen[tag as usize]=true;fields.push((tag,&body[2..2+n]));body=&body[2+n..];
 }Ok(fields)
}
pub fn exact_tag(body:&[u8],tag:u8,n:usize)->Result<&[u8],Error>{
 if body.len()<2||body.len()-2!=n||body[0]!=tag||usize::from(body[1])!=n{return Err(Error::Tag)}
 Ok(&body[2..])
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn frame_roundtrip_max(){for n in [0,1,255,256,65535]{let body=vec![0x8f;n];let bytes=encode_frame(7,0x80,&body).unwrap();let f=parse_response(&bytes,7,0x80).unwrap();assert_eq!(f.body,body);assert_eq!(f.opcode,7);assert_eq!(f.mode,0x80)}assert_eq!(encode_frame(7,0x80,&vec![0;65536]),Err(Error::Length))}
 #[test]fn mode_opcode(){let b=encode_frame(7,0x80,&[]).unwrap();assert_eq!(parse_mode(&b,0x70),Err(Error::Mode));assert_eq!(parse_response(&b,8,0x80),Err(Error::Opcode))}
 #[test]fn malformed_envelope(){for n in 0..6{assert_eq!(parse_frame(&vec![0;n]),Err(Error::ShortFrame))}let a=encode_frame(7,0x80,&[1]).unwrap();for (i,e) in [(0,Error::StartMarker),(3,Error::Length),(4,Error::Length),(6,Error::EndMarker)]{let mut b=a.clone();b[i]^=1;assert_eq!(parse_frame(&b),Err(e))}}
 #[test]fn hex_all_bytes(){let raw:Vec<_>=(0..=255).collect();let s=hex(&raw);assert_eq!(unhex(&s,HexPolicy::StrictDigits).unwrap(),raw);assert_eq!(unhex(&s.to_uppercase(),HexPolicy::LegacyRadix).unwrap(),raw)}
 #[test]fn hex_compat_policy(){assert_eq!(unhex("+a",HexPolicy::LegacyRadix).unwrap(),vec![10]);assert!(unhex("+a",HexPolicy::StrictDigits).is_err());for s in ["0","-1","gg","é","ff\n"," 0"]{assert!(unhex(s,HexPolicy::StrictDigits).is_err())}assert!(unhex("",HexPolicy::StrictDigits).unwrap().is_empty())}
 #[test]fn integer_boundaries(){assert_eq!(le_u32(&[]),Err(Error::EmptyInteger));assert_eq!(le_u32(&[0;5]),Err(Error::IntegerWidth));for n in 1..=4{let raw=vec![255;n];assert_eq!(le_u32(&raw).unwrap(),((1u64<<(8*n)) as u32).wrapping_sub(1))}}
 #[test]fn endian(){assert_eq!(word_le(&[1,2,3,4]),Ok(0x04030201));assert_eq!(word_be(&[1,2,3,4]),Ok(0x01020304));assert!(word_be(&[1,2,3]).is_err())}
 #[test]fn tlv_zero_and_duplicate(){assert_eq!(tlvs(&[7,0],TlvPolicy::BASE),Ok(vec![(7,&[][..])]));assert_eq!(tlvs(&[7,0],TlvPolicy::EXTENDED),Err(Error::ZeroTlv));let b=[7,1,1,7,1,2];assert_eq!(tlvs(&b,TlvPolicy::BASE),Err(Error::DuplicateTlv));assert_eq!(tlvs(&b,TlvPolicy{zero:ZeroLength::Allow,duplicates:Duplicates::Allow}).unwrap(),vec![(7,&b[2..3]),(7,&b[5..6])]);assert!(tlvs(&[],TlvPolicy::EXTENDED).unwrap().is_empty())}
 #[test]fn tlv_bounds(){for b in [&[1][..],&[1,2,3][..],&[1,1,3,4][..]]{assert_eq!(tlvs(b,TlvPolicy::BASE),Err(Error::TruncatedTlv))}let mut b=vec![1,255];b.extend([0;255]);assert_eq!(tlvs(&b,TlvPolicy::EXTENDED).unwrap()[0].1.len(),255)}
 #[test]fn exact_tag_overflow(){assert_eq!(exact_tag(&[2,1,42],2,1),Ok(&[42][..]));assert!(exact_tag(&[2,1,42],2,usize::MAX).is_err());assert!(exact_tag(&[2],2,0).is_err());assert!(exact_tag(&[3,1,42],2,1).is_err())}
}
