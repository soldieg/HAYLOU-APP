//! Offline REV81 panel. Inputs are local mock samples, not a Controller.
use eframe::egui::{self,Color32};
use ls16_studio::callbacks::{self,Post,Trace,WriteOrder};
const AMBER:Color32=Color32::from_rgb(240,189,100);
pub struct Panel{
 current:u8,requested:u8,flag:bool,bytes:[u8;2],post:Post,slots:[bool;3],
 late_bit:bool,helper_state:u8,helper_bit:bool,bit605:bool,bit30:bool,
 trace:Option<Trace>,verified:Result<usize,String>,error:Option<String>
}
impl Panel{
 pub fn new()->Self{Self{current:2,requested:0,flag:false,bytes:[0,0],post:Post::default(),slots:[false;3],late_bit:false,helper_state:0,helper_bit:false,bit605:false,bit30:false,trace:None,verified:callbacks::verify(),error:None}}
 pub fn example(&mut self,a:u8,b:u8,f:bool,bytes:[u8;2])->Result<(),String>{
  self.current=a;self.requested=b;self.flag=f;self.bytes=bytes;self.run()
 }
 fn run(&mut self)->Result<(),String>{
  self.trace=None;self.error=None;
  let result=self.verified.as_ref().map_err(Clone::clone).and_then(|_|callbacks::trace(self.current,self.requested,u8::from(self.flag),self.bytes));
  match result{Ok(t)=>{self.trace=Some(t);Ok(())},Err(e)=>{self.error=Some(e.clone());Err(e)}}
 }
 pub fn draw(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Suspensao e retorno | REV81","Suspend and resume | REV81"));
  ui.colored_label(AMBER,crate::i18n::tr("Projecao local offline. Sem efeito fisico confirmado.","Offline local projection. No confirmed physical effect."));
  match &self.verified{Ok(n)=>{ui.label((if crate::i18n::english(){format!("{n}/2322 fixtures verified; REV78/79 contract preserved.")}else{format!("{n}/2322 fixtures verificadas; contrato REV78/79 preservado.")}));},Err(e)=>{ui.colored_label(AMBER,e);return;}}
  let mut dirty=false;
  ui.horizontal_wrapped(|ui|{ui.label(crate::i18n::tr("Atual","Current"));for n in 0..5{dirty|=ui.selectable_value(&mut self.current,n,n.to_string()).changed();}ui.label(crate::i18n::tr("Solicitado","Requested"));for n in 0..5{dirty|=ui.selectable_value(&mut self.requested,n,n.to_string()).changed();}});
  dirty|=ui.checkbox(&mut self.flag,crate::i18n::tr("Flag mock do dispatcher (independente do byte)","Mock dispatcher flag (independent of byte)")).changed();
  ui.horizontal_wrapped(|ui|{for i in 0..2{
   ui.label(format!("Byte 0x933 / callback {}",i+1));
   dirty|=ui.add(egui::DragValue::new(&mut self.bytes[i]).range(0..=255)).changed();
   ui.monospace(format!("0x{:02X}",self.bytes[i]));
  }});
  ui.label(crate::i18n::tr("Amostras independentes no momento do gate; nao propagamos valores por chamadas externas.","Independent samples at the gate; values are not propagated through external calls."));
  if dirty{self.trace=None;self.error=None;}
  ui.horizontal_wrapped(|ui|{
   if ui.button(crate::i18n::tr("Avaliar offline","Evaluate offline")).clicked(){let _=self.run();}
   if ui.button(crate::i18n::tr("2 -> 0 bloqueado","2 -> 0 blocked")).clicked(){let _=self.example(2,0,false,[0,8]);}
   if ui.button(crate::i18n::tr("2 -> 0 permitido","2 -> 0 allowed")).clicked(){let _=self.example(2,0,false,[24,8]);}
   if ui.button("4 -> 0").clicked(){let _=self.example(4,0,false,[56,0]);}
  });
  if let Some(e)=&self.error{ui.colored_label(AMBER,e);}
  if let Some(t)=&self.trace{
   ui.separator();
   ui.label((if crate::i18n::english(){format!("Candidate local write: {} | projected state: {}",t.transition.state_write,t.transition.projected_state())}else{format!("Escrita local candidata: {} | estado projetado: {}",t.transition.state_write,t.transition.projected_state())}));
   ui.label(match t.order{WriteOrder::None=>crate::i18n::tr("Sem escrita no recorte.","No write in the excerpt."),WriteOrder::BeforeCallbacks=>crate::i18n::tr("Escrita antes do callback.","Write before callback."),WriteOrder::AfterCallbacks=>crate::i18n::tr("Escrita depois dos callbacks, se retornarem.","Write after callbacks, if they return.")});
   if t.steps.is_empty(){ui.label(crate::i18n::tr("Nenhum callback selecionado.","No callback selected."));}
   egui::Grid::new("rev81_steps").striped(true).show(ui,|ui|{
    for s in ["Callback","Entrada",crate::i18n::tr("Gate local","Local gate"),"Projecao",crate::i18n::tr("Caminho candidato","Candidate path")]{ui.strong(s);}ui.end_row();
    for g in &t.steps{ui.monospace(g.label);ui.monospace(format!("{:02X}",g.input));ui.label(if g.body{crate::i18n::tr("Corpo alcancavel","Reachable body")}else{crate::i18n::tr("Retorno cedo","Early return")});ui.monospace(format!("{:02X}",g.projected));ui.label(match g.path{"restore_path"=>"Reativacao","suspend_path"=>"Suspensao","early_return"=>crate::i18n::tr("Bloqueado","Blocked"),_=>crate::i18n::tr("Nao classificado","Unclassified")});ui.end_row();}
   });
   ui.label(crate::i18n::tr("Chamadas externas podem alterar valores ou nao retornar. Nao e estado efetivo do painel.","External calls may change values or not return. Not the actual panel state."));
  }
  ui.separator();
  ui.collapsing(crate::i18n::tr("Gates secundarios independentes (mock)","Independent secondary gates (mock)"),|ui|{
   ui.label(crate::i18n::tr("0x1c / 0x20 / 0x24: constante local 10000, unidade desconhecida.","0x1c / 0x20 / 0x24: local constant 10000, unknown unit."));
   ui.checkbox(&mut self.late_bit,crate::i18n::tr("0x938 bit5 no ponto da leitura","0x938 bit5 at read point"));
   ui.label((if crate::i18n::english(){format!("Candidate opaque sample: {}",callbacks::late_sample(self.late_bit))}else{format!("Amostragem opaca candidata: {}",callbacks::late_sample(self.late_bit))}));
   ui.separator();ui.label(crate::i18n::tr("Helper comum (amostra de estado no ponto da leitura)","Common helper (state sample at read point)"));
   ui.add(egui::Slider::new(&mut self.helper_state,0..=4).text(crate::i18n::tr("Estado mock","Mock state")));
   ui.checkbox(&mut self.helper_bit,"0x937 bit2");
   if let Ok((v,tail))=callbacks::helper(self.helper_state,self.helper_bit){ui.label((if crate::i18n::english(){format!("Projected bit: {} | additional call reachable: {tail}",u8::from(v))}else{format!("Bit projetado: {} | chamada adicional alcancavel: {tail}",u8::from(v))}));}
   ui.separator();ui.label(crate::i18n::tr("Mensagem 14/27 (predicado apos restauracao)","Message 14/27 (post-restore predicate)"));
   ui.checkbox(&mut self.post.a,crate::i18n::tr("Retorno A nao zero","Nonzero return A"));ui.checkbox(&mut self.post.b,crate::i18n::tr("Retorno B nao zero","Nonzero return B"));ui.checkbox(&mut self.post.bcb,crate::i18n::tr("Campo BCB nao zero","Nonzero BCB field"));
   ui.horizontal(|ui|{ui.add(egui::DragValue::new(&mut self.post.mode).prefix("60d: "));ui.add(egui::DragValue::new(&mut self.post.sub).prefix("60b: "));});
   ui.checkbox(&mut self.post.bit,"605 bit2");
   ui.label((if crate::i18n::english(){format!("Request reachable: {}",callbacks::event27(self.post))}else{format!("Solicitacao alcancavel: {}",callbacks::event27(self.post))}));
   ui.horizontal_wrapped(|ui|{for(i,n)in [8,4,0].into_iter().enumerate(){ui.checkbox(&mut self.slots[i],(if crate::i18n::english(){format!("Non-null field {n}")}else{format!("Campo {n} nao nulo")}));}});
   ui.label((if crate::i18n::english(){format!("Local helper gate: {} (delivery unknown)",callbacks::null_gate(self.slots))}else{format!("Gate local do helper: {} (entrega desconhecida)",callbacks::null_gate(self.slots))}));
   ui.separator();ui.label(crate::i18n::tr("Mensagem 14/13 (retorno 0x0; amostras locais)","Message 14/13 (return 0x0; local samples)"));
   ui.checkbox(&mut self.bit605,"605 bit1");ui.checkbox(&mut self.bit30,"30 bit1");
   let (v,ok)=callbacks::event13(self.bit605,self.bit30);ui.label((if crate::i18n::english(){format!("Projected 605 bit1: {} | request: {ok}",u8::from(v))}else{format!("605 bit1 projetado: {} | solicitacao: {ok}",u8::from(v))}));
  });
  ui.colored_label(AMBER,crate::i18n::tr("Sem ARM, RAM real, temporizacao, entrega de eventos, BLE ou controle eletrico.","No ARM execution, real RAM, timing, event delivery, BLE or electrical control."));
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn example_invalid_clears(){let mut p=Panel::new();p.example(2,0,false,[0,8]).unwrap();assert!(p.trace.is_some());assert!(p.example(5,0,false,[0,0]).is_err());assert!(p.trace.is_none());}
}
