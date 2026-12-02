//! H007d: isolated one-shot physical reader UI and validated local evidence.
//! No auto-start or retry. The strict reader owns BLE and its exclusive lock.
use ls16_strict_reader::{verify,PLAN,validate};
use ls16_protocol_model_legacy::Data;
use ls16_protocol_replay::{hash,unhex};
use serde_json::Value;
use std::{fs::{self,File},io::Read,path::{Path,PathBuf},process::{Command,Stdio},sync::{mpsc::{self,Receiver,TryRecvError},atomic::{AtomicBool,AtomicU64,Ordering},Arc},thread,time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
use eframe::egui::{self,Color32,RichText};

const READER_HASH:&str=include_str!("reader_hash.txt");
const READER_SIZE:usize=16*1024*1024;
const EVIDENCE_CAP:usize=65536;
static SERIAL:AtomicU64=AtomicU64::new(0);
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Source{Imported,CompletedReader}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Reading{pub source:Source,pub model:String,pub firmware:String,pub battery:u8,pub finished:String,pub digest:String,pub path:PathBuf}
fn read_bounded(path:&Path,cap:usize)->Result<Vec<u8>,String>{
 let f=File::open(path).map_err(|e|e.to_string())?;let mut bytes=Vec::new();
 f.take((cap+1)as u64).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 if bytes.len()>cap{return Err(crate::i18n::tr("Arquivo excede limite permitido","File exceeds allowed size").into())}Ok(bytes)
}
fn load(path:&Path,source:Source)->Result<Reading,String>{
 let bytes=read_bounded(path,EVIDENCE_CAP)?;
 let v:Value=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;
 verify(&v)?;
 let rows=v["payload"]["records"].as_array().ok_or(crate::i18n::tr("Registros ausentes","Missing records"))?;
 let parsed=rows.iter().zip(PLAN).map(|(row,k)|{
  let raw=unhex(row["response_hex"].as_str().ok_or(crate::i18n::tr("Resposta ausente","Missing response"))?)?;
  validate(k,&raw)
 }).collect::<Result<Vec<_>,String>>()?;
 let [Data::Text(model),Data::Text(firmware),Data::Number(percent)]=parsed.as_slice() else{return Err(crate::i18n::tr("Tipos invalidos","Invalid types").into())};
 Ok(Reading{source,model:model.clone(),firmware:firmware.clone(),battery:u8::try_from(*percent).map_err(|_|"Bateria invalida")?,finished:v["payload"]["finished_at_utc"].as_str().ok_or(crate::i18n::tr("Timestamp ausente","Missing timestamp"))?.into(),digest:hash(&bytes),path:path.into()})
}
fn verify_binary(path:&Path)->Result<(),String>{
 let bytes=read_bounded(path,READER_SIZE)?;
 if READER_HASH.trim().len()!=64||hash(&bytes)!=READER_HASH.trim(){return Err(crate::i18n::tr("Leitor H007c divergente do binario validado; nao iniciado","H007c reader differs from verified binary; not launched").into())}Ok(())
}
pub fn verify_installed(root:&Path)->Result<(),String>{verify_binary(&root.join("ls16-strict-reader.exe"))}
fn unique_output(root:&Path)->Result<PathBuf,String>{
 let parent=root.join("UNIVERSAL_PUBLIC_PHYSICAL_RESULTS");
 fs::create_dir_all(&parent).map_err(|e|e.to_string())?;
 let resolved=fs::canonicalize(&parent).map_err(|e|e.to_string())?;
 if resolved.parent()!=Some(root){return Err(crate::i18n::tr("Pasta de captura fora da raiz","Capture directory outside root").into())}
 let n=SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let serial=SERIAL.fetch_add(1,Ordering::Relaxed);
 let out=resolved.join(format!("studio-{}-{n}-{serial}",std::process::id()));
 if out.exists(){return Err(crate::i18n::tr("Pasta de sessao ja existe","Session directory already exists").into())}
 Ok(out)
}
fn stop_child(child:&mut std::process::Child)->String{
 let killed=child.kill().map_err(|e|e.to_string());
 let waited=child.wait().map_err(|e|e.to_string());
 format!("kill={killed:?}; wait={waited:?}")
}
fn wait_child(child:&mut std::process::Child,cancel:&AtomicBool,deadline:Instant)->Result<std::process::ExitStatus,String>{
 loop{
  match child.try_wait(){
   Ok(Some(status))=>return Ok(status),
   Ok(None)=>{},
   Err(error)=>{
    let stop=stop_child(child);
    return Err(format!("reader wait failed: {error}; child stop result: {stop}"));
   }
  }
  if cancel.load(Ordering::SeqCst){
   let stop=stop_child(child);
   return Err(format!("reader cancelled; child terminated by host; BLE disconnect unconfirmed ({stop})"));
  }
  if Instant::now()>=deadline{
   let stop=stop_child(child);
   return Err(format!("reader deadline exceeded; child terminated by host; BLE disconnect unconfirmed ({stop})"));
  }
  thread::sleep(Duration::from_millis(25));
 }
}
fn launch(root:&Path,cancel:Arc<AtomicBool>,target:String)->Result<Reading,String>{
 let root=fs::canonicalize(root).map_err(|e|e.to_string())?;
 let path=root.join("ls16-strict-reader.exe");
 verify_binary(&path)?;
 let out=unique_output(&root)?;
 fs::create_dir(&out).map_err(|e|e.to_string())?;
 if cancel.load(Ordering::SeqCst){return Err("reader cancelled before process start; no BLE process launched".into())}
 let stdout=File::create(out.join("reader.stdout.log")).map_err(|e|e.to_string())?;
 let stderr=File::create(out.join("reader.stderr.log")).map_err(|e|e.to_string())?;
 let result_dir=out.join("reader");
 let mut child=Command::new(&path).env("HAYLOU_READER_TARGET",&target).arg("--read-once").arg("--confirm-owned-exclusive").arg(&result_dir)
  .current_dir(&root).stdin(Stdio::null()).stdout(Stdio::from(stdout)).stderr(Stdio::from(stderr))
  .spawn().map_err(|e|(if crate::i18n::english(){format!("Failed to launch reader: {e}")}else{format!("Falha ao iniciar leitor: {e}")}))?;
 let status=match wait_child(&mut child,&cancel,Instant::now()+Duration::from_secs(240)){
  Ok(status)=>status,
  Err(error)=>{
   let _=fs::write(out.join("PARENT_STATUS.txt"),format!("{error}\n"));
   return Err(format!("{error}; log local: {}",out.display()));
  }
 };
 if !status.success(){
  let detail=read_bounded(&result_dir.join("FAILURE.txt"),4096).ok().and_then(|b|String::from_utf8(b).ok()).unwrap_or_else(||crate::i18n::tr("Falha sem diagnostico publicado.","Failure without published diagnostic.").into());
  let stderr=read_bounded(&out.join("reader.stderr.log"),4096).ok().and_then(|b|String::from_utf8(b).ok()).unwrap_or_default();
  return Err((if crate::i18n::english(){format!("Reader ended unsuccessfully ({status}). {detail} stderr: {stderr}; local log: {}",out.display())}else{format!("Leitor encerrou sem sucesso ({status}). {detail} stderr: {stderr}; log local: {}",out.display())}));
 }
 let file=result_dir.join("capture.json");let v:Value=serde_json::from_slice(&read_bounded(&file,EVIDENCE_CAP)?).map_err(|e|e.to_string())?;if !v["payload"]["target"].as_str().is_some_and(|a|a.eq_ignore_ascii_case(&target)){return Err("Reader output does not match selected target".into())}
 load(&file,Source::CompletedReader)
}
struct Pending{rx:Receiver<Result<Reading,String>>,cancel:Arc<AtomicBool>,started:Instant}
fn spawn_task(f:impl FnOnce(Arc<AtomicBool>)->Result<Reading,String>+Send+'static)->Pending{
 let (tx,rx)=mpsc::sync_channel(1);let cancel=Arc::new(AtomicBool::new(false));let worker_cancel=cancel.clone();
 thread::spawn(move||{let r=f(worker_cancel);let _=tx.send(r);});
 Pending{rx,cancel,started:Instant::now()}
}
pub struct Panel{
 root:PathBuf,target:String,confirmed:bool,pending:Option<Pending>,reading:Option<Reading>,path:String,status:String
}
impl Panel{
 pub fn new(root:&Path)->Self{Self{root:root.into(),target:String::new(),confirmed:false,pending:None,reading:None,path:String::new(),status:crate::i18n::tr("Nenhuma leitura nesta sessao. Bluetooth nao iniciado.","No read in this session. Bluetooth not started.").into()}}
 pub fn select_target(&mut self,target:String){self.target=target;self.confirmed=false;self.reading=None;}
 pub fn busy(&self)->bool{self.pending.is_some()}
 pub fn reset_confirmation(&mut self){self.confirmed=false;}
 pub fn start(&mut self)->Result<(),String>{
  if self.busy(){return Err(crate::i18n::tr("Leitor ja em execucao","Reader already running").into())}
  if !ls16_strict_reader::target_valid(&self.target){return Err("Select an LS16 in device discovery first".into())}
  if !self.confirmed{return Err(crate::i18n::tr("Confirme propriedade e exclusividade antes da leitura","Confirm ownership and exclusive access before reading").into())}
  self.confirmed=false;self.reading=None;self.status=crate::i18n::tr("Leitor em execucao; aguarde encerramento da sessao.","Reader running; wait for session completion.").into();
  let root=self.root.clone();let target=self.target.clone();self.pending=Some(spawn_task(move|cancel|launch(&root,cancel,target)));Ok(())
 }
 pub fn cancel(&mut self){
  if let Some(p)=&self.pending{
   p.cancel.store(true,Ordering::SeqCst);
   self.status=crate::i18n::tr("Cancelamento solicitado; parada do processo em andamento. A desconexao BLE nao sera declarada confirmada.","Cancellation requested; stopping process. BLE disconnection will not be declared confirmed.").into();
  }
 }
 fn import(&mut self)->Result<(),String>{
  if self.busy(){return Err(crate::i18n::tr("Sessao em andamento","Session in progress").into())}
  self.confirmed=false;self.reading=None;
  self.reading=Some(load(Path::new(&self.path),Source::Imported)?);
  self.status=crate::i18n::tr("Arquivo local verificado. Nao representa uma conexao ativa.","Local file verified. Does not represent an active connection.").into();Ok(())
 }
 pub fn poll(&mut self){
  let Some(p)=&self.pending else{return};
  let result=match p.rx.try_recv(){Ok(r)=>r,Err(TryRecvError::Empty)=>return,Err(TryRecvError::Disconnected)=>Err(crate::i18n::tr("Worker terminou sem resultado","Worker ended without result").into())};
  self.pending=None;
  match result{Ok(r)=>{self.status=crate::i18n::tr("Leitor encerrou e arquivo foi validado. Sem sessao ativa.","Reader ended and file verified. No active session.").into();self.reading=Some(r);},Err(e)=>{self.reading=None;self.status=e;}}
 }
 pub fn draw(&mut self,ui:&mut egui::Ui){
  self.poll();
  ui.heading(crate::i18n::tr("LS16 fisico | leitura experimental","Physical LS16 | experimental read"));
  ui.colored_label(Color32::from_rgb(240,189,100),crate::i18n::tr("Sessao unica, somente leitura. Sem conexao persistente, SET ou OTA.","Single read-only session. No persistent connection, SET or OTA."));
  ui.label(crate::i18n::tr("O leitor consulta modelo, firmware B45 e bateria, depois encerra a conexao. Nenhuma leitura automatica ao abrir esta tela.","The reader queries model, B45 firmware and battery, then disconnects. No automatic read when this screen opens."));
  ui.separator();
  ui.add_enabled_ui(!self.busy(),|ui|{
   ui.checkbox(&mut self.confirmed,crate::i18n::tr("Confirmo que o relogio e meu e que Haylou Fun e outros coletores estao desconectados.","I confirm I own the watch and Haylou Fun and other collectors are disconnected."));
   if ui.add_enabled(self.confirmed&&ls16_strict_reader::target_valid(&self.target),egui::Button::new(crate::i18n::tr("Iniciar leitura fisica (3 GET)","Start physical read (3 GETs)"))).clicked(){if let Err(e)=self.start(){self.status=e;}}
  });
  if self.pending.is_some(){
   let elapsed=self.pending.as_ref().map(|p|p.started.elapsed().as_secs()).unwrap_or_default();
   let mut cancel=false;
   ui.horizontal(|ui|{ui.spinner();ui.label((if crate::i18n::english(){format!("Session in progress: {elapsed} s.")}else{format!("Sessao em andamento: {elapsed} s.")}));cancel=ui.button(crate::i18n::tr("Cancelar leitor","Cancel reader")).clicked();});
   if cancel{self.cancel();}
   ui.small(crate::i18n::tr("Se o processo for encerrado a forca, a desconexao BLE nao e confirmada; a captura e descartada.","If forcibly terminated, BLE disconnection is not confirmed and the capture is discarded."));
  }
  ui.separator();ui.label(RichText::new(&self.status).strong());
  ui.add_enabled_ui(!self.busy(),|ui|{
   ui.heading(crate::i18n::tr("Importar captura H007c","Import H007c capture"));
   ui.label(crate::i18n::tr("Arquivo capture.json; integridade e formatos verificados, origem nao autenticada.","capture.json file; integrity and format verified, origin unauthenticated."));
   ui.add(egui::TextEdit::singleline(&mut self.path).hint_text(crate::i18n::tr("Caminho do arquivo","File path")).desired_width(f32::INFINITY));
   if ui.button(crate::i18n::tr("Importar e verificar","Import and verify")).clicked(){if let Err(e)=self.import(){self.status=e;}}
  });
  if let Some(r)=&self.reading{
   ui.separator();ui.heading(match r.source{Source::Imported=>crate::i18n::tr("CAPTURA IMPORTADA","IMPORTED CAPTURE"),Source::CompletedReader=>crate::i18n::tr("RESULTADO DO LEITOR CONCLUIDO","COMPLETED READER RESULT")});
   ui.label(crate::i18n::tr("Valores do registro salvo, nao telemetria em tempo real.","Saved record values, not live telemetry."));
   egui::Grid::new("physical_values").striped(true).show(ui,|ui|{
    ui.label(crate::i18n::tr("Modelo","Model"));ui.label(&r.model);ui.end_row();
    ui.label("Firmware");ui.label(&r.firmware);ui.end_row();
    ui.label(crate::i18n::tr("Bateria","Battery"));ui.label(format!("{}%",r.battery));ui.end_row();
    ui.label(crate::i18n::tr("Final UTC","End UTC"));ui.label(&r.finished);ui.end_row();
   });
   ui.collapsing(crate::i18n::tr("Integridade e arquivo local","Integrity and local file"),|ui|{ui.monospace(&r.digest);ui.label(r.path.to_string_lossy());});
  }else{ui.separator();ui.label(crate::i18n::tr("Modelo: --  |  Firmware: --  |  Bateria: --","Model: --  |  Firmware: --  |  Battery: --"));}
 }
}
#[cfg(test)]mod tests{
 use super::*;use ls16_strict_reader::{record,seal,request,MODEL,VERSION};use ls16_protocol_model_legacy::Kind;
 #[test]fn child_cancellation_is_bounded_and_reaps_process(){
  let mut child=Command::new("powershell.exe").args(["-NoProfile","-Command","Start-Sleep -Seconds 20"]).spawn().unwrap();
  let cancel=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
  let signal=cancel.clone();thread::spawn(move||{thread::sleep(Duration::from_millis(100));signal.store(true,Ordering::SeqCst);});
  let began=Instant::now();
  let error=wait_child(&mut child,&cancel,began+Duration::from_secs(10)).unwrap_err();
  assert!(error.contains("cancel"));
  assert!(began.elapsed()<Duration::from_secs(3));
  assert!(child.try_wait().unwrap().is_some());
 }
 #[test]fn child_deadline_is_bounded_and_reaps_process(){
  let mut child=Command::new("powershell.exe").args(["-NoProfile","-Command","Start-Sleep -Seconds 20"]).spawn().unwrap();
  let cancel=std::sync::atomic::AtomicBool::new(false);let began=Instant::now();
  let error=wait_child(&mut child,&cancel,began+Duration::from_millis(100)).unwrap_err();
  assert!(error.contains("deadline"));
  assert!(began.elapsed()<Duration::from_secs(3));
  assert!(child.try_wait().unwrap().is_some());
 }
 #[test]fn panel_cancel_signals_worker_and_publishes_no_capture(){
  let mut p=Panel::new(Path::new("."));
  p.pending=Some(spawn_task(|cancel|{
   while !cancel.load(Ordering::SeqCst){thread::sleep(Duration::from_millis(5));}
   Err("reader cancelled; BLE disconnect unconfirmed".into())
  }));
  p.cancel();assert!(p.busy());
  let end=Instant::now()+Duration::from_secs(2);
  while p.busy()&&Instant::now()<end{p.poll();thread::sleep(Duration::from_millis(5));}
  assert!(!p.busy());assert!(p.reading.is_none());
  assert!(p.status.contains("BLE disconnect unconfirmed"));
 }
 const T:&str="2026-12-01T00:00:00Z";
 fn fixture()->Value{
  let rows=PLAN.into_iter().map(|k|{
   let b=match k{Kind::Model=>[&[0][..],MODEL.as_bytes()].concat(),Kind::Firmware=>[&[7][..],VERSION.as_bytes()].concat(),Kind::Battery=>vec![42],_=>unreachable!()};
   let mut r=vec![0x6f,request(k).unwrap()[1],0x80];r.extend((b.len()as u16).to_le_bytes());r.extend(b);r.push(0x8f);record(k,&r,T).unwrap()
  }).collect();seal(rows,T,T).unwrap()
 }
 fn fixture_file(v:&Value)->PathBuf{
  let p=std::env::temp_dir().join(format!("ls16-h007d-test-{}-{}.json",std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed)));
  fs::write(&p,serde_json::to_vec(v).unwrap()).unwrap();p
 }
 #[test]fn start_requires_confirmation(){let mut p=Panel::new(Path::new("missing"));assert!(p.start().is_err());assert!(!p.busy());}
 #[test]fn load_import_preserves_origin(){let f=fixture_file(&fixture());let r=load(&f,Source::Imported).unwrap();assert_eq!(r.battery,42);assert_eq!(r.model,MODEL);assert_eq!(r.source,Source::Imported);fs::remove_file(f).unwrap();}
 #[test]fn invalid_evidence_rejected(){let mut v=fixture();v["payload"]["records"][2]["response_hex"]=serde_json::json!("6f08800100638f");let f=fixture_file(&v);assert!(load(&f,Source::Imported).is_err());fs::remove_file(f).unwrap();}
 #[test]fn failed_import_clears_old(){let f=fixture_file(&fixture());let mut p=Panel::new(Path::new("."));p.path=f.to_string_lossy().into();p.import().unwrap();assert!(p.reading.is_some());fs::remove_file(f).unwrap();assert!(p.import().is_err());assert!(p.reading.is_none());}
 #[test]fn wrong_reader_denied(){let f=fixture_file(&fixture());assert!(verify_binary(&f).is_err());fs::remove_file(f).unwrap();}
 #[test]fn async_completion_and_no_duplicate(){let f=fixture_file(&fixture());let mut p=Panel::new(Path::new("."));let copy=f.clone();p.pending=Some(spawn_task(move|_|load(&copy,Source::Imported)));p.confirmed=true;assert!(p.start().is_err());assert!(p.import().is_err());let end=Instant::now()+std::time::Duration::from_secs(2);while p.busy()&&Instant::now()<end{p.poll();thread::sleep(std::time::Duration::from_millis(5));}assert!(!p.busy());assert_eq!(p.reading.as_ref().unwrap().source,Source::Imported);fs::remove_file(f).unwrap();}
 #[test]fn failed_worker_no_fallback(){let mut p=Panel::new(Path::new("."));p.pending=Some(spawn_task(|_|Err("synthetic failure".into())));let end=Instant::now()+std::time::Duration::from_secs(2);while p.busy()&&Instant::now()<end{p.poll();thread::sleep(std::time::Duration::from_millis(5));}assert!(!p.busy());assert!(p.reading.is_none());assert_eq!(p.status,"synthetic failure");}
}
