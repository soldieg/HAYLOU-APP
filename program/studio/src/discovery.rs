//! Advertisement-only discovery. No pairing, writes, or automatic upload.
use btleplug::{api::{Central,Manager as _,Peripheral as _,ScanFilter},platform::{Adapter,Manager,Peripheral}};
use eframe::egui::{self,Color32};
use std::{collections::BTreeMap,sync::mpsc::{self,Receiver,TryRecvError},time::Duration};
use crate::i18n::tr;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Support{Ls16,Offline,Unsupported,Unknown}
// Model codes, marketed names, aliases. Certification/catalog-only entries are not confirmed products.
const MODELS:&[(&str,&str,&[&str])]=&[
 ("LS16","Solar Plus / RT3",&["LS16","LS16002","SOLAR PLUS","SOLAR PLUS RT3","RT3"]),
 ("LS05","Solar",&["LS05","SOLAR"]),("LS11","RS4 Plus",&["LS11","LS11001","RS4 PLUS"]),
 ("LS01","Smart Watch",&["LS01","SMART WATCH"]),("LS02","Smart Watch 2",&["LS02","SMART WATCH 2"]),
 ("LS04","RS3",&["LS04","RS3"]),("LS05S","RT",&["LS05S","RT"]),("LS09A","GS",&["LS09A","GS"]),
 ("LS09B","GST",&["LS09B","GST"]),("LS10","RT2",&["LS10","RT2"]),("LS12","RS4",&["LS12","RS4"]),
 ("LS13","GST Lite",&["LS13","GST LITE"]),("R001","Solar Lite",&["R001","R001P","SOLAR LITE"]),
 ("S001 / HF001","Watch 2 Pro",&["S001","S001P","HF001","LS02 PRO","WATCH 2 PRO"]),
 ("LS17","RS4 Max",&["LS17","RS4 MAX"]),("R002","Watch R8",&["R002","WATCH R8","R8"]),
 ("S002","Watch S8",&["S002","WATCH S8","S8"]),("LS18","Solar Pro",&["LS18","SOLAR PRO"]),
 ("LS19","RS5",&["LS19","RS5"]),("LS21 / HF008","Solar Neo",&["LS21","HF008","SOLAR NEO"]),
 ("LS20 / HF004","Solar 5",&["LS20","HF004","SOLAR 5"]),("LS24 / HF006","Iron N1",&["LS24","HF006","IRON N1"]),
 ("LS23 / HF009","Solar Ultra",&["LS23","HF009","SOLAR ULTRA"]),("S003 / HF010","Watch S6",&["S003","HF010","WATCH S6"]),
 ("LS25 / HF011","Watch 4",&["LS25","HF011","WATCH 4"]),("LS28 / HF014","Iron Neo",&["LS28","HF014","IRON NEO"]),
 ("LS26 / HF012","Watch 4S",&["LS26","HF012","WATCH 4S"]),("LS30","Vibe",&["LS30","VIBE"]),
 ("HCR01","Solar Lite 2",&["HCR01","SOLAR LITE 2"]),("HCS02","Watch 3",&["HCS02","WATCH 3"]),
 ("HSR01","Solar Neo 2",&["HSR01","SOLAR NEO 2"]),("HCS04","Watch Faro",&["HCS04","WATCH FARO","FARO"]),
 ("HSS02","Watch Hyper",&["HSS02","WATCH HYPER","HYPER"]),("HPS02","Velo",&["HPS02","VELO"]),
 ("HF002","GTS (catalog candidate)",&["HF002","GTS"]),("HF003","GTR (catalog candidate)",&["HF003","GTR"]),
 ("LS15","RT3 LS15 (research variant)",&["LS15","HAYLOULS15","RT3 LS15"]),
 ("LS11-551","RS4 Plus LS11-551 (research variant)",&["LS11 551","RS4 PLUS LS11 551"]),
 ("LS05-1","Solar LS05-1 (research variant)",&["LS05 1","SOLAR LS05 1"])
];
fn support(code:&str)->Support{match code{"LS16"=>Support::Ls16,"LS05"|"LS11"=>Support::Offline,_=>Support::Unsupported}}
fn normalized(s:&str)->String{s.to_ascii_uppercase().split(|c:char|!c.is_ascii_alphanumeric()).filter(|s|!s.is_empty()).collect::<Vec<_>>().join(" ")}
fn classify(s:&str)->Option<(String,Support)>{
 let n=normalized(s);let brand=n.split_whitespace().any(|v|v=="HAYLOU");let exact=n.strip_prefix("HAYLOU ").unwrap_or(&n);
 for &(code,name,aliases) in MODELS{for &a in aliases{if exact==a && (brand||a.starts_with("LS")||a.starts_with("HF")||a.starts_with("HC")||a.starts_with("HS")||a.starts_with("HP")||a=="HAYLOULS15"){return Some((format!("{name} ({code})"),support(code)));}}}
 if brand{Some(("Haylou".into(),Support::Unknown))}else{None}
}
fn status(s:Support)->&'static str{match s{Support::Ls16=>tr("LS16: leitura experimental B45","LS16: experimental B45 reader"),Support::Offline=>tr("Firmware no acervo; protocolo físico pendente","Firmware archived; physical protocol pending"),Support::Unsupported=>tr("Modelo reconhecido; sem suporte","Recognized model; not supported"),Support::Unknown=>tr("Haylou detectado; modelo desconhecido","Haylou detected; unknown model")}}
#[derive(Clone,Debug)]pub struct Found{pub label:String,pub model:String,pub support:Support,pub address:String,pub link:Option<(Adapter,Peripheral)>,pub seen_in_scan:bool}
async fn scan()->Result<Vec<Found>,String>{
 let manager=tokio::time::timeout(Duration::from_secs(8),Manager::new()).await.map_err(|_|"BLE manager timeout")?.map_err(|e|e.to_string())?;
 let adapters=tokio::time::timeout(Duration::from_secs(8),manager.adapters()).await.map_err(|_|"BLE adapters timeout")?.map_err(|e|e.to_string())?;
 if adapters.is_empty(){return Err("No Bluetooth LE adapter available".into())}
 let mut rows=BTreeMap::new();
 for a in adapters {
  tokio::time::timeout(Duration::from_secs(8),a.start_scan(ScanFilter::default())).await.map_err(|_|"Scan start timeout")?.map_err(|e|e.to_string())?;
  tokio::time::sleep(Duration::from_secs(6)).await;
  let devices=tokio::time::timeout(Duration::from_secs(8),a.peripherals()).await;
  let _=tokio::time::timeout(Duration::from_secs(5),a.stop_scan()).await;
  for p in devices.map_err(|_|"Scan inventory timeout")?.map_err(|e|e.to_string())?{
   if let Ok(Ok(Some(props)))=tokio::time::timeout(Duration::from_secs(2),p.properties()).await{
    if let Some(label)=props.local_name{if let Some((model,support))=classify(&label){
      let address=p.address().to_string();rows.insert(address.clone(),Found{label,model,support,address,link:Some((a.clone(),p)),seen_in_scan:true});
    }}
   }
  }
 }
 Ok(rows.into_values().collect())
}
pub struct Panel{pending:Option<Receiver<Result<Vec<Found>,String>>>,rows:Vec<Found>,error:Option<String>,scanned:bool}
impl Panel{
 pub fn new()->Self{Self{pending:None,rows:vec![],error:None,scanned:false}}
 pub fn busy(&self)->bool{self.pending.is_some()}
 pub fn poll(&mut self){if let Some(rx)=&self.pending{match rx.try_recv(){Ok(r)=>{self.pending=None;self.scanned=true;match r{Ok(mut v)=>{
   for mut old in std::mem::take(&mut self.rows){
    if !v.iter().any(|row|row.address==old.address){old.seen_in_scan=false;v.push(old);}
   }
   self.rows=v;
  },Err(e)=>self.error=Some(e)}},Err(TryRecvError::Disconnected)=>{self.pending=None;self.error=Some("Scan worker ended".into())},Err(TryRecvError::Empty)=>{}}}}
 pub fn rows(&self)->&[Found]{&self.rows}
 pub fn begin_scan(&mut self){
  if self.busy(){return;}
   let (tx,rx)=mpsc::channel();self.pending=Some(rx);self.error=None;self.scanned=false;
   std::thread::spawn(move||{let result=tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e|e.to_string()).and_then(|rt|rt.block_on(scan()));let _=tx.send(result);});
 }
 pub fn draw(&mut self,ui:&mut egui::Ui)->Option<Found>{
  self.poll();ui.heading(tr("Dispositivos Haylou","Haylou devices"));
  ui.label(tr("Busca Bluetooth LE por anúncios. A busca não conecta nem extrai firmware.","Bluetooth LE advertisement discovery. Scanning does not connect or extract firmware."));
  if ui.add_enabled(!self.busy(),egui::Button::new(tr("Buscar dispositivos","Scan for devices"))).clicked(){
   self.begin_scan();
  }
  if self.busy(){ui.spinner();ui.ctx().request_repaint_after(Duration::from_millis(150));}
  if let Some(e)=&self.error{ui.colored_label(Color32::LIGHT_RED,tr("Falha na busca Bluetooth.","Bluetooth discovery failed."));let _=e;}
  if self.scanned&&self.rows.is_empty(){ui.label(tr("Nenhum Haylou apareceu na busca. Um relógio conectado a outro aplicativo pode parar de anunciar.","No Haylou appeared in the scan. A watch connected to another app may stop advertising."));}
  let mut selected=None;
  for row in &self.rows{
   ui.group(|ui|{ui.strong(&row.model);ui.label(tr("Nome anunciado:","Advertised name:"));ui.label(&row.label);ui.label(status(row.support));if !row.seen_in_scan{ui.small(tr("Visto em busca anterior","Seen in a previous scan"));}
    if ui.add_enabled(!self.busy(),egui::Button::new(tr("Selecionar","Select"))).clicked(){selected=Some(row.clone());}
   });
  }
  ui.separator();ui.collapsing(tr("Catálogo de modelos (39 entradas)","Model catalog (39 entries)"),|ui|{for &(code,name,_) in MODELS{ui.label(format!("{code} | {name} | {}",status(support(code))));}});
  ui.small(tr("Identificação pelo nome e código anunciado; não comprova identidade ou compatibilidade. Modelos desconhecidos recebem apenas leituras GATT padrão após autorização.","Identification by advertised name and model code, not proof of identity or compatibility. Unknown devices only receive standard GATT reads after authorization."));
  selected
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn exact_names(){assert_eq!(classify("HAYLOU Solar Plus").unwrap().1,Support::Ls16);assert_eq!(classify("Haylou Solar Lite 2").unwrap().1,Support::Unsupported);assert_eq!(classify("Haylou RS4 Plus").unwrap().1,Support::Offline);assert_eq!(classify("Haylou New Model").unwrap().1,Support::Unknown);assert!(classify("other Solar").is_none());assert_eq!(classify("LS16").unwrap().1,Support::Ls16);assert_eq!(classify("HAYLOU LS15").unwrap().1,Support::Unsupported);assert_eq!(classify("HAYLOU LS11-551").unwrap().1,Support::Unsupported);assert_eq!(classify("HAYLOU LS05-1").unwrap().1,Support::Unsupported);assert_eq!(classify("HAYLOU RUNNER").unwrap().1,Support::Unknown)}#[test]fn distinct_catalog(){assert_eq!(MODELS.len(),39);let mut ids=std::collections::HashSet::new();for &(code,_,_) in MODELS{assert!(ids.insert(code));}}}
