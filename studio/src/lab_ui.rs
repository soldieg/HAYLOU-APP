//! Independent B45 configuration projection and symbolic FTL laboratory.
//! Neither panel has a handle to Studio state or a physical transport.
use eframe::egui::{self,Color32,RichText};
use ls16_boot_lab_h008d::{self as ftl,Record,Trace,SaveStatus,N};
use ls16_protocol_replay::{hash,hex};
use ls16_device_model::studio::WRIST_SECONDS;
const AMBER:Color32=Color32::from_rgb(240,189,100);
const DEFAULTS:&str=include_str!("../evidence/defaults.csv");
const OBS:&str=include_str!("../evidence/observations.csv");
const WAKE:&str=include_str!("../evidence/wake.csv");
type R<T>=Result<T,String>;
fn require(b:bool,s:&str)->R<()>{if b{Ok(())}else{Err(s.into())}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Config{intensity:u8,duration:u8,mask:u32,reduced:bool}
impl Config{
 fn defaults()->Self{Self{intensity:125,duration:5,mask:0x93f8,reduced:false}}
 fn percent(self)->u8{match self.intensity{0..=50=>20,51..=100=>40,101..=150=>60,151..=200=>80,_=>100}}
 fn set_level(&mut self,p:u8)->R<()>{
  self.intensity=match p{20=>50,40=>100,60=>150,80=>200,100=>250,_=>return Err("Nivel fora das cinco faixas".into())};Ok(())
 }
 fn driver(self)->u8{if self.reduced{10}else{self.intensity}}
 fn flag(self,b:u8)->bool{self.mask&(1u32<<b)!=0}
 fn set_flag(&mut self,b:u8,on:bool){if on{self.mask|=1u32<<b}else{self.mask&=!(1u32<<b)}}
 fn payload(self,q:&str)->R<Vec<u8>>{match q{
  "brightness"=>Ok(vec![self.percent()]),"display_duration"=>Ok(u16::from(self.duration).to_le_bytes().to_vec()),
  "get_feature_raise"|"get_feature_aod"=>Ok(self.mask.to_le_bytes().to_vec()),_=>Err(crate::i18n::tr("GET fora do modelo","GET outside model").into())
 }}
}
pub fn verify_sources()->R<usize>{
 for(b,h)in [(DEFAULTS,"5322d1186ca921cc95a26404b851a48c2e03d652ec49e63cb9a2044971ed1237"),(OBS,"522f48305babea0ead7c9a72001e5c4210289309890b5fe35d901e1006c4d83b"),(WAKE,"bb5ee1a2f8139bece4177fdd9d3cd8750700b0366d7a21f83ecb317abe8d9a02")]{
  require(hash(b.as_bytes())==h,"Digest de evidencia REV76/77 divergente")?;
 }
 let d=Config::defaults();
 require(DEFAULTS.lines().nth(1)==Some("125,5,37880,0")&&d.percent()==60&&d.duration==5&&d.mask==37880&&!d.reduced,"Padrao B45 divergente")?;
 require(WAKE.lines().nth(1)==Some("B45_UI_help,5,5,14")&&WRIST_SECONDS==5,crate::i18n::tr("Contrato do pulso divergente","Wrist raise contract mismatch"))?;
 let baseline=Config{intensity:250,duration:15,mask:0xd3f8,reduced:false};
 let economy=Config{intensity:50,duration:5,mask:0x93f8,reduced:false};
 let mut count=0;
 for line in OBS.lines().skip(1){
  let parts=line.split(',').collect::<Vec<_>>();
  require(parts.len()==3,crate::i18n::tr("Layout de observacao invalido","Invalid observation layout"))?;
  let c=if parts[0].starts_with("Baseline("){baseline}else if parts[0].starts_with("Verify("){economy}else{return Err("Fase desconhecida".into())};
  require(hex(&c.payload(parts[1])?)==parts[2],crate::i18n::tr("Resposta historica divergente","Historical response mismatch"))?;count+=1;
 }
 require(count==7,crate::i18n::tr("Contagem de observacoes divergente","Observation count mismatch"))?;
 Ok(count)
}
#[derive(Clone,Copy,PartialEq,Eq)]enum View{Config,Ftl,Transitions,Callbacks,Energy}
pub struct Panel{
 view:View,energy:super::energy_ui::Panel,callbacks:super::callback_ui::Panel,transitions:super::transition_ui::Panel,config:Config,rows:Option<Vec<Record>>,failed:[bool;N],prefix:usize,save_nonzero:bool,
 trace:Option<Trace>,error:Option<String>,verified:Result<usize,String>
}
impl Panel{
 pub fn new()->Self{Self{view:View::Config,energy:super::energy_ui::Panel::new(),callbacks:super::callback_ui::Panel::new(),transitions:super::transition_ui::Panel::new(),config:Config::defaults(),rows:None,failed:[false;N],prefix:N,save_nonzero:false,trace:None,error:None,verified:verify_sources()}}
 pub fn example_transition(&mut self,a:u8,b:u8,f:bool)->R<()>{self.view=View::Transitions;self.transitions.example(a,b,f)}
 pub fn example_energy(&mut self,a:u8,b:u8,f:bool,bytes:[u8;2])->R<()>{self.view=View::Energy;self.energy.example(a,b,f,bytes)}
 pub fn example_callback(&mut self,a:u8,b:u8,f:bool,bytes:[u8;2])->R<()>{self.view=View::Callbacks;self.callbacks.example(a,b,f,bytes)}
 pub fn show_ftl(&mut self){self.view=View::Ftl;}
 pub fn example_ftl(&mut self)->R<()>{
  self.show_ftl();self.failed=[false;N];self.failed[30]=true;self.failed[31]=true;self.prefix=32;self.save_nonzero=true;self.run()
 }
 fn run(&mut self)->R<()>{
  self.trace=None;
  let result:R<Trace>=(||{
   if self.rows.is_none(){self.rows=Some(ftl::evidence()?);}
   let rows=self.rows.as_ref().ok_or(crate::i18n::tr("Sem fixture","No fixture"))?;
   let failed=self.failed.iter().enumerate().filter_map(|(i,b)|b.then_some(i)).collect::<Vec<_>>();
   let save=if self.save_nonzero{SaveStatus::Nonzero}else{SaveStatus::Zero};
   let t=ftl::simulate(rows,&ftl::inputs(&failed,save)?,self.prefix)?;
   ftl::assert_expected(rows,&failed,self.prefix,&t)?;Ok(t)
  })();
  match result{Ok(t)=>{self.trace=Some(t);self.error=None;Ok(())},Err(e)=>{self.error=Some(e.clone());Err(e)}}
 }
 fn draw_config(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Configuracao B45 | projecao local","B45 settings | local projection"));
  ui.colored_label(AMBER,crate::i18n::tr("Referencia estatica REV76/77. Modelo separado: nao altera o Studio nem o relogio.","REV76/77 static reference. Separate model: does not alter Studio or the watch."));
  match &self.verified{Ok(n)=>{ui.label((if crate::i18n::english(){format!("Evidence verified: {} historical payloads | FTL record 2: 64 bytes",n)}else{format!("Evidencias conferidas: {} payloads historicos | registro FTL 2: 64 bytes",n)}));},Err(e)=>{ui.colored_label(AMBER,e);return;}}
  ui.separator();ui.label(crate::i18n::tr("Dados incorporados na imagem: intensidade 125, GET 60%, 5 s, mascara 0x000093F8.","Image data: intensity 125, GET 60%, 5 s, mask 0x000093F8."));
  ui.label(crate::i18n::tr("Nao e leitura atual nem comportamento comprovado de reset.","Not a live read or proven reset behavior."));
  if ui.button(crate::i18n::tr("Repor referencia B45 (somente este modelo)","Reset B45 reference (this model only)")).clicked(){self.config=Config::defaults();}
  ui.horizontal_wrapped(|ui|{ui.label(crate::i18n::tr("Projetar ajuste:","Project adjustment:"));for n in [20,40,60,80,100]{if ui.button(format!("{n}%")).clicked(){let _=self.config.set_level(n);}}});
  ui.add(egui::Slider::new(&mut self.config.intensity,0..=255).text(crate::i18n::tr("Intensidade bruta","Raw intensity")));
  ui.horizontal(|ui|{ui.label(crate::i18n::tr("Duracao normal","Normal duration"));for n in [5,10,15]{ui.selectable_value(&mut self.config.duration,n,format!("{n} s"));}});
  ui.checkbox(&mut self.config.reduced,crate::i18n::tr("Flag separada de intensidade reduzida (entrada 10)","Separate reduced-intensity flag (input 10)"));
  let mut raise=self.config.flag(14);let mut aod=self.config.flag(24);
  if ui.checkbox(&mut raise,crate::i18n::tr("Pulso (bit 14)","Wrist raise (bit 14)")).changed(){self.config.set_flag(14,raise);}
  if ui.checkbox(&mut aod,"AOD (bit 24)").changed(){self.config.set_flag(24,aod);}
  ui.separator();
  egui::Grid::new("b45_projection").striped(true).show(ui,|ui|{
   for(k,v)in [(crate::i18n::tr("GET brilho","Brightness GET"),format!("{}%",self.config.percent())),(crate::i18n::tr("Intensidade bruta","Raw intensity"),self.config.intensity.to_string()),(crate::i18n::tr("Parametro candidato do driver","Candidate driver parameter"),self.config.driver().to_string()),(crate::i18n::tr("GET duracao","Duration GET"),format!("{} s",self.config.duration)),(crate::i18n::tr("Pulso (regra de ajuda)","Wrist raise (helper rule)"),if raise{"5 s"}else{"Desativado"}.into()),(crate::i18n::tr("Mascara","Mask"),format!("0x{:08X}",self.config.mask)),(crate::i18n::tr("Economia geral (bit 11)","General power saving (bit 11)"),self.config.flag(11).to_string())]{ui.label(k);ui.monospace(v);ui.end_row();}
  });
  ui.label(crate::i18n::tr("GET 60% pode representar intensidade 125 (padrao) ou 150 (ajuste). Nao e medida de luz/corrente.","GET 60% can represent intensity 125 (default) or 150 (adjusted). Not a light/current measurement."));
 }
 fn draw_ftl(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("FTL | inicializacao simbolica","FTL | symbolic initialization"));
  ui.colored_label(AMBER,crate::i18n::tr("Somente argumentos e fluxo local REV75. Sem ARM, ROM, RAM real, flash ou recuperacao.","REV75 local arguments and flow only. No ARM, ROM, real RAM, flash or recovery."));
  let mut dirty=false;
  ui.horizontal_wrapped(|ui|{
   if ui.button(crate::i18n::tr("Leituras zero","Zero reads")).clicked(){self.failed=[false;N];dirty=true;}
   if ui.button(crate::i18n::tr("Todas nao zero","All nonzero")).clicked(){self.failed=[true;N];dirty=true;}
   if ui.button(crate::i18n::tr("Registros 30 e 31","Records 30 and 31")).clicked(){self.failed=[false;N];self.failed[30]=true;self.failed[31]=true;dirty=true;}
  });
  ui.label(crate::i18n::tr("Marque os retornos mock de leitura nao zero (fallback candidato).","Select nonzero mock read returns (candidate fallback)."));
  egui::Grid::new("ftl_checks").spacing([9.0,5.0]).show(ui,|ui|{
   for i in 0..N{dirty|=ui.checkbox(&mut self.failed[i],format!("{i:02}")).changed();if i%7==6{ui.end_row();}}
  });
  dirty|=ui.add(egui::Slider::new(&mut self.prefix,0..=N).text(crate::i18n::tr("Prefixo artificial (registros)","Synthetic prefix (records)"))).changed();
  dirty|=ui.checkbox(&mut self.save_nonzero,crate::i18n::tr("Retorno mock de salvamento nao zero","Nonzero mock save return")).changed();
  if dirty{self.trace=None;self.error=None;}
  if ui.button(crate::i18n::tr("Executar cenario simbolico","Run symbolic scenario")).clicked(){let _=self.run();}
  if let Some(e)=&self.error{ui.colored_label(AMBER,e);}
  if let Some(t)=&self.trace{
   let r=&t.totals;
   ui.separator();ui.label(if t.local_loop_complete{crate::i18n::tr("Loop local completo (nao significa boot).","Local loop complete (does not mean boot).")}else{crate::i18n::tr("Prefixo interrompido artificialmente.","Artificially interrupted prefix.")});
   egui::Grid::new("ftl_summary").striped(true).show(ui,|ui|{
    for(k,v)in [(crate::i18n::tr("Registros visitados","Visited records"),r.visited),(crate::i18n::tr("Chamadas candidatas de fallback","Candidate fallback calls"),r.fallback_save_calls),(crate::i18n::tr("Bytes argumento de copia","Copy argument bytes"),r.copy_argument_bytes),(crate::i18n::tr("Bytes argumento de salvamento","Save argument bytes"),r.save_argument_bytes),(crate::i18n::tr("Ocorrencias de cauda","Tail occurrences"),r.unmodeled_tail_argument_bytes),(crate::i18n::tr("Posicoes de cauda distintas","Distinct tail positions"),r.distinct_unmodeled_tail_positions),(crate::i18n::tr("Pares de dependencia","Dependency pairs"),r.tail_dependency_pairs)]{ui.label(k);ui.monospace(v.to_string());ui.end_row();}
   });
   ui.collapsing(crate::i18n::tr("Etapas e dependencias do cenario","Scenario steps and dependencies"),|ui|{
    egui::Grid::new("ftl_steps").striped(true).show(ui,|ui|{
     for s in ["Indice",crate::i18n::tr("Retorno","Return"),"Copia","Salva","Cauda"]{ui.label(RichText::new(s).strong());}ui.end_row();
     for s in &t.steps{ui.monospace(format!("{:02}",s.index));ui.label(format!("{:?}",s.read_return));ui.monospace(s.fallback_copy_argument_bytes.to_string());ui.monospace(s.fallback_save_argument_bytes.to_string());ui.monospace(s.tail_unmodeled_bytes.to_string());ui.end_row();}
    });
   });
  }else{ui.label(crate::i18n::tr("Nenhum resultado para os parametros atuais.","No result for current parameters."));}
 }
 pub fn draw(&mut self,ui:&mut egui::Ui){
  ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut self.view,View::Config,crate::i18n::tr("Referencia B45","B45 reference"));ui.selectable_value(&mut self.view,View::Ftl,crate::i18n::tr("Laboratorio FTL","FTL laboratory"));ui.selectable_value(&mut self.view,View::Transitions,crate::i18n::tr("Estados REV78/79","REV78/79 states"));ui.selectable_value(&mut self.view,View::Callbacks,"Callbacks REV81");ui.selectable_value(&mut self.view,View::Energy,crate::i18n::tr("Energia REV80","REV80 power"));});ui.separator();
  match self.view{View::Config=>self.draw_config(ui),View::Ftl=>self.draw_ftl(ui),View::Transitions=>self.transitions.draw(ui),View::Callbacks=>self.callbacks.draw(ui),View::Energy=>self.energy.draw(ui)}
 }
}
pub fn selftest()->R<()>{
 require(verify_sources()?==7,"historical parity")?;
 let mut p=Panel::new();p.example_ftl()?;let t=p.trace.as_ref().ok_or("missing trace")?;
 require(t.totals.visited==32&&t.totals.unmodeled_tail_argument_bytes==16&&t.totals.distinct_unmodeled_tail_positions==12&&!t.local_loop_complete,"FTL integration mismatch")
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn source_parity(){assert_eq!(verify_sources().unwrap(),7);}
 #[test]fn raw_default_vs_projected(){let mut c=Config::defaults();assert_eq!((c.intensity,c.percent()),(125,60));c.set_level(60).unwrap();assert_eq!((c.intensity,c.percent()),(150,60));}
 #[test]fn all_level_boundaries(){for (raw,expected) in [(0,20),(50,20),(51,40),(100,40),(101,60),(150,60),(151,80),(200,80),(201,100),(255,100)]{let mut c=Config::defaults();c.intensity=raw;assert_eq!(c.percent(),expected);}}
 #[test]fn five_levels_only(){let mut c=Config::defaults();for (p,i) in [(20,50),(40,100),(60,150),(80,200),(100,250)]{c.set_level(p).unwrap();assert_eq!((c.intensity,c.percent()),(i,p));}assert!(c.set_level(0).is_err());}
 #[test]fn reduced_driver_only(){let mut c=Config::defaults();c.reduced=true;assert_eq!((c.driver(),c.percent(),c.mask),(10,60,0x93f8));}
 #[test]fn preserve_mask_bits(){let mut c=Config::defaults();c.set_flag(14,true);c.set_flag(24,true);assert_eq!(c.mask^0x93f8,(1<<14)|(1<<24));c.set_flag(14,false);c.set_flag(24,false);assert_eq!(c.mask,0x93f8);}
 #[test]fn ftl_integrated(){selftest().unwrap();}
 #[test]fn ftl_all_returns(){let mut p=Panel::new();p.failed=[true;N];p.run().unwrap();let t=p.trace.unwrap();assert_eq!(t.totals.distinct_unmodeled_tail_positions,40);assert_eq!(t.totals.unmodeled_tail_argument_bytes,44);}
 #[test]fn ftl_invalid_prefix_clears_result(){let mut p=Panel::new();p.example_ftl().unwrap();p.prefix=N+1;assert!(p.run().is_err());assert!(p.trace.is_none());}
}
