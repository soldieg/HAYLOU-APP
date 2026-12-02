//! Device reference card. Public catalog metadata, not hardware identity.
use eframe::egui;
use serde_json::Value;
use std::{sync::mpsc::{self,Receiver,TryRecvError},time::Duration};
use crate::{discovery::Found,live::{Reading,State},i18n::tr};
use std::collections::BTreeMap;

const CATALOG:&[u8]=include_bytes!("../evidence/DEVICE_CARDS_V060.json");
#[derive(Clone,Debug)]
pub struct Reference{model:String,code:String,name:String,shape:String,image:String,generic:bool,dossier:String,resolution:Option<String>}
fn find(model:&str)->Option<Reference>{
 let (_,suffix)=model.rsplit_once(" (")?;
 let codes=suffix.strip_suffix(')')?;
 // Combined aliases can represent different revisions; do not choose a photo arbitrarily.
 let v:Value=serde_json::from_slice(CATALOG).ok()?;
 let rows=v["cards"].as_array()?;
 let mut matching=rows.iter().filter(|r|r["deviceModel"].as_str().is_some_and(|m|codes.split(" / ").any(|c|c==m)));
 let r=matching.next()?;if matching.next().is_some(){return None}
 let s=|k:&str|r[k].as_str().map(str::to_owned);
 let image=s("deviceImg1")?;
 if !image.starts_with("https://ls-app-file.haylou.com/device/")||image.contains("..")||image.contains('?')||image.contains('#'){return None}
 let dossier=s("dossier")?;
 if !dossier.starts_with("Haylou-")||!dossier.ends_with("/README.md")||dossier.contains(".."){return None}
 Some(Reference{model:s("deviceModel")?,code:s("deviceCode")?,name:s("deviceName")?,shape:s("deviceShape")?,image,generic:r["generic_icon"].as_bool().unwrap_or(true),dossier,resolution:s("display_resolution")})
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
   if !r.generic&&!cfg!(test){
    let url=r.image.clone();let(tx,rx)=mpsc::channel();self.pending=Some(rx);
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
     let read=["model","standard_model"].into_iter().find_map(|k|match fields.get(k){Some(Reading::Text(s))=>Some(s.as_str()),_=>None});
     let match_status=match read{Some("LS16002") if r.model=="LS16"=>tr("Modelo lido corresponde à referência LS16.","Read model matches LS16 reference."),Some(x) if x.eq_ignore_ascii_case(&r.model)=>tr("Código lido coincide com o catálogo.","Read code matches catalog."),Some(_)=>tr("Modelo lido não confirmado pela referência; verificar variante.","Read model not confirmed by reference; check variant."),None=>tr("Identificação apenas pelo anúncio; aguardando leitura.","Advertisement match only; awaiting read.")};
     ui.small(match_status);
     if let Some(Reading::Text(fw))=fields.get("firmware").or_else(||fields.get("standard_firmware")){
      ui.label(format!("{} {fw}",tr("Firmware lido:","Read firmware:")));
      if let Some((latest,_))=crate::live::history(&d.model){ui.small(format!("{} {latest}",tr("OTA mais recente no acervo:","Latest archived OTA:")));
       if r.model=="LS16"{ui.small(if fw=="V1.0.0R0.8T0.9H0.0B45"{tr("Firmware coincide com perfil B45 estudado; não verifica a flash.","Firmware matches studied B45 profile; does not verify flash.")}else{tr("Versão diferente do perfil B45 estudado.","Version differs from studied B45 profile.")});}
      }
     }
     if let Some(Reading::Percent(b))=fields.get("battery"){ui.label(format!("{} {b}%",tr("Bateria lida:","Read battery:")));}
     ui.hyperlink_to(tr("Ficha técnica e fontes no GitHub","Technical dossier and sources on GitHub"),format!("https://github.com/soldieg/HAYLOU-APP/blob/main/devices/{}",r.dossier));
    }else{ui.label(tr("Sem correspondência inequívoca no catálogo de imagens.","No unambiguous image-catalog match."));}
   });
  });});
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn card_ls16(){let x=find("Solar Plus / RT3 (LS16)").unwrap();assert_eq!(x.code,"02_89");assert!(!x.generic);assert_eq!(x.resolution.as_deref(),Some("466 x 466"));assert!(find("Haylou").is_none());assert!(find("RT3 LS15 (research variant) (LS15)").is_none());}#[test]fn invalid_png(){assert!(decode_png(b"not a png").is_err());}}
