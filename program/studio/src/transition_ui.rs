//! Independent symbolic state panel, never receives a Controller or transport.
use eframe::egui::{self,Color32,RichText};
use ls16_studio::transitions::{evaluate,verify_contract,Transition};
const AMBER:Color32=Color32::from_rgb(240,189,100);
pub struct Panel{current:u8,requested:u8,flag:bool,result:Option<Transition>,verified:Result<usize,String>}
impl Panel{
 pub fn new()->Self{Self{current:0,requested:0,flag:false,result:None,verified:verify_contract()}}
 pub fn example(&mut self,a:u8,b:u8,f:bool)->Result<(),String>{
  self.result=None;self.current=a;self.requested=b;self.flag=f;self.run()
 }
 fn run(&mut self)->Result<(),String>{
  self.result=None;self.verified.as_ref().map_err(Clone::clone)?;
  self.result=Some(evaluate(self.current,self.requested,u8::from(self.flag))?);Ok(())
 }
 pub fn draw(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Estados internos B45 | REV78/79","B45 internal states | REV78/79"));
  ui.colored_label(AMBER,crate::i18n::tr("Modelo numerico estatico; nao representa os estados visuais do Twin.","Static numeric model; does not represent Twin visual states."));
  match &self.verified{Ok(n)=>{ui.label((if crate::i18n::english(){format!("{n}/50 matrix cases verified by SHA-256 and parity.")}else{format!("{n}/50 casos da matriz conferidos por SHA-256 e paridade.")}));},Err(e)=>{ui.colored_label(AMBER,e);return;}}
  ui.label(crate::i18n::tr("Valores 0..4 sem nomes globais confirmados. Flag mock nao comprova estado real.","Values 0..4 have no confirmed global names. Mock flag does not establish actual state."));
  let mut dirty=false;
  ui.horizontal_wrapped(|ui|{ui.label(crate::i18n::tr("Atual","Current"));for n in 0..5{dirty|=ui.selectable_value(&mut self.current,n,n.to_string()).changed();}});
  ui.horizontal_wrapped(|ui|{ui.label(crate::i18n::tr("Solicitado","Requested"));for n in 0..5{dirty|=ui.selectable_value(&mut self.requested,n,n.to_string()).changed();}});
  dirty|=ui.checkbox(&mut self.flag,crate::i18n::tr("Flag mock = 1 (desmarcado = 0)","Mock flag = 1 (unchecked = 0)")).changed();
  if dirty{self.result=None;}
  ui.horizontal_wrapped(|ui|{
   if ui.button(crate::i18n::tr("Avaliar somente offline","Evaluate offline only")).clicked(){let _=self.run();}
   if ui.button(crate::i18n::tr("Exemplo 1 -> 0","Example 1 -> 0")).clicked(){let _=self.example(1,0,self.flag);}
   if ui.button(crate::i18n::tr("Exemplo 2 -> 0","Example 2 -> 0")).clicked(){let _=self.example(2,0,self.flag);}
   if ui.button(crate::i18n::tr("Sem escrita 4 -> 1","No write 4 -> 1")).clicked(){let _=self.example(4,1,self.flag);}
  });
  ui.separator();
  if let Some(t)=&self.result{
   let callbacks=if t.callback_labels.is_empty(){crate::i18n::tr("Nenhum no recorte","None in excerpt").into()}else{t.callback_labels.join(" -> ")};
   let path=match t.driver_path_static{Some("off_sleep_path")=>crate::i18n::tr("Caminho estatico de suspensao","Static suspend path"),Some("wake_path")=>crate::i18n::tr("Caminho estatico de reativacao","Static resume path"),Some("no_direct_path_resolved")=>crate::i18n::tr("Sem caminho direto classificado","No classified direct path"),_=>crate::i18n::tr("Nao aplicavel","Not applicable")};
   egui::Grid::new("rev78_result").striped(true).show(ui,|ui|{
    for (key,val) in [(crate::i18n::tr("Caso","Case"),format!("{} -> {} | flag {}",t.current,t.requested,t.mock_flag)),(crate::i18n::tr("Escrita local prevista","Expected local write"),if t.state_write{crate::i18n::tr("Sim","Yes")}else{crate::i18n::tr("Nao","No")}.into()),(crate::i18n::tr("Estado projetado","Projected state"),t.projected_state().to_string()),(crate::i18n::tr("Ordem dos callbacks","Callback order"),callbacks),(crate::i18n::tr("Classificacao por par","Pair classification"),path.into()),(crate::i18n::tr("Condicao local","Local condition"),t.local_gate_static.unwrap_or(crate::i18n::tr("Nao aplicavel","Not applicable")).into())]{
     ui.label(key);ui.label(RichText::new(val).monospace());ui.end_row();
    }
   });
  }else{ui.label(crate::i18n::tr("Nenhum resultado para os parametros atuais.","No result for current parameters."));}
  ui.separator();
  ui.colored_label(AMBER,crate::i18n::tr("Sem alvo efetivo em RAM, potencia ou efeito fisico confirmado. Nenhum comando de driver executado.","No confirmed actual RAM target, power or physical effect. No driver commands executed."));
  ui.label(crate::i18n::tr("A classificacao por par nao garante chamada ou efeito: inclusive 1 -> 0 com flag 1 e 2 -> 0 com gate de retorno. Sem alteracao de snapshot ou estado Studio.","Pair classification does not guarantee calls or effects, including 1 -> 0 with flag 1 and 2 -> 0 with resume gate. No snapshot or Studio state changes."));
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn model_cases_visible(){let mut p=Panel::new();for(a,b,f)in[(1,0,false),(1,0,true),(2,0,false),(4,1,true)]{p.example(a,b,f).unwrap();assert_eq!(p.result.as_ref().unwrap().mock_flag,u8::from(f));}assert!(!p.result.unwrap().state_write);}
 #[test]fn invalid_clears_previous(){let mut p=Panel::new();p.example(2,0,false).unwrap();assert!(p.example(5,0,false).is_err());assert!(p.result.is_none());}
}
