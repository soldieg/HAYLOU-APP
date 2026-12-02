//! Historical module inventory, never a physical or virtual measurement.
use ls16_protocol_extended::{interpret,Kind,Value,Modules};
use ls16_protocol_replay::{hash,unhex,hex};
use serde_json::Value as Json;
use std::{collections::BTreeSet,fs::File,io::Read,path::{Path,PathBuf}};
use eframe::egui::{self,RichText,Color32};
const HASH:&str=include_str!("evidence_hash.txt");
const MAX_BYTES:usize=65536;
const AMBER:Color32=Color32::from_rgb(240,189,100);
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Inventory{pub count:usize,pub modules:Modules}
fn parse(bytes:&[u8])->Result<Inventory,String>{
 if bytes.len()>MAX_BYTES{return Err("Inventario excede limite".into())}
 let doc:Json=serde_json::from_slice(bytes).map_err(|e|e.to_string())?;
 let rows=doc["records"].as_array().ok_or(crate::i18n::tr("Registros ausentes","Missing records"))?;
 if rows.len()!=14{return Err(crate::i18n::tr("Quantidade de registros inesperada","Unexpected record count").into())}
 let mut seen=BTreeSet::new();let mut result=None;
 for r in rows.iter().filter(|r|r["origin"]=="REV72_fixture"){
  let capture=r["capture"].as_str().ok_or(crate::i18n::tr("Origem ausente","Missing source"))?;
  if capture.is_empty()||!seen.insert(capture){return Err(crate::i18n::tr("Origem repetida","Duplicate source").into())}
  let tx=unhex(r["request_hex"].as_str().ok_or(crate::i18n::tr("GET ausente","Missing GET"))?)?;
  if tx!=Kind::DeviceInfoB45.request(){return Err("GET inesperado".into())}
  let rx=unhex(r["response_hex"].as_str().ok_or(crate::i18n::tr("Resposta ausente","Missing response"))?)?;
  if r["response_sha256"].as_str()!=Some(&hash(&rx)){return Err("Digest de resposta divergente".into())}
  let decoded=interpret(&tx,&rx).map_err(|e|format!("{e:?}"))?;
  let Value::Modules(m)=decoded.value else{return Err("Layout inesperado".into())};
  if result.as_ref().is_some_and(|old|old!=&m){return Err("Metadados divergentes".into())}
  result=Some(m);
 }
 if seen.len()!=7{return Err(crate::i18n::tr("Esperadas sete capturas verificadas","Seven verified captures expected").into())}
 Ok(Inventory{count:seen.len(),modules:result.ok_or(crate::i18n::tr("Sem dados","No data"))?})
}
pub fn load(root:&Path)->Result<Inventory,String>{
 let f=File::open(root.join("protocol_extended").join("evidence.json")).map_err(|e|e.to_string())?;
 let mut b=Vec::new();f.take((MAX_BYTES+1)as u64).read_to_end(&mut b).map_err(|e|e.to_string())?;
 if b.len()>MAX_BYTES||hash(&b)!=HASH.trim(){return Err(crate::i18n::tr("Arquivo H008a diferente do manifesto compilado","H008a file differs from the compiled manifest").into())}
 parse(&b)
}
pub struct Panel{root:PathBuf,inventory:Option<Inventory>,status:String}
impl Panel{
 pub fn new(root:&Path)->Self{Self{root:root.into(),inventory:None,status:crate::i18n::tr("Nenhum inventario carregado.","No inventory loaded.").into()}}
 pub fn load(&mut self)->Result<(),String>{self.inventory=None;match load(&self.root){Ok(v)=>{self.status=(if crate::i18n::english(){format!("{} verified historical captures, identical content.",v.count)}else{format!("{} capturas historicas verificadas, mesmo conteudo.",v.count)});self.inventory=Some(v);Ok(())},Err(e)=>{self.status=e.clone();Err(e)}}}
 pub fn draw(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Inventario de metadados B45","B45 metadata inventory"));
  ui.colored_label(AMBER,crate::i18n::tr("HISTORICO / REV72 - nao e leitura atual nem inventario fisico de particoes.","HISTORICAL / REV72 - not a live read or physical partition inventory."));
  if ui.button(crate::i18n::tr("Carregar inventario historico verificado","Load verified historical inventory")).clicked(){let _=self.load();}
  ui.label(&self.status);
  if let Some(v)=&self.inventory{
   ui.label((if crate::i18n::english(){format!("B45 layout: {} | 8 metadata words",v.modules.version)}else{format!("Layout B45: {} | 8 palavras de metadados",v.modules.version)}));
   egui::Grid::new("b45_module_words").striped(true).spacing([15.0,7.0]).show(ui,|ui|{
    for s in [crate::i18n::tr("Modulo SDK","SDK module"),"ID","Palavra",crate::i18n::tr("Bytes brutos","Raw bytes"),"Ordem"]{ui.label(RichText::new(s).strong());}ui.end_row();
    for m in &v.modules.words{
     ui.label(m.sdk_name);ui.monospace(format!("0x{:04X}",m.image_id));ui.monospace(format!("0x{:08X}",m.word));
     ui.monospace(hex(&m.wire));ui.label(format!("{:?}",m.order));ui.end_row();
    }
   });
   ui.label(crate::i18n::tr("Presenca/instalacao: desconhecida. Versao semantica: desconhecida. Nao comprova hardware, particoes ou recuperacao.","Presence/installation: unknown. Semantic version: unknown. Does not establish hardware, partitions or recovery."));
  }
 }
}
#[cfg(test)]mod tests{
 use super::*;
 const R:&str="6f0380450008010301000002020008030200090402000005012d0704001650010a04010001130b04010001130c0400683d180d04000000010e0401000000080402d00600090401b016008f";
 fn doc()->Json{
  let raw=unhex(R).unwrap();let mut rows=Vec::new();
  for i in 0..7{rows.push(serde_json::json!({"origin":"REV72_fixture","capture":format!("fixture-{i}"),"request_hex":"6f03700100088f","response_hex":R,"response_sha256":hash(&raw)}));}
  for _ in 0..7{rows.push(serde_json::json!({"origin":"REV70_screen"}));}
  serde_json::json!({"records":rows})
 }
 fn decode(v:&Json)->Result<Inventory,String>{parse(&serde_json::to_vec(v).unwrap())}
 #[test]fn consistent_metadata(){let v=decode(&doc()).unwrap();assert_eq!(v.count,7);assert_eq!(v.modules.words.len(),8);}
 #[test]fn duplicate_origin_rejected(){let mut d=doc();d["records"][1]["capture"]=serde_json::json!("fixture-0");assert!(decode(&d).is_err());}
 #[test]fn changed_frame_digest_rejected(){let mut d=doc();d["records"][0]["response_sha256"]=serde_json::json!("bad");assert!(decode(&d).is_err());}
 #[test]fn divergent_valid_metadata_rejected(){let mut d=doc();let mut b=unhex(R).unwrap();b[29]=0x77;d["records"][0]["response_hex"]=serde_json::json!(hex(&b));d["records"][0]["response_sha256"]=serde_json::json!(hash(&b));assert!(decode(&d).is_err());}
 #[test]fn malformed_file_rejected(){assert!(parse(b"{}").is_err());}
}
