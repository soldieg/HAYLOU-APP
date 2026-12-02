//! REV80 lab panel; does not receive a controller.
use eframe::egui::{self,Color32};
use ls16_studio::energy::{self,Projection,Status};
const AMBER:Color32=Color32::from_rgb(240,189,100);
pub struct Panel{a:u8,b:u8,flag:bool,bytes:[u8;2],verified:Result<usize,String>,result:Option<Projection>,error:Option<String>}
fn status(s:Status)->&'static str{match s{Status::Candidate=>crate::i18n::tr("Candidato alcancavel","Reachable candidate"),Status::Blocked=>crate::i18n::tr("Gate bloqueado","Gate blocked"),Status::NotSelected=>crate::i18n::tr("Nao selecionado","Not selected"),Status::ContextOnly=>crate::i18n::tr("Contexto separado","Separate context")}}
impl Panel{
 pub fn new()->Self{Self{a:2,b:0,flag:false,bytes:[0,0],verified:energy::verify(),result:None,error:None}}
 pub fn example(&mut self,a:u8,b:u8,f:bool,bytes:[u8;2])->Result<(),String>{self.a=a;self.b=b;self.flag=f;self.bytes=bytes;self.run()}
 fn run(&mut self)->Result<(),String>{self.result=None;self.error=None;match self.verified.as_ref().map_err(Clone::clone).and_then(|_|energy::evaluate(self.a,self.b,u8::from(self.flag),self.bytes)){Ok(p)=>{self.result=Some(p);Ok(())},Err(e)=>{self.error=Some(e.clone());Err(e)}}}
 pub fn draw(&mut self,ui:&mut egui::Ui){
 ui.heading(crate::i18n::tr("Dependencias energeticas | REV80","Power dependencies | REV80"));
 ui.colored_label(AMBER,crate::i18n::tr("Somente fluxo estatico; nao mede corrente, tensao ou clock.","Static flow only; no current, voltage or clock measurements."));
 match &self.verified{Ok(n)=>{ui.label((if crate::i18n::english(){format!("{n}/6 REV80 groups verified; independent REV81 gates.")}else{format!("{n}/6 grupos REV80 verificados; gates REV81 independentes.")}));},Err(e)=>{ui.colored_label(AMBER,e);return;}}
 let mut dirty=false;
 ui.horizontal_wrapped(|ui|{ui.label(crate::i18n::tr("Atual","Current"));for n in 0..5{dirty|=ui.selectable_value(&mut self.a,n,n.to_string()).changed();}ui.label(crate::i18n::tr("Solicitado","Requested"));for n in 0..5{dirty|=ui.selectable_value(&mut self.b,n,n.to_string()).changed();}});
 dirty|=ui.checkbox(&mut self.flag,crate::i18n::tr("Flag mock do dispatcher","Mock dispatcher flag")).changed();
 ui.horizontal_wrapped(|ui|{for i in 0..2{ui.label((if crate::i18n::english(){format!("Local byte {}",i+1)}else{format!("Byte local {}",i+1)}));dirty|=ui.add(egui::DragValue::new(&mut self.bytes[i])).changed();ui.monospace(format!("{:02X}",self.bytes[i]));}});
 if dirty{self.result=None;self.error=None;}
 ui.horizontal_wrapped(|ui|{
 if ui.button(crate::i18n::tr("Avaliar offline","Evaluate offline")).clicked(){let _=self.run();}
 if ui.button("Suspensao").clicked(){let _=self.example(0,2,false,[0,0]);}
 if ui.button(crate::i18n::tr("Retorno bloqueado","Resume blocked")).clicked(){let _=self.example(2,0,false,[0,8]);}
 if ui.button(crate::i18n::tr("Retorno candidato","Candidate resume")).clicked(){let _=self.example(2,0,false,[16,8]);}
 });
 if let Some(e)=&self.error{ui.colored_label(AMBER,e);}
 if let Some(p)=&self.result{
 ui.separator();ui.label((if crate::i18n::english(){format!("Projected state: {} | candidate write: {}",p.trace.transition.projected_state(),p.trace.transition.state_write)}else{format!("Estado projetado: {} | escrita candidata: {}",p.trace.transition.projected_state(),p.trace.transition.state_write)}));
 ui.label((if crate::i18n::english(){format!("Suspend: {} | Resume: {}",status(p.suspend),status(p.restore))}else{format!("Suspensao: {} | Retorno: {}",status(p.suspend),status(p.restore))}));
 ui.label(crate::i18n::tr("Alcance condicionado ao retorno das chamadas; nao significa execucao.","Reachability depends on calls returning; does not imply execution."));
 egui::Grid::new("power_groups").striped(true).show(ui,|ui|{
 for (i,(name,detail)) in [
 ("Pads",(if crate::i18n::english(){format!("{} of 6 candidate IDs; power argument = 1 in both paths.",p.pad_candidates)}else{format!("{} de 6 IDs candidatos; argumento de energia = 1 nos dois caminhos.",p.pad_candidates)})),
 ("SPIC2",crate::i18n::tr("Referencia de periferico; API efetiva desconhecida.","Peripheral reference; actual API unknown.").into()),
 ("LCD / IF8080",if p.clock_requests.is_empty(){crate::i18n::tr("Nenhuma sequencia selecionada.","No sequence selected.").into()}else{crate::i18n::tr("Solicitacoes candidatas 0 -> 1; alias ambíguo.","Candidate requests 0 -> 1; ambiguous alias.").into()}),
 ("GDMA",crate::i18n::tr("Evidencia de transferencia separada, nao obrigatoria no retorno.","Separate transfer evidence; not mandatory on resume.").into()),
 (crate::i18n::tr("Clock desconhecido","Unknown clock"),crate::i18n::tr("Sem frequencia atribuida.","No assigned frequency.").into()),
 (crate::i18n::tr("Pads adicionais","Additional pads"),(if crate::i18n::english(){format!("{} of 5 candidate requests; physical function unknown.",p.extra_candidates)}else{format!("{} de 5 pedidos candidatos; funcao fisica desconhecida.",p.extra_candidates)}))
 ].into_iter().enumerate(){ui.strong(name);ui.label(status(p.groups[i]));ui.label(detail);ui.end_row();}
 });
 }
 ui.separator();
 ui.colored_label(AMBER,crate::i18n::tr("Alimentacao do painel: desconhecida | clock efetivo: desconhecido","Panel power: unknown | actual clock: unknown"));
 ui.label(crate::i18n::tr("Nenhum consumo ou autonomia calculados. Sem controle eletrico, BLE ou modificacao do Twin.","No consumption or runtime calculated. No electrical control, BLE or Twin modification."));
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn invalid_clears(){let mut p=Panel::new();p.example(0,2,false,[0,0]).unwrap();assert!(p.result.is_some());assert!(p.example(5,0,false,[0,0]).is_err());assert!(p.result.is_none());}}
