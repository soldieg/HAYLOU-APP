//! Verified official OTA package acquisition/extraction. This is never a physical flash dump.
use crate::device_card::fetch_public;
use sha2::{Digest,Sha256};
use std::{fs,io::{Cursor,Read,Write},path::{Path,PathBuf},sync::mpsc::Sender,time::{SystemTime,UNIX_EPOCH}};
const URL:&str="https://ls-app-file.haylou.com/firmwares/LS16_V1.0.0B45.zip";
const ZIP_NAME:&str="LS16_V1.0.0B45.zip";
const BIN_NAME:&str="Core1.0.0B45(LS16).bin";
const MEMBER:&str="LS16_V1.0.0B45/Core1.0.0B45(LS16).bin";
const ZIP_SHA:&str="7cb47382ee437dcf8be6df71b96cb7492035d01eeccbf5f469e03aedb141f776";
const BIN_SHA:&str="30c94c2172c9e63a7c8b0dcf4c6f1fc3d2025e2cf128c450a10dc7637bd2da1c";
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn validate(data:&[u8])->Result<Vec<u8>,&'static str>{
 if data.len()!=941008||hash(data)!=ZIP_SHA{return Err("ota_hash_mismatch")}
 let mut z=zip::ZipArchive::new(Cursor::new(data)).map_err(|_|"ota_invalid")?;
 let names:Vec<_>=z.file_names().filter(|n|!n.ends_with('/')).map(str::to_owned).collect();
 if names!=[MEMBER]{return Err("ota_invalid")}
 let mut f=z.by_name(MEMBER).map_err(|_|"ota_invalid")?;
 if f.size()!=1620864{return Err("ota_invalid")}
 let mut b=Vec::new();f.by_ref().take(1620865).read_to_end(&mut b).map_err(|_|"ota_invalid")?;
 if b.len()!=1620864||hash(&b)!=BIN_SHA{return Err("ota_hash_mismatch")}Ok(b)
}
fn write_new(p:&Path,b:&[u8])->Result<(),&'static str>{let mut f=fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(|_|"ota_save_failed")?;f.write_all(b).and_then(|_|f.sync_all()).map_err(|_|"ota_save_failed")}
pub fn extract(data:&[u8],root:&Path)->Result<PathBuf,&'static str>{
 let bin=validate(data)?;
 fs::create_dir_all(root).map_err(|_|"ota_save_failed")?;
 let t=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|"ota_save_failed")?.as_nanos();
 let dir=root.join(format!("LS16-B45-official-OTA-{t}"));fs::create_dir(&dir).map_err(|_|"ota_save_failed")?;
 let result=(||{write_new(&dir.join(ZIP_NAME),data)?;write_new(&dir.join(BIN_NAME),&bin)?;
 let m=serde_json::json!({"source":"manufacturer_public_OTA","url":URL,"model":"LS16","version":"B45","physical_dump":false,"zip_bytes":data.len(),"zip_sha256":ZIP_SHA,"bin_bytes":bin.len(),"bin_sha256":BIN_SHA,"warning":"OTA package only; not installed flash contents; no device write performed"});
 write_new(&dir.join("manifest.json"),serde_json::to_string_pretty(&m).map_err(|_|"ota_save_failed")?.as_bytes())})();
 if result.is_err(){let _=fs::remove_dir_all(&dir);}result?;Ok(dir)
}
pub fn download(root:PathBuf,tx:Sender<Result<PathBuf,&'static str>>){std::thread::spawn(move||{let _=tx.send(fetch_public(URL,941008,30).and_then(|b|extract(&b,&root)));});}
pub fn offline_audit(path:&Path)->bool{fs::read(path).ok().is_some_and(|b|validate(&b).is_ok())}
#[cfg(test)]mod tests{use super::*;#[test]fn reject_nonofficial(){assert!(validate(b"fake").is_err());assert!(validate(&vec![0;941008]).is_err());}}
