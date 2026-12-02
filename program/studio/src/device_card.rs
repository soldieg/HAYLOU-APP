//! Device reference card. Public catalog metadata, not hardware identity.
use eframe::egui;
use serde_json::Value;
use std::{sync::mpsc::{self,Receiver,TryRecvError},time::Duration};
use crate::{discovery::Found,live::{Reading,State},i18n::tr};
use std::collections::BTreeMap;

const CATALOG:&[u8]=include_bytes!("../evidence/DEVICE_REFERENCE_INDEX_V061.json");
#[derive(Clone,Debug)]
pub struct Reference{model:String,code:String,name:String,shape:String,image:Option<String>,dossier:String,resolution:Option<String>,app_model:Option<String>,latest:Option<String>,versions:Vec<String>}
fn find(model:&str)->Option<Reference>{
 let (_,suffix)=model.rsplit_once(" (")?;
 let code=suffix.strip_suffix(')')?;
 let v:Value=serde_json::from_slice(CATALOG).ok()?;
 let rows=v["devices"].as_array()?;
 let mut matching=rows.iter().filter(|r|r["code"].as_str()==Some(code));
 let r=matching.next()?;if matching.next().is_some(){return None}
 let s=|k:&str|r[k].as_str().map(str::to_owned);
 let image=s("image").filter(|url|url.starts_with("https://ls-app-file.haylou.com/device/")&&!url.contains("..")&&!url.contains('?')&&!url.contains('#'));
 let dossier=s("dossier")?;
 if !dossier.starts_with("Haylou-")||!dossier.ends_with("/README.md")||dossier.contains(".."){return None}
 let versions=r["research_versions"].as_array()?.iter().filter_map(|x|x.as_str().map(str::to_owned)).collect();
 Some(Reference{model:s("code")?,code:s("official_app_code").unwrap_or_else(||"-".into()),name:s("official_app_name").or_else(||s("name"))?,shape:s("shape").unwrap_or_default(),image,dossier,resolution:s("resolution"),app_model:s("official_app_model"),latest:s("latest_collected_ota"),versions})
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Comparison{NotRead,Match,Unconfirmed,Conflict}
fn compare_model(r:&Reference,fields:&BTreeMap<&'static str,Reading>)->Comparison{
 let ids:Vec<&str>=["model","standard_model"].into_iter().filter_map(|k|match fields.get(k){Some(Reading::Text(x))=>Some(x.as_str()),_=>None}).collect();
 if ids.is_empty(){return Comparison::NotRead}
 let is_match=|x:&str|r.model.split(" / ").any(|c|c.eq_ignore_ascii_case(x))||(r.model=="LS16"&&x=="LS16002");
 let n=ids.iter().filter(|x|is_match(x)).count();
 if n==ids.len(){Comparison::Match}else if n>0{Comparison::Conflict}else{Comparison::Unconfirmed}
}
fn compare_firmware(r:&Reference,fw:Option<&str>)->Comparison{
 let Some(fw)=fw else{return Comparison::NotRead};
 if r.model=="LS16"&&fw=="V1.0.0R0.8T0.9H0.0B45"{return Comparison::Match}
 // Only exact strings; never infer compatibility from suffix or order.
 if r.latest.as_deref()==Some(fw)||r.versions.iter().any(|v|v==fw){Comparison::Match}else{Comparison::Unconfirmed}
}
pub(crate) fn fetch_public(url:&str,max:usize,seconds:u32)->Result<Vec<u8>,&'static str>{
 use std::process::{Command,Stdio};
 // URLs are fixed public catalog references. No device name, address, token, or other identifier in requests.
 let mut cmd=Command::new("curl.exe");
 cmd.args(["--disable","--silent","--fail","--max-time",&seconds.to_string(),"--connect-timeout","5","--max-filesize",&max.to_string(),"--proto","=https",url]).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped());
 #[cfg(windows)]{use std::os::windows::process::CommandExt;cmd.creation_flags(0x08000000);}
 let out=cmd.output().map_err(|_|"download_failed")?;
 if !out.status.success()||out.stdout.is_empty()||out.stdout.len()>max{return Err("download_failed")}
 Ok(out.stdout)
}
fn decode_png(bytes:&[u8])->Result<(egui::ColorImage,usize),&'static str>{
 if bytes.len()<24||!bytes.starts_with(b"\x89PNG\r\n\x1a\n")||&bytes[12..16]!=b"IHDR"{return Err("image_invalid")}
 let w=u32::from_be_bytes(bytes[16..20].try_into().unwrap());let h=u32::from_be_bytes(bytes[20..24].try_into().unwrap());
 if w==0||h==0||w>4096||h>4096||u64::from(w)*u64::from(h)>8_388_608{return Err("image_invalid")}
 let im=image::load_from_memory_with_format(bytes,image::ImageFormat::Png).map_err(|_|"image_invalid")?.to_rgba8();
 if im.dimensions()!=(w,h){return Err("image_invalid")}
 Ok((egui::ColorImage::from_rgba_unmultiplied([w as usize,h as usize],im.as_raw()),bytes.len()))
}
#[derive(Default)]
pub struct Card{reference:Option<Reference>,pending:Option<Receiver<Result<(egui::ColorImage,usize),&'static str>>>,texture:Option<egui::TextureHandle>,dimensions:Option<([usize;2],usize)>,failed:bool}
impl Card{
 pub fn select(&mut self,d:&Found){
  *self=Self::default();
  self.reference=find(&d.model);
  if let Some(r)=&self.reference{
   if let Some(url)=r.image.clone().filter(|_|!cfg!(test)){let(tx,rx)=mpsc::channel();self.pending=Some(rx);
    std::thread::spawn(move||{let _=tx.send(fetch_public(&url,8*1024*1024,15).and_then(|b|decode_png(&b)));});
   }
  }
 }
 pub fn draw(&mut self,ui:&mut egui::Ui,d:&Found,state:State,fields:&BTreeMap<&'static str,Reading>){
  if let Some(rx)=&self.pending{
   let result=match rx.try_recv(){Ok(r)=>Some(r),Err(TryRecvError::Disconnected)=>Some(Err("download_failed")),Err(TryRecvError::Empty)=>None};
   if let Some(r)=result{self.pending=None;match r{Ok((im,n))=>{self.dimensions=Some((im.size,n));self.texture=Some(ui.ctx().load_texture("selected_device_reference",im,egui::TextureOptions::LINEAR));},Err(_)=>self.failed=true}}
  }
  ui.group(|ui|{ui.horizontal(|ui|{
   if let Some(t)=&self.texture{let s=t.size_vec2();let factor=(125.0/s.x).min(125.0/s.y);ui.image((t.id(),s*factor));}
   else{ui.vertical(|ui|{ui.label(egui::RichText::new("⌚").size(42.0));if self.pending.is_some(){ui.spinner();ui.ctx().request_repaint_after(Duration::from_millis(200));}else if self.failed{ui.small(tr("Imagem indisponível","Image unavailable"));}else{ui.small(tr("Sem foto específica","No model-specific photo"));}});}
   ui.vertical(|ui|{
    ui.heading(&d.model);
    ui.label(format!("{} {}",tr("Anúncio BLE:","BLE advertisement:"),d.label));
    ui.label(super::state_label(state));
    if let Some(r)=&self.reference{
     ui.label(format!("{} {} | {} | {}",tr("Referência GitHub:","GitHub reference:"),r.name,r.model,r.code));
     ui.label(format!("{} {}",tr("Formato (catálogo):","Shape (catalog):"),match r.shape.as_str(){"CIRCLE"=>tr("Redondo","Round"),"SQUARE"=>tr("Retangular","Rectangular"),_=>tr("Não documentado","Undocumented")}));
     if let Some(res)=&r.resolution{ui.label(format!("{} {res}",tr("Resolução da tela (documentada):","Display resolution (documented):")));}
     if let Some((size,n))=self.dimensions{ui.small(format!("{} {} × {} px | {n} bytes",tr("Imagem recebida:","Downloaded image:"),size[0],size[1]));}
     if let Some(app)=&r.app_model{ui.small(format!("{} {app}",tr("Modelo interno no app oficial:","Internal model in official app:")));}
     ui.small(match compare_model(r,fields){
      Comparison::NotRead=>tr("Identificação pelo anúncio; aguardando leitura física.","Advertisement identification; awaiting physical read."),
      Comparison::Match=>tr("Modelo lido: coincide com a referência.","Read model: matches reference."),
      Comparison::Unconfirmed=>tr("Modelo lido: não confirmado pela referência.","Read model: not confirmed by reference."),
      Comparison::Conflict=>tr("Modelo lido: respostas conflitantes; verificar variante.","Read model: conflicting replies; check variant.")
     });
     let fw=fields.get("firmware").or_else(||fields.get("standard_firmware")).and_then(|v|match v{Reading::Text(s)=>Some(s.as_str()),_=>None});
     if let Some(fw)=fw{ui.label(format!("{} {fw}",tr("Firmware lido:","Read firmware:")));}
     if let Some(latest)=&r.latest{ui.small(format!("{} {latest}",tr("OTA mais recente no acervo:","Latest archived OTA:")));}
     if !r.versions.is_empty(){ui.small(format!("{} {}",tr("Versões relatadas:","Reported versions:"),r.versions.join(", ")));}
     ui.small(match compare_firmware(r,fw){
      Comparison::NotRead=>tr("Firmware: aguardando leitura.","Firmware: awaiting read."),
      Comparison::Match=>tr("Firmware: coincide com uma referência; não comprova a flash.","Firmware: matches a reference; does not verify flash."),
      _=>tr("Firmware: sem correspondência exata nas referências; não implica desatualização.","Firmware: no exact reference match; does not imply it is outdated.")
     });
     if let Some(Reading::Percent(b))=fields.get("battery"){ui.label(format!("{} {b}%",tr("Bateria lida:","Read battery:")));}
     ui.hyperlink_to(tr("Ficha técnica e fontes no GitHub","Technical dossier and sources on GitHub"),format!("https://github.com/soldieg/HAYLOU-APP/blob/main/devices/{}",r.dossier));
    }else{ui.label(tr("Sem correspondência inequívoca no catálogo de imagens.","No unambiguous image-catalog match."));}
   });
  });});
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn card_ls16(){let x=find("Solar Plus / RT3 (LS16)").unwrap();assert_eq!(x.code,"02_89");assert!(x.image.is_some());assert_eq!(x.resolution.as_deref(),Some("466 x 466"));assert!(find("Haylou").is_none());assert!(find("RT3 LS15 (research variant) (LS15)").unwrap().image.is_none());}#[test]fn invalid_png(){assert!(decode_png(b"not a png").is_err());}}

#[cfg(test)]mod comparison_tests{
 use super::*;
 #[test]fn all_dossiers_have_reference(){
 let v:Value=serde_json::from_slice(CATALOG).unwrap();let rows=v["devices"].as_array().unwrap();assert_eq!(rows.len(),39);
 for row in rows{let code=row["code"].as_str().unwrap();let r=find(&format!("Reference ({code})")).unwrap();assert!(r.dossier.ends_with("/README.md"));}
 }
 #[test]fn model_and_version_are_distinct(){
 let r=find("Solar Plus / RT3 (LS16)").unwrap();let mut m=BTreeMap::new();
 assert_eq!(compare_model(&r,&m),Comparison::NotRead);
 m.insert("model",Reading::Text("LS16002".into()));assert_eq!(compare_model(&r,&m),Comparison::Match);
 m.insert("standard_model",Reading::Text("LS15".into()));assert_eq!(compare_model(&r,&m),Comparison::Conflict);
 assert_eq!(compare_firmware(&r,Some("V1.0.0R0.8T0.9H0.0B45")),Comparison::Match);
 assert_eq!(compare_firmware(&r,Some("V9.0B45")),Comparison::Unconfirmed);
 }
}
