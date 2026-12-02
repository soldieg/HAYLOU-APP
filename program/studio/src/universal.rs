//! Offline firmware inspection. Never calls BLE, OTA, DFU or a device transport.
use eframe::egui::{self, Color32, RichText};
use serde_json::{json, Value};
use sha2::{Digest,Sha256};
use std::{fs, path::{Path,PathBuf}};

const MANIFEST:&str=include_str!("../evidence/universal_firmware_manifest.json");
const EXPECTED:[(&str,&str);6]=[("LS05","V001947.bin"),("LS11","V4.21.zip"),("LS11","outcom_app.bin"),("LS11","outfont.bin"),("LS11","outres.bin"),("LS11","ctrl_packet.bin")];
pub fn sample_root()->PathBuf{
    if let Ok(exe)=std::env::current_exe(){if let Some(p)=exe.parent(){let q=p.join("firmware_samples");if q.is_dir(){return q}}}
    PathBuf::from("firmware_samples")
}
fn entropy(b:&[u8])->f64{
    if b.is_empty(){return 0.0}
    let mut count=[0u64;256];for &x in b{count[x as usize]+=1}
    count.into_iter().filter(|&n|n>0).map(|n|{let p=n as f64/b.len() as f64;-p*p.log2()}).sum()
}
fn markers(b:&[u8])->Vec<Value>{
    let mut m=Vec::new();let prefix=&b[..b.len().min(512)];
    for k in ["RTL8762C","FONT","IMG_"]{if let Some(i)=prefix.windows(k.len()).position(|w|w==k.as_bytes()){m.push(json!({"marker":k,"offset":i}));}}
    if b.starts_with(b"PK\x03\x04"){m.push(json!({"marker":"ZIP local header","offset":0}));}
    m
}
fn relevant_strings(b:&[u8])->Vec<Value>{
    let mut result=Vec::new();let mut start=0;
    while start<b.len() && result.len()<35{
        if !(32..=126).contains(&b[start]){start+=1;continue}
        let mut end=start;while end<b.len()&&(32..=126).contains(&b[end]){end+=1}
        if end-start>=6 && end-start<=160{
            let text=String::from_utf8_lossy(&b[start..end]);let lower=text.to_ascii_lowercase();
            if ["realtek","rtl876","firmware","bootloader","freertos","rt-thread","bluetooth","hardfault","watchdog","version","dfu","ota_","sifli","fitcloud","huawo","lvgl"].iter().any(|x|lower.contains(x)){
                result.push(json!({"offset":start,"text":text}));
            }
        }
        start=end.max(start+1);
    }result
}
pub fn audit(root:&Path)->Result<Value,String>{
    let manifest:Value=serde_json::from_str(MANIFEST).map_err(|e|e.to_string())?;
    let entries=manifest["files"].as_array().ok_or("Manifest files missing")?;
    if entries.len()!=EXPECTED.len(){return Err("Unexpected manifest count".into())}
    let mut rows=Vec::new();let mut all_ok=true;
    for (model,name) in EXPECTED{
        let entry=entries.iter().filter(|x|x["model"].as_str()==Some(model)&&x["file"].as_str()==Some(name)).collect::<Vec<_>>();
        if entry.len()!=1{return Err(format!("Manifest record missing or duplicated: {model}/{name}"))}
        let e=entry[0];let path=root.join(model).join(name);
        let expected=e["sha256"].as_str().ok_or("Manifest SHA missing")?;
        let expected_len=e["bytes"].as_u64().ok_or("Manifest length missing")?;
        match fs::metadata(&path){
            Ok(md) if md.is_file()&&md.len()==expected_len&&expected_len<=32*1024*1024=>{},
            _=>{all_ok=false;rows.push(json!({"model":model,"file":name,"verified":false,"error":"Missing file or unexpected length"}));continue}
        }
        match fs::read(&path){
            Ok(b)=>{
                let sha=format!("{:x}",Sha256::digest(&b));
                let verified=sha.eq_ignore_ascii_case(expected)&&b.len() as u64==expected_len;
                all_ok &= verified;
                let h=b.iter().take(64).map(|v|format!("{v:02X}")).collect::<Vec<_>>().join(" ");
                rows.push(json!({"model":model,"file":name,"role":e["role"],"bytes":b.len(),"sha256":sha,"verified":verified,
                    "header_hex":h,"entropy_bits_per_byte":entropy(&b),"markers":if verified{markers(&b)}else{vec![]},
                    "strings":if verified&&(name=="V001947.bin"||name=="outcom_app.bin"){relevant_strings(&b)}else{vec![]}}));
            }
            Err(e)=>{all_ok=false;rows.push(json!({"model":model,"file":name,"verified":false,"error":e.to_string()}));}
        }
    }
    Ok(json!({"schema":1,"all_verified":all_ok,"mode":"offline_read_only","physical_support":"unverified","files":rows}))
}
pub struct Panel{model:usize,result:Option<Result<Value,String>>,layout:Option<Result<Value,String>>,root:PathBuf}
impl Panel{
    pub fn new()->Self{Self{model:0,result:None,layout:None,root:sample_root()}}
    pub fn draw(&mut self,ui:&mut egui::Ui){
        ui.heading(crate::i18n::tr("Laboratorio universal de firmware","Universal firmware laboratory"));
        ui.label(crate::i18n::tr("Analise offline dos pacotes mais recentes ja coletados. Nenhum comando BLE, DFU ou gravacao.","Offline analysis of the latest collected packages. No BLE, DFU or writes."));
        ui.horizontal(|ui|{ui.selectable_value(&mut self.model,0,"Solar LS05 | V001947");ui.selectable_value(&mut self.model,1,"RS4 Plus LS11 | 4.21");});
        let (code,desc)=if self.model==0{("LS05",crate::i18n::tr("OTA binaria; marcador RTL8762C no cabecalho. Origem comunitaria corroborada; mapa e comandos ainda nao validados.","Binary OTA; RTL8762C header marker. Community source corroborated; mapping and commands not yet validated."))}
            else{("LS11",crate::i18n::tr("ZIP oficial: aplicacao candidata, fontes, recursos e controle. Arquitetura e transporte ainda nao confirmados.","Official ZIP: application candidate, fonts, resources and control. Exact architecture and transport unconfirmed."))};
        ui.colored_label(Color32::from_rgb(240,189,100),crate::i18n::tr("Compatibilidade com relogio fisico: NAO VALIDADA. O protocolo LS16 nao e reutilizado aqui.","Physical watch compatibility: NOT VALIDATED. The LS16 protocol is not reused here."));
        ui.label(desc);ui.monospace(self.root.display().to_string());
        if self.result.is_none()||ui.button(crate::i18n::tr("Verificar arquivos e analisar novamente","Verify files and analyze again")).clicked(){self.result=Some(audit(&self.root));self.layout=match &self.result{Some(Ok(r)) if r["all_verified"]==true=>Some(crate::ota_layout::audit(&self.root)),_=>None};}
        ui.separator();
        match &self.result{
            Some(Ok(report))=>{
                let ok=report["all_verified"].as_bool()==Some(true);
                ui.colored_label(if ok{Color32::from_rgb(90,205,160)}else{Color32::LIGHT_RED},if ok{crate::i18n::tr("Integridade dos 6 arquivos confirmada","All 6 files passed integrity checks")}else{crate::i18n::tr("Falha de integridade ou arquivo ausente","Integrity failure or missing file")});
                if let Some(rows)=report["files"].as_array(){for r in rows.iter().filter(|r|r["model"].as_str()==Some(code)){
                    let name=r["file"].as_str().unwrap_or("?");let verified=r["verified"].as_bool()==Some(true);
                    ui.group(|ui|{
                        ui.horizontal_wrapped(|ui|{ui.label(RichText::new(name).strong());ui.colored_label(if verified{Color32::GREEN}else{Color32::LIGHT_RED},if verified{"SHA-256 OK"}else{crate::i18n::tr("INVALIDO","INVALID")});});
                        if !verified{ui.label(r["error"].as_str().unwrap_or(crate::i18n::tr("Hash divergente","Hash mismatch")));return}
                        ui.label((if crate::i18n::english(){format!("{} bytes | {} | entropy {:.3} bits/byte",r["bytes"],r["role"].as_str().unwrap_or("?"),r["entropy_bits_per_byte"].as_f64().unwrap_or(0.0))}else{format!("{} bytes | {} | entropia {:.3} bits/byte",r["bytes"],r["role"].as_str().unwrap_or("?"),r["entropy_bits_per_byte"].as_f64().unwrap_or(0.0))}));
                        ui.label("SHA-256");ui.monospace(r["sha256"].as_str().unwrap_or("?"));
                        ui.collapsing(crate::i18n::tr("Cabecalho e marcadores","Header and markers"),|ui|{ui.monospace(r["header_hex"].as_str().unwrap_or("?"));if let Some(ms)=r["markers"].as_array(){for m in ms{ui.label(format!("{} @ {}",m["marker"].as_str().unwrap_or("?"),m["offset"]));}}});
                        ui.collapsing(crate::i18n::tr("Strings candidatas (nao equivalem a funcoes comprovadas)","Candidate strings (not proven functions)"),|ui|{if let Some(ss)=r["strings"].as_array(){if ss.is_empty(){ui.label(crate::i18n::tr("Nenhuma string relevante encontrada pelo filtro.","No relevant strings matched the filter."));}for s in ss{ui.monospace(format!("{}: {}",s["offset"],s["text"].as_str().unwrap_or("?")));}}});
                    });
                }}
            },
            Some(Err(e))=>{ui.colored_label(Color32::LIGHT_RED,e);},
            None=>{}
        }
        ui.separator();ui.heading(crate::i18n::tr("Estrutura OTA e evidencias R02","OTA structure and R02 evidence"));
        match &self.layout {
          Some(Ok(r))=>{
           let m=if self.model==0{&r["ls05"]}else{&r["ls11"]};
           ui.monospace(serde_json::to_string_pretty(m).unwrap_or_default());
           if self.model==0{ui.label(crate::i18n::tr("Ghidra: 829 funcoes candidatas; entrada Thumb baseada no trampoline. Sem mapeamento semantico completo.","Ghidra: 829 candidate functions; Thumb entry based on trampoline. No complete semantic mapping."));}
           else{ui.colored_label(Color32::LIGHT_RED,crate::i18n::tr("Descompactacao ZLIB nao validada nas quatro versoes. Nao tratar saida parcial como firmware recuperado.","ZLIB decompression not validated for the four versions. Do not treat partial output as recovered firmware."));ui.label(crate::i18n::tr("Comparacao SHA-256: fontes iguais nas quatro versoes; recursos iguais em 4.14/4.21; codigo diferente.","SHA-256 comparison: identical fonts across four versions; identical resources in 4.14/4.21; code differs."));ui.collapsing(crate::i18n::tr("Diagnostico de compactacao","Compression diagnostics"),|ui|{ui.monospace(serde_json::to_string_pretty(&r["ls11_zlib_diagnostics"]).unwrap_or_default());});}
          },Some(Err(e))=>{ui.colored_label(Color32::LIGHT_RED,e);},None=>{ui.label(crate::i18n::tr("Estrutura indisponivel: verifique a integridade dos arquivos.","Structure unavailable: verify file integrity."));}
        }
        ui.separator();ui.label(crate::i18n::tr("Proxima etapa: mapear funcoes, estruturas, protocolos e testar em dispositivo correspondente. Nenhuma capacidade fisica e inferida de um nome de arquivo.","Next: map functions, structures and protocols, then test on matching hardware. A filename does not establish physical capabilities."));
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn entropy_limits(){assert_eq!(entropy(&[]),0.0);assert_eq!(entropy(&[0;32]),0.0);let b:Vec<u8>=(0..=255).collect();assert!((entropy(&b)-8.0).abs()<1e-9)}
    #[test]fn marker_offsets(){assert_eq!(markers(b"abcRTL8762C")[0]["offset"],3);assert_eq!(markers(b"PK\x03\x04")[0]["marker"],"ZIP local header");}
    #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn all_real_samples_match(){let r=audit(&Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware_samples")).unwrap();assert_eq!(r["all_verified"],true);assert_eq!(r["files"].as_array().unwrap().len(),6);assert_eq!(r["files"][0]["bytes"],302784);assert_eq!(r["files"][0]["markers"][0]["marker"],"RTL8762C");}
    #[test]fn no_files_no_success(){let r=audit(&Path::new(env!("CARGO_MANIFEST_DIR")).join("missing_firmware_fixture")).unwrap();assert_eq!(r["all_verified"],false);assert!(r["files"].as_array().unwrap().iter().all(|x|x["verified"]==false));}
    #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn model_specific_resources(){let r=audit(&Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware_samples")).unwrap();let files=r["files"].as_array().unwrap();let font=files.iter().find(|x|x["file"]=="outfont.bin").unwrap();assert!(font["markers"].as_array().unwrap().iter().any(|x|x["marker"]=="FONT"));let img=files.iter().find(|x|x["file"]=="outres.bin").unwrap();assert!(img["markers"].as_array().unwrap().iter().any(|x|x["marker"]=="IMG_"));}
    #[test]fn filtered_strings_keep_offsets(){let m=relevant_strings(b"\x00xx\x00RTL8762C firmware\x00");assert_eq!(m[0]["offset"],4)}
}

#[cfg(test)]mod integrity_regression{
 use super::*;
 #[test]#[ignore = "requires locally acquired firmware samples; see README"]fn same_size_modified_binary_is_rejected(){
  let temp=std::env::temp_dir().join(format!("haylou-universal-test-{}",std::process::id()));
  let _=fs::remove_dir_all(&temp);
  fs::create_dir_all(temp.join("LS05")).unwrap();
  let path=temp.join("LS05/V001947.bin");
  let mut b=fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("firmware_samples/LS05/V001947.bin")).unwrap();
  b[0]^=1;fs::write(path,b).unwrap();
  let r=audit(&temp).unwrap();assert_eq!(r["all_verified"],false);assert_eq!(r["files"][0]["verified"],false);assert_eq!(r["files"][0]["markers"].as_array().unwrap().len(),0);
  fs::remove_dir_all(temp).unwrap();
 }
}
