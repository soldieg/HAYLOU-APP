mod qa;
mod universal;
mod ota_layout;
mod discovery;
mod i18n;
mod physical;
mod inventory;
mod lab_ui;
mod transition_ui;
mod callback_ui;
mod energy_ui;
mod power_ui;
use eframe::egui::{self,Color32,RichText};
use ls16_studio::{Controller,Mode,display_name,kinds,packet_text,History,enhancements::{AutoClock,ReplayFilter}};
use ls16_device_model::{Sensor,studio::{PacketFault,TransactionFault,ScreenMode}};
use ls16_digital_twin::{Button,Display,Profile};
use ls16_protocol_model::Kind;
use ls16_protocol_extended::{ScreenGet,ScreenProfile};
use std::{path::{Path,PathBuf},time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
const GREEN:Color32=Color32::from_rgb(90,205,160);
const BLUE:Color32=Color32::from_rgb(120,174,237);
const AMBER:Color32=Color32::from_rgb(240,189,100);
#[derive(Clone,Copy,PartialEq,Eq)]enum Tab{Control,Screen,Protocol,Storage,Events,Lab,Power}
struct App{
 discovery_open:bool,discovery:discovery::Panel,universal_open:bool,firmware_lab:universal::Panel,c:Controller,physical_mode:bool,physical:physical::Panel,inventory:inventory::Panel,replay_inventory:bool,lab:lab_ui::Panel,power:power_ui::Panel,tab:Tab,access_secs:u64,charge:u8,sensor:bool,display:bool,
 sample_type:u8,sample_value:u32,alarm_secs:u64,notification:String,
 query:Kind,replay_index:usize,replay_path:String,snapshot_path:String,
 smoke:Option<Instant>,auto:bool,speed:u32,clock:AutoClock,last_tick:Instant,search:String,filter:ReplayFilter,root:PathBuf,qa:Option<qa::Capture>
}
macro_rules! act{($a:expr,$label:expr,$call:expr)=>{{let result=$call;$a.c.result($label,result);}}}
const SNAPSHOT_DIR:&str="STUDIO_SNAPSHOTS_UNIVERSAL_PUBLIC";
fn studio_version_label()->String{(if crate::i18n::english(){format!("{} | VIRTUAL / REPLAY / PHYSICAL",env!("CARGO_PKG_VERSION"))}else{format!("{} | VIRTUAL / REPLAY / FISICO",env!("CARGO_PKG_VERSION"))})}
fn snapshot_name(root:&Path)->String{
 let n=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
 root.join(SNAPSHOT_DIR).join(format!("virtual-{n}.json")).to_string_lossy().into_owned()
}
impl App{
 fn new(root:&Path,smoke:bool)->Self{Self{discovery_open:!cfg!(test),discovery:discovery::Panel::new(),universal_open:false,firmware_lab:universal::Panel::new(),physical_mode:false,physical:physical::Panel::new(root),inventory:inventory::Panel::new(root),replay_inventory:false,lab:lab_ui::Panel::new(),power:power_ui::Panel::default(),auto:false,speed:1,clock:AutoClock::default(),last_tick:Instant::now(),search:String::new(),filter:ReplayFilter::All,root:root.to_path_buf(),qa:None,c:Controller::default(),tab:Tab::Control,access_secs:60,charge:68,sensor:false,display:false,sample_type:0,sample_value:72,alarm_secs:90,notification:crate::i18n::tr("Notificacao de teste","Test notification").into(),query:Kind::Battery,replay_index:0,replay_path:root.join("H002_H003_RESULTS").join("H003_REPLAY_PRIVATE.json").to_string_lossy().into_owned(),snapshot_path:snapshot_name(root),smoke:smoke.then(Instant::now)}}
 fn draw(&mut self,ctx:&egui::Context){
  egui::TopBottomPanel::top("header").show(ctx,|ui|{
   ui.horizontal(|ui|{ui.heading("Haylou Studio Universal");ui.label(RichText::new(studio_version_label()).color(AMBER).strong());});
   ui.horizontal_wrapped(|ui|{
    if ui.selectable_label(!i18n::english(),"Português").clicked(){i18n::set_english(false);}
    if ui.selectable_label(i18n::english(),"English").clicked(){i18n::set_english(true);}
    if ui.add_enabled(!self.physical.busy(),egui::Button::new(i18n::tr("Dispositivos","Devices"))).clicked(){self.discovery_open=true;self.universal_open=false;self.physical_mode=false;self.auto=false;self.physical.reset_confirmation();}
    if ui.add_enabled(!self.physical.busy()&&!self.discovery.busy(),egui::Button::new("LS16 Studio")).clicked(){self.discovery_open=false;self.universal_open=false;self.physical_mode=false;}
    if self.discovery_open{return}
    if ui.add_enabled(!self.physical.busy(),egui::Button::new(if self.universal_open{crate::i18n::tr("Voltar ao LS16","Back to LS16")}else{crate::i18n::tr("Firmwares LS05 / LS11","LS05 / LS11 firmware")})).clicked(){self.universal_open=!self.universal_open;self.auto=false;self.physical_mode=false;self.physical.reset_confirmation();}
    if self.universal_open{ui.label(crate::i18n::tr("Modo offline; comandos fisicos desativados","Offline mode; physical commands disabled"));return}
    ui.add_enabled_ui(!self.physical.busy(),|ui|{
    if ui.selectable_label(!self.physical_mode&&self.c.mode==Mode::Virtual,crate::i18n::tr("Smartwatch virtual","Virtual smartwatch")).clicked(){self.physical_mode=false;self.physical.reset_confirmation();self.c.switch(Mode::Virtual);}
    if ui.selectable_label(!self.physical_mode&&self.c.mode==Mode::Replay,crate::i18n::tr("Replay historico","Historical replay")).clicked(){self.physical_mode=false;self.physical.reset_confirmation();self.c.switch(Mode::Replay);self.tab=Tab::Protocol;self.replay_inventory=false;self.auto=false;self.clock.reset();}
    if ui.selectable_label(self.physical_mode,crate::i18n::tr("Leitura fisica","Physical reader")).clicked(){self.enter_physical();}
    });
    ui.label(RichText::new(if self.physical_mode{crate::i18n::tr("Fisico: sessao unica experimental","Physical: experimental single session")}else{crate::i18n::tr("Ambiente offline","Offline environment")}).small().weak());
   });
  });
  if self.discovery_open{let mut target=None;egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|{target=self.discovery.draw(ui);});});if let Some(t)=target{self.physical.select_target(t);self.discovery_open=false;self.enter_physical();}return}
  if self.universal_open{egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().show(ui,|ui|self.firmware_lab.draw(ui));});return}
  egui::TopBottomPanel::bottom("status").show(ctx,|ui|{
   ui.horizontal(|ui|{ui.label(RichText::new("STATUS").strong().color(BLUE));if self.physical_mode{ui.label(if self.physical.busy(){crate::i18n::tr("Leitor em execucao","Reader running")}else{crate::i18n::tr("Modo fisico: sem sessao ativa","Physical mode: no active session")});}else{ui.label(&self.c.status);}});
  });
  if !self.physical_mode&&self.c.mode==Mode::Virtual{
   egui::SidePanel::left("device").default_width(310.0).min_width(270.0).resizable(true).show(ctx,|ui|{
    egui::ScrollArea::vertical().show(ui,|ui|self.watch(ui));
   });
  }
  egui::CentralPanel::default().show(ctx,|ui|{
   if self.physical_mode{
    egui::ScrollArea::vertical().show(ui,|ui|self.physical.draw(ui));
   }else if self.c.mode==Mode::Replay{
    egui::ScrollArea::vertical().show(ui,|ui|self.replay(ui));
   }else{
    ui.horizontal_wrapped(|ui|{
     for(tab,label)in [(Tab::Control,crate::i18n::tr("Controle","Control")),(Tab::Screen,crate::i18n::tr("Tela","Display")),(Tab::Protocol,crate::i18n::tr("Protocolo","Protocol")),(Tab::Storage,"Snapshots"),(Tab::Events,crate::i18n::tr("Eventos e dados","Events and data")),(Tab::Lab,crate::i18n::tr("Laboratorio B45","B45 laboratory")),(Tab::Power,"Power Lab")]{ui.selectable_value(&mut self.tab,tab,label);}
    });ui.separator();
    egui::ScrollArea::vertical().show(ui,|ui|match self.tab{Tab::Control=>self.controls(ui),Tab::Screen=>self.screen(ui),Tab::Protocol=>self.virtual_protocol(ui),Tab::Storage=>self.snapshots(ui),Tab::Events=>self.events(ui),Tab::Lab=>self.lab.draw(ui),Tab::Power=>self.power.draw(ui)});
   }
  });
 }
 fn enter_physical(&mut self){
  self.c.switch(Mode::Replay);self.auto=false;self.clock.reset();self.physical.reset_confirmation();self.physical_mode=true;
 }
 fn watch(&mut self,ui:&mut egui::Ui){
  ui.label(RichText::new(crate::i18n::tr("DISPOSITIVO SINTETICO","SYNTHETIC DEVICE")).small().color(BLUE).strong());
  let size=egui::vec2(ui.available_width().min(285.0),238.0);
  let(rect,_)=ui.allocate_exact_size(size,egui::Sense::hover());
  let p=ui.painter();let c=rect.center();let r=84.0;
  p.rect_filled(egui::Rect::from_center_size(c,egui::vec2(66.0,230.0)),10.0,Color32::from_rgb(62,69,80));
  p.circle_filled(c,r+6.0,Color32::from_rgb(103,111,124));
  p.circle_filled(c,r,Color32::from_rgb(14,18,23));
  p.rect_filled(egui::Rect::from_center_size(c+egui::vec2(r+10.0,-35.0),egui::vec2(14.0,25.0)),4.0,Color32::GRAY);
  p.rect_filled(egui::Rect::from_center_size(c+egui::vec2(r+8.0,36.0),egui::vec2(10.0,19.0)),3.0,Color32::GRAY);
  let screen=self.c.studio.screen_mode();
  let on=screen==ScreenMode::Interactive;
  let ambient=screen==ScreenMode::Ambient;
  let d=self.c.studio.device();
  let hour=(d.now()/3600)%24;let minute=(d.now()/60)%60;let t=if on||ambient{if self.c.studio.settings().is_ok_and(|s|!s.hour24){format!("{:02}:{:02} {}",if hour%12==0{12}else{hour%12},minute,if hour<12{"AM"}else{"PM"})}else{format!("{hour:02}:{minute:02}")}}else if screen==ScreenMode::PoweredDown{crate::i18n::tr("Sem energia","Powered off").into()}else{display_name(self.c.studio.display()).into()};
  p.text(c,egui::Align2::CENTER_CENTER,t,egui::FontId::proportional(if on{32.0}else if ambient{23.0}else{15.0}),if on{GREEN}else if ambient{Color32::from_rgb(130,140,146)}else{Color32::GRAY});
  if ambient{p.text(c+egui::vec2(0.0,30.0),egui::Align2::CENTER_CENTER,"AOD",egui::FontId::proportional(12.0),Color32::GRAY);} if on{p.text(c+egui::vec2(0.0,37.0),egui::Align2::CENTER_CENTER,format!("{}%",d.battery()),egui::FontId::proportional(14.0),GREEN);}
  p.circle_filled(c+egui::vec2(0.0,64.0),4.0,if self.c.connected(){GREEN}else{Color32::DARK_GRAY});
  ui.horizontal_wrapped(|ui|{if ui.button(crate::i18n::tr("Coroa","Crown")).clicked(){act!(self,crate::i18n::tr("Coroa","Crown"),self.c.press(Button::Crown));}if ui.button(crate::i18n::tr("Inferior","Lower button")).clicked(){act!(self,crate::i18n::tr("Inferior","Lower button"),self.c.press(Button::Lower));}});
  ui.horizontal_wrapped(|ui|{if ui.button(crate::i18n::tr("Girar esquerda","Rotate left")).clicked(){act!(self,"Encoder",self.c.press(Button::RotateLeft));}if ui.button(crate::i18n::tr("Girar direita","Rotate right")).clicked(){act!(self,"Encoder",self.c.press(Button::RotateRight));}});
  if ui.button(crate::i18n::tr("Simular movimento do pulso","Simulate wrist movement")).clicked(){act!(self,crate::i18n::tr("Pulso","Wrist raise"),self.c.wrist_raise());}
  self.display=self.c.studio.display()!=Display::Unavailable;
  if ui.checkbox(&mut self.display,crate::i18n::tr("Tela virtual funcional","Virtual display available")).changed(){act!(self,crate::i18n::tr("Tela","Display"),self.c.display(self.display));}
  ui.separator();
  ui.label(RichText::new(if self.c.connected(){crate::i18n::tr("CONECTADO VIRTUALMENTE","VIRTUALLY CONNECTED")}else{crate::i18n::tr("DESCONECTADO","DISCONNECTED")}).strong().color(if self.c.connected(){GREEN}else{AMBER}));
  ui.horizontal(|ui|{if ui.button(crate::i18n::tr("Conectar","Connect")).clicked(){act!(self,crate::i18n::tr("Conectar","Connect"),self.c.connect());}if ui.button(crate::i18n::tr("Desconectar","Disconnect")).clicked(){act!(self,crate::i18n::tr("Desconectar","Disconnect"),self.c.disconnect());}});
  let d=self.c.studio.device();
  ui.add(egui::ProgressBar::new(f32::from(d.battery())/100.0).text((if crate::i18n::english(){format!("Virtual battery: {}%",d.battery())}else{format!("Bateria virtual: {}%",d.battery())})));
  ui.label((if crate::i18n::english(){format!("Profile: {:?}",d.profile())}else{format!("Perfil: {:?}",d.profile())}));
  if let Some(left)=self.c.access_remaining(){ui.colored_label(AMBER,(if crate::i18n::english(){format!("Full access: {:02}:{:02} remaining",left/60,left%60)}else{format!("Acesso completo: {:02}:{:02} restantes",left/60,left%60)}));}
  if self.tab!=Tab::Power{ui.label((if crate::i18n::english(){format!("Illustrative current: {} uA",d.current_ua())}else{format!("Corrente ilustrativa: {} uA",d.current_ua())}));}
  ui.label((if crate::i18n::english(){format!("Virtual time: {} s",d.now())}else{format!("Tempo virtual: {} s",d.now())}));
  ui.horizontal_wrapped(|ui|{ui.add(egui::Slider::new(&mut self.charge,0..=100).suffix("%"));if ui.button(crate::i18n::tr("Injetar","Inject")).clicked(){act!(self,"Carga",self.c.charge(self.charge));}});
    ui.separator();
  ui.label(RichText::new(crate::i18n::tr("Relogio virtual","Virtual clock")).strong());
  if ui.checkbox(&mut self.auto,crate::i18n::tr("Avanco automatico","Automatic advance")).changed(){self.clock.reset();self.last_tick=Instant::now();}
  ui.horizontal(|ui|{
   ui.label("Velocidade");
   for speed in [1,10,60]{if ui.selectable_value(&mut self.speed,speed,format!("{speed}x")).changed(){self.clock.reset();self.last_tick=Instant::now();}}
  });
  ui.label(RichText::new(if self.auto{crate::i18n::tr("Automatico: tempo acelerado opcional","Automatic: optional accelerated time")}else{crate::i18n::tr("Manual: tempo congelado entre operacoes","Manual: time frozen between operations")}).small().weak());
  ui.horizontal_wrapped(|ui|{for(s,l)in[(1,"+1 s"),(60,"+1 min"),(3600,"+1 h"),(86400,"+24 h")]{if ui.button(l).clicked(){act!(self,crate::i18n::tr("Tempo virtual","Virtual time"),self.c.advance(s));}}});
 }
 fn controls(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Energia e acesso","Power and access"));
  ui.horizontal_wrapped(|ui|{for(p,l)in[(Profile::Economy,crate::i18n::tr("Economia","Economy")),(Profile::Normal,"Normal"),(Profile::Monitoring,crate::i18n::tr("Monitoramento","Monitoring"))]{if ui.selectable_label(self.c.studio.device().profile()==p,l).clicked(){act!(self,crate::i18n::tr("Perfil","Profile"),self.c.profile(p));}}});
  ui.horizontal_wrapped(|ui|{ui.add(egui::Slider::new(&mut self.access_secs,1..=3600).text(crate::i18n::tr("duracao (s)","duration (s)")));if ui.add_enabled(self.c.connected(),egui::Button::new(crate::i18n::tr("Autorizar acesso completo","Authorize full access"))).clicked(){act!(self,crate::i18n::tr("Acesso","Access"),self.c.access(self.access_secs,true));}});
    if ui.add_enabled(self.c.studio.device().profile()==Profile::FullAccess,egui::Button::new(crate::i18n::tr("Encerrar acesso / voltar ao perfil anterior","End access / return to previous profile"))).clicked(){act!(self,crate::i18n::tr("Encerrar acesso","End access"),self.c.finish_access());}
  ui.label(RichText::new(crate::i18n::tr("Autorizacao sintetica temporaria; termina com o relogio virtual ou a desconexao.","Temporary synthetic authorization; ends with the virtual watch or disconnection.")).small().weak());
  ui.separator();ui.heading(crate::i18n::tr("Configuracoes virtuais","Virtual settings"));
  ui.add(egui::Slider::new(&mut self.c.draft.brightness,0..=100).text(crate::i18n::tr("Brilho","Brightness")));
  ui.add(egui::Slider::new(&mut self.c.draft.display_secs,1..=60).text(crate::i18n::tr("Duracao da tela (s)","Display duration (s)")));
  ui.checkbox(&mut self.c.draft.metric,crate::i18n::tr("Unidades metricas","Metric units"));ui.checkbox(&mut self.c.draft.hour24,crate::i18n::tr("Horario 24h","24-hour time"));
  if self.c.studio.pending(){ui.colored_label(AMBER,crate::i18n::tr("Resultado incerto. Reconcilie antes de alterar ou salvar.","Uncertain result. Reconcile before changing or saving."));}
  let allowed=self.c.connected()&&self.c.studio.device().profile()==Profile::FullAccess&&!self.c.studio.pending();
  ui.horizontal_wrapped(|ui|{
   if ui.add_enabled(allowed,egui::Button::new(crate::i18n::tr("Aplicar simulacao geral","Apply general simulation"))).clicked(){act!(self,crate::i18n::tr("Aplicar","Apply"),self.c.apply(None));}
   if ui.add_enabled(self.c.connected()&&self.c.studio.pending(),egui::Button::new(crate::i18n::tr("Reconciliar","Reconcile"))).clicked(){act!(self,crate::i18n::tr("Reconciliar","Reconcile"),self.c.reconcile());}
   if ui.add_enabled(allowed,egui::Button::new(crate::i18n::tr("Desfazer","Undo"))).clicked(){act!(self,crate::i18n::tr("Desfazer","Undo"),self.c.undo());}
  });
  ui.collapsing(crate::i18n::tr("H009: confirmar um controle virtual","H009: confirm one virtual control"),|ui|{
   ui.label(crate::i18n::tr("Usa somente pares historicos conhecidos, com leitura virtual de confirmacao. Clique confirma apenas o controle selecionado; sem gravacao fisica.","Uses only known historical pairs with virtual confirmation. Clicking confirms only the selected control; no physical write."));
   ui.horizontal_wrapped(|ui|{
    use ls16_studio::ConfigControl as C;
    for (c,label) in [(C::Brightness,(if crate::i18n::english(){format!("Brightness {}",self.c.draft.brightness)}else{format!("Brilho {}",self.c.draft.brightness)})),(C::Duration,(if crate::i18n::english(){format!("Duration {}s",self.c.draft.display_secs)}else{format!("Duracao {}s",self.c.draft.display_secs)})),(C::HourFormat,(if crate::i18n::english(){format!("Time format {}h",if self.c.draft.hour24{24}else{12})}else{format!("Horario {}h",if self.c.draft.hour24{24}else{12})})),(C::Units,(if crate::i18n::english(){format!("Units {}",if self.c.draft.metric{"metricas"}else{"britanicas"})}else{format!("Unidades {}",if self.c.draft.metric{"metricas"}else{"britanicas"})}))]{
     if ui.add_enabled(allowed,egui::Button::new((if crate::i18n::english(){format!("Confirm {label}")}else{format!("Confirmar {label}")}))).clicked(){act!(self,crate::i18n::tr("H009 sintetico","Synthetic H009"),self.c.apply_h009(c,true,None));}
    }
   });
   ui.label(crate::i18n::tr("Desfazer H009: escolha o valor anterior e confirme uma nova transacao. Sem retry automatico.","Undo H009: select the previous value and confirm a new transaction. No automatic retry."));
  });
    match self.c.studio.settings(){
   Ok(s)=>{
    ui.horizontal_wrapped(|ui|{ui.label((if crate::i18n::english(){format!("Confirmed: brightness {} | display {}s | {} | {}h",s.brightness,s.display_secs,if s.metric{"metrico"}else{"britanico"},if s.hour24{24}else{12})}else{format!("Confirmado: brilho {} | tela {}s | {} | {}h",s.brightness,s.display_secs,if s.metric{"metrico"}else{"britanico"},if s.hour24{24}else{12})}));if self.c.draft_dirty(){ui.colored_label(AMBER,crate::i18n::tr("Alteracoes nao aplicadas (inclui tela)","Unapplied changes (including display)"));}});
    if ui.button(crate::i18n::tr("Descartar rascunho","Discard draft")).clicked(){act!(self,crate::i18n::tr("Descartar","Discard"),self.c.discard_draft());}
   }
   Err(_)=>{ui.colored_label(AMBER,crate::i18n::tr("Estado de configuracao incerto; reconcilie.","Uncertain configuration state; reconcile."));}
  }
  ui.collapsing(crate::i18n::tr("Falhas de transacao (somente virtual)","Transaction faults (virtual only)"),|ui|{
   ui.add_enabled_ui(allowed,|ui|{for(f,l)in[(TransactionFault::TimeoutBeforeCommit,crate::i18n::tr("Timeout antes","Timeout before")),(TransactionFault::TimeoutAfterCommit,crate::i18n::tr("Timeout depois","Timeout after")),(TransactionFault::DisconnectBeforeCommit,crate::i18n::tr("Desconectar antes","Disconnect before")),(TransactionFault::DisconnectAfterCommit,crate::i18n::tr("Desconectar depois","Disconnect after")),(TransactionFault::Malformed,crate::i18n::tr("Comando malformado","Malformed command"))]{if ui.button(l).clicked(){act!(self,crate::i18n::tr("Falha injetada","Injected fault"),self.c.apply(Some(f)));}}});
  });
  ui.collapsing(crate::i18n::tr("H010: laboratorio de sincronizacao offline","H010: offline synchronization laboratory"),|ui|{
   ui.label(crate::i18n::tr("Fixtures artificiais; nao consulta o relogio, nao representa amostras reais nem altera o modelo.","Synthetic fixtures; does not query a watch, represent real samples or alter the model."));
   use ls16_studio::HistoryDemo as D;
   ui.horizontal_wrapped(|ui|{
    for (d,label) in [(D::Matched,crate::i18n::tr("Estrutura correspondente","Matching structure")),(D::Zero,crate::i18n::tr("Zero explicito","Explicit zero")),(D::Absent,crate::i18n::tr("Sem contagem","No count")),(D::EmptyCount,crate::i18n::tr("Contagem vazia","Empty count")),(D::MissingTag,crate::i18n::tr("Tag ausente","Missing tag")),(D::OpaqueCount,crate::i18n::tr("Contagem opaca","Opaque count")),(D::NoDetail,crate::i18n::tr("Sem detalhe","No detail")),(D::Incomplete,crate::i18n::tr("Incompleto","Incomplete")),(D::EmptyDetail,crate::i18n::tr("Detalhe vazio","Empty detail")),(D::OpaqueDetail,crate::i18n::tr("Detalhe opaco","Opaque detail")),(D::Duplicate,crate::i18n::tr("Duplicado","Duplicate")),(D::Cancelled,crate::i18n::tr("Cancelar","Cancel"))]{
     if ui.add_enabled(self.c.connected(),egui::Button::new(label)).clicked(){act!(self,crate::i18n::tr("H010 sintetico","Synthetic H010"),self.c.history_demo(d));}
    }
   });
   ui.label(crate::i18n::tr("Quantidade de quadros nao equivale a quantidade de pontos nem a historico completo.","Frame count is not equivalent to data-point count or full history."));
  });
  ui.separator();ui.heading(crate::i18n::tr("Sensores e alertas sinteticos","Synthetic sensors and alerts"));
  if ui.checkbox(&mut self.sensor,crate::i18n::tr("Sensor virtual ativo","Virtual sensor active")).changed(){act!(self,"Sensor",self.c.enable_sensor(self.sensor));}
  ui.horizontal_wrapped(|ui|{
   egui::ComboBox::from_id_salt("sensor_kind").selected_text(["FC","SpO2","Passos"][usize::from(self.sample_type)]).show_ui(ui,|ui|{ui.selectable_value(&mut self.sample_type,0,"FC");ui.selectable_value(&mut self.sample_type,1,"SpO2");ui.selectable_value(&mut self.sample_type,2,"Passos");});
   ui.add(egui::DragValue::new(&mut self.sample_value).range(0..=100000));
   if ui.button(crate::i18n::tr("Injetar amostra","Inject sample")).clicked(){
    let sample=match self.sample_type{0=>u8::try_from(self.sample_value).ok().map(Sensor::HeartRate),1=>u8::try_from(self.sample_value).ok().map(Sensor::SpO2),_=>Some(Sensor::Steps(self.sample_value))};
    if let Some(s)=sample{act!(self,"Amostra",self.c.sample(s));}else{self.c.note(crate::i18n::tr("Valor fora do formato","Invalid value format"));}
   }
  });
  ui.horizontal(|ui|{ui.add(egui::DragValue::new(&mut self.alarm_secs).range(1..=604800).suffix(" s"));if ui.button(crate::i18n::tr("Agendar alarme","Schedule alarm")).clicked(){act!(self,"Alarme",self.c.alarm(self.alarm_secs));}});
  ui.horizontal(|ui|{ui.add(egui::TextEdit::singleline(&mut self.notification).char_limit(160).desired_width(210.0));if ui.button("Notificar").clicked(){act!(self,crate::i18n::tr("Notificacao","Notification"),self.c.notify(&self.notification));}});
  ui.label(RichText::new(crate::i18n::tr("Nenhuma medicao clinica ou consumo real. Todos os valores sao simulados.","No clinical measurements or actual power readings. All values are simulated.")).small().color(AMBER));
 }
 fn screen(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Tela virtual | configuracoes","Virtual display | settings"));
  ui.colored_label(AMBER,crate::i18n::tr("Somente simulacao. Configuracao nao comprova luz, alimentacao ou consumo real.","Simulation only. Settings do not establish actual light, power or consumption."));
  ui.label(crate::i18n::tr("Perfis de tela alteram o rascunho, nao o perfil energetico nem a tela fisica.","Display presets change the draft, not the energy profile or physical display."));
  let editable=!self.c.studio.pending();
  ui.add_enabled_ui(editable,|ui|{
   ui.horizontal_wrapped(|ui|{
    if ui.button(crate::i18n::tr("Economia (20 / 5s)","Economy (20 / 5s)")).clicked(){act!(self,crate::i18n::tr("Rascunho economia","Economy draft"),self.c.screen_preset(ScreenProfile::Economy));}
    if ui.button("Normal (60 / 5s)").clicked(){act!(self,crate::i18n::tr("Rascunho normal","Normal draft"),self.c.screen_preset(ScreenProfile::Normal));}
   });
   ui.separator();ui.heading("Rascunho");
   ui.add(egui::Slider::new(&mut self.c.draft.brightness,0..=100).text(crate::i18n::tr("Brilho (codigo)","Brightness (code)")));
   ui.add(egui::Slider::new(&mut self.c.draft.display_secs,1..=60).text(crate::i18n::tr("Duracao (s)","Duration (s)")));
   let mut raise=self.c.draft_flag(14);let mut aod=self.c.draft_flag(24);
   if ui.checkbox(&mut raise,crate::i18n::tr("Ativar ao levantar o pulso (bit 14)","Raise wrist to wake (bit 14)")).changed(){act!(self,crate::i18n::tr("Rascunho pulso","Wrist raise draft"),self.c.set_draft_flag(14,raise));}
   if ui.checkbox(&mut aod,"Always-on Display (bit 24)").changed(){act!(self,crate::i18n::tr("Rascunho AOD","AOD draft"),self.c.set_draft_flag(24,aod));}
  });
  ui.label(RichText::new(crate::i18n::tr("Pulso: 5 s (regra de ajuda B45 REV77), independente do timeout normal. AOD soma ate 250 uA (sintetico).","Wrist raise: 5 s (B45 REV77 helper), independent of normal timeout. AOD adds up to 250 uA (synthetic).")).small().weak());
  let allowed=self.c.connected()&&self.c.studio.device().profile()==Profile::FullAccess&&editable;
  ui.horizontal_wrapped(|ui|{
   if ui.add_enabled(allowed,egui::Button::new(crate::i18n::tr("Aplicar rascunho completo","Apply complete draft"))).clicked(){act!(self,crate::i18n::tr("Aplicar","Apply"),self.c.apply(None));}
   if ui.add_enabled(allowed,egui::Button::new(crate::i18n::tr("Desfazer","Undo"))).clicked(){act!(self,crate::i18n::tr("Desfazer","Undo"),self.c.undo());}
   if ui.add_enabled(editable,egui::Button::new(crate::i18n::tr("Descartar","Discard"))).clicked(){act!(self,crate::i18n::tr("Descartar","Discard"),self.c.discard_draft());}
   if ui.add_enabled(self.c.connected()&&!editable,egui::Button::new(crate::i18n::tr("Reconciliar","Reconcile"))).clicked(){act!(self,crate::i18n::tr("Reconciliar","Reconcile"),self.c.reconcile());}
  });
  if !allowed&&editable{ui.label(crate::i18n::tr("Para aplicar, conecte e autorize acesso completo em Controle.","Connect and authorize full access in Control to apply."));}
  if self.c.draft_dirty(){ui.colored_label(AMBER,if editable{crate::i18n::tr("Rascunho diferente do estado confirmado.","Draft differs from confirmed state.")}else{crate::i18n::tr("Resultado incerto; reconcilie.","Uncertain result; reconcile.")});}
  ui.separator();ui.heading(crate::i18n::tr("Estado confirmado do modelo","Confirmed model state"));
  match self.c.confirmed_screen(){
   Ok(s)=>{
    egui::Grid::new("screen_confirmed").striped(true).show(ui,|ui|{
     for(k,v)in [(crate::i18n::tr("Brilho","Brightness"),s.brightness().to_string()),("Duracao",format!("{} s",s.duration())),(crate::i18n::tr("Pulso","Wrist raise"),if s.raise(){"Ligado"}else{"Desligado"}.into()),("AOD",if s.aod(){"Ligado"}else{"Desligado"}.into()),(crate::i18n::tr("Mascara","Mask"),format!("0x{:08X}",s.mask()))]{ui.label(k);ui.monospace(v);ui.end_row();}
    });
   },
   Err(_)=>{ui.colored_label(AMBER,crate::i18n::tr("Configuracao nao confirmada.","Configuration unconfirmed."));}
  }
  ui.label(crate::i18n::tr("Bits restantes preservados. Desfazer e snapshots incluem a mascara.","Remaining bits preserved. Undo and snapshots include the mask."));
  ui.separator();ui.heading(crate::i18n::tr("Comportamento sintetico","Synthetic behavior"));
  ui.label((if crate::i18n::english(){format!("State: {:?} | illustrative current: {} uA",self.c.studio.screen_mode(),self.c.studio.device().current_ua())}else{format!("Estado: {:?} | corrente ilustrativa: {} uA",self.c.studio.screen_mode(),self.c.studio.device().current_ua())}));
  match self.c.studio.wake(){Some((origin,remaining))=>{ui.label((if crate::i18n::english(){format!("Origin: {:?} | {} s remaining",origin,remaining)}else{format!("Origem: {:?} | {} s restantes",origin,remaining)}));},None=>{ui.label(crate::i18n::tr("Sem temporizador interativo.","No interactive timer."));}}
  ui.label(RichText::new(crate::i18n::tr("Regra virtual: ultimo evento de ativacao escolhe o timer. Nao comprovada no hardware.","Virtual rule: latest activation event selects the timer. Not verified on hardware.")).small().weak());
  ui.horizontal_wrapped(|ui|{
   if ui.button(crate::i18n::tr("Levantar pulso","Raise wrist")).clicked(){act!(self,crate::i18n::tr("Pulso","Wrist raise"),self.c.wrist_raise());}
   if ui.button(crate::i18n::tr("Avancar 5 s","Advance 5 s")).clicked(){act!(self,crate::i18n::tr("Tempo","Time"),self.c.advance(5));}
  });
 }
 fn packet(&self,ui:&mut egui::Ui){if let Some(p)=&self.c.packet{ui.separator();ui.label(RichText::new(p.source).color(if self.c.mode==Mode::Replay{AMBER}else{GREEN}).strong());ui.add(egui::Label::new(RichText::new(packet_text(p)).monospace()).wrap().selectable(true));}}
 fn virtual_protocol(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Monitor de pacotes virtuais","Virtual packet monitor"));ui.label(crate::i18n::tr("10 GET dinamicos; sem transmissao BLE. Mascara inicial sintetica = zero.","10 dynamic GETs; no BLE transmission. Initial synthetic mask = zero."));
  ui.horizontal(|ui|{egui::ComboBox::from_id_salt("get_kind").selected_text(format!("{:?}",self.query)).show_ui(ui,|ui|{for k in kinds(){ui.selectable_value(&mut self.query,*k,format!("{k:?}"));}});if ui.button(crate::i18n::tr("Consultar","Query")).clicked(){act!(self,crate::i18n::tr("GET virtual","Virtual GET"),self.c.query(self.query));}});
  ui.horizontal_wrapped(|ui|{for(k,label)in [(ScreenGet::Mask,crate::i18n::tr("Mascara geral","General mask")),(ScreenGet::Raise,crate::i18n::tr("Pulso","Wrist raise")),(ScreenGet::Aod,"AOD")]{if ui.button(label).clicked(){act!(self,crate::i18n::tr("GET de tela","Display GET"),self.c.query_screen(k));}}});
  ui.collapsing(crate::i18n::tr("Injecao de falha no GET de bateria","Battery GET fault injection"),|ui|{for(f,l)in[(PacketFault::Timeout,"Timeout"),(PacketFault::Disconnect,crate::i18n::tr("Desconectar","Disconnect")),(PacketFault::Truncated,crate::i18n::tr("Truncar","Truncate")),(PacketFault::BadFooter,crate::i18n::tr("Rodape invalido","Invalid footer")),(PacketFault::WrongOpcode,crate::i18n::tr("Opcode incorreto","Incorrect opcode"))]{if ui.button(l).clicked(){act!(self,crate::i18n::tr("Falha de pacote","Packet fault"),self.c.packet_fault(f));}}});
  self.packet(ui);
 }
 fn replay(&mut self,ui:&mut egui::Ui){
  ui.horizontal(|ui|{ui.selectable_value(&mut self.replay_inventory,false,crate::i18n::tr("Corpus de capturas","Capture corpus"));ui.selectable_value(&mut self.replay_inventory,true,crate::i18n::tr("Inventario B45","B45 inventory"));});
  ui.separator();
  if self.replay_inventory{self.inventory.draw(ui);return;}
  ui.heading(crate::i18n::tr("Replay historico | somente leitura","Historical replay | read-only"));
  ui.label(RichText::new(crate::i18n::tr("As respostas pertencem a capturas anteriores; nao representam o estado atual do relogio. Os dados sao privados e locais.","Responses belong to earlier captures; they do not reflect the current watch state. Data remains private and local.")).color(AMBER));
  ui.add(egui::TextEdit::singleline(&mut self.replay_path).desired_width(f32::INFINITY));
  if ui.button(crate::i18n::tr("Carregar e verificar arquivo","Load and verify file")).clicked(){let r=self.c.load_history(Path::new(&self.replay_path));if r.is_ok(){self.replay_index=0;self.search.clear();self.filter=ReplayFilter::All;}self.c.result(crate::i18n::tr("Carregar replay","Load replay"),r);}
  if let Some(h)=self.c.history.as_ref(){
   let c=h.coverage();
   ui.separator();
   ui.heading(crate::i18n::tr("Cobertura do corpus carregado","Loaded corpus coverage"));
   for (label,n) in [(crate::i18n::tr("GET distintos","Distinct GETs"),c.distinct_gets),(crate::i18n::tr("Interpretados / parciais","Interpreted / partial"),c.interpreted_gets),(crate::i18n::tr("Tipos dinamicos presentes","Dynamic types present"),c.dynamic_gets)]{
    let max=c.distinct_gets.max(1);
    ui.add(egui::ProgressBar::new(n as f32/max as f32).text(format!("{label}: {n}/{}",c.distinct_gets)));
   }
   ui.label((if crate::i18n::english(){format!("{} observations | {} interpreted | {} partial | {} opaque | {} empty | {} rejected",c.observations,c.interpreted,c.partial,c.opaque,c.empty,c.rejected)}else{format!("{} observacoes | {} interpretadas | {} parciais | {} opacas | {} vazias | {} rejeitadas",c.observations,c.interpreted,c.partial,c.opaque,c.empty,c.rejected)}));
   ui.separator();
   let mut changed=false;
   ui.horizontal_wrapped(|ui|{
    ui.label(crate::i18n::tr("Busca","Search"));changed|=ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(crate::i18n::tr("Nome ou GET hexadecimal","Name or hexadecimal GET")).desired_width(280.0)).changed();
    egui::ComboBox::from_id_salt("evidence_filter").selected_text(self.filter.label()).show_ui(ui,|ui|{for f in ReplayFilter::ALL{changed|=ui.selectable_value(&mut self.filter,f,f.label()).changed();}});
    if ui.button(crate::i18n::tr("Limpar filtros","Clear filters")).clicked(){self.search.clear();self.filter=ReplayFilter::All;changed=true;}
   });
   let filtered=h.filtered(&self.search,self.filter);
   ui.label((if crate::i18n::english(){format!("{} of {} selectable observations",filtered.len(),c.observations)}else{format!("{} de {} observacoes selecionaveis",filtered.len(),c.observations)}));
   if changed{self.c.packet=None;}
   if filtered.is_empty(){self.c.packet=None;ui.colored_label(AMBER,crate::i18n::tr("Nenhum resultado para os filtros.","No results for the filters."));}
   else{
    let mut pos=filtered.iter().position(|&i|i==self.replay_index).unwrap_or(0);
    ui.horizontal(|ui|{
     if ui.button(crate::i18n::tr("Anterior","Previous")).clicked(){pos=pos.saturating_sub(1);}
     ui.add(egui::Slider::new(&mut pos,0..=filtered.len()-1).text(crate::i18n::tr("Indice filtrado","Filtered index")));
     if ui.button(crate::i18n::tr("Proximo","Next")).clicked(){pos=(pos+1).min(filtered.len()-1);}
    });
    egui::ComboBox::from_id_salt("filtered_selection").width(ui.available_width().min(650.0)).selected_text(&h.labels()[filtered[pos]]).show_ui(ui,|ui|{
     for (p,&i) in filtered.iter().enumerate(){ui.selectable_value(&mut pos,p,&h.labels()[i]);}
    });
    if self.replay_index!=filtered[pos]{self.c.packet=None;self.replay_index=filtered[pos];}
    if ui.button(crate::i18n::tr("Reproduzir selecao","Replay selection")).clicked(){act!(self,"Replay",self.c.replay(self.replay_index));}
    if self.c.packet.is_some(){if let Some(h)=self.c.history.as_ref(){if let Ok(r)=h.reading(self.replay_index){
     if let ls16_core_transport_v2::Source::Historical{pinned,..}=r.source(){ui.label(if *pinned{crate::i18n::tr("Origem: corpus H003 fixado","Source: pinned H003 corpus")}else{crate::i18n::tr("Origem: arquivo importado; contexto nao verificado","Source: imported file; context unverified")});}
     use ls16_studio::HistoryCheck as HC;
     match h.h010_check(self.replay_index){
      HC::NotActivity=>{},
      HC::StructureMatched=>{ui.label(crate::i18n::tr("H010: contagem e estrutura de atividade correspondem no corpus fixado. Valores privados ocultados; sem prova de historico completo.","H010: activity count and structure match in the pinned corpus. Private values hidden; no proof of full history."));},
      HC::Unverified=>{ui.colored_label(AMBER,crate::i18n::tr("H010: contexto nao verificado; nenhuma associacao promovida.","H010: unverified context; no association promoted."));},
      HC::EmptyDetail=>{ui.colored_label(AMBER,crate::i18n::tr("H010: detalhe vazio; nao interpretar como zero amostras.","H010: empty detail; do not interpret as zero samples."));},
      HC::ContextUnavailable|HC::Unresolved=>{ui.colored_label(AMBER,crate::i18n::tr("H010: contexto ou estrutura nao conclusivos.","H010: inconclusive context or structure."));}
     }
     if r.request()==ls16_core_transport_v2::REMINDER_LIST{
      match h.reminder_context(self.replay_index){
       Ok(c) if c.value==ls16_core_transport_v2::ReminderState::ExplicitZeroFromCountOnly=>{ui.label(crate::i18n::tr("Contagem anterior vinculada: zero lembretes. Corpo da resposta permanece vazio.","Linked previous count: zero reminders. Response body remains empty."));},
       _=>{ui.label(crate::i18n::tr("Contagem contextual indisponivel ou nao conclusiva.","Contextual count unavailable or inconclusive."));}
      }
     }
    }}}
   }
  }
  self.packet(ui);
 }
 fn save_snapshot(&self)->Result<(),String>{
  let path=Path::new(&self.snapshot_path);
  let default_dir=self.root.join(SNAPSHOT_DIR);
  if self.c.mode==Mode::Virtual && !self.c.connected() && !self.c.studio.pending()
   && path.parent()==Some(default_dir.as_path()) {
   std::fs::create_dir_all(&default_dir).map_err(|e|e.to_string())?;
  }
  self.c.save(path)
 }
 fn snapshots(&mut self,ui:&mut egui::Ui){
  ui.heading(crate::i18n::tr("Snapshots persistentes","Persistent snapshots"));
  ui.label(crate::i18n::tr("Desconecte e reconcilie antes de salvar ou restaurar. Nenhum arquivo existente sera sobrescrito.","Disconnect and reconcile before saving or restoring. Existing files will not be overwritten."));
  ui.add(egui::TextEdit::singleline(&mut self.snapshot_path).desired_width(f32::INFINITY));
  ui.horizontal(|ui|{
   if ui.button(crate::i18n::tr("Novo caminho","New path")).clicked(){self.snapshot_path=snapshot_name(&self.root);} if ui.button(crate::i18n::tr("Salvar novo","Save new")).clicked(){let r=self.save_snapshot();self.c.result(crate::i18n::tr("Salvar snapshot","Save snapshot"),r);}
   if ui.button(crate::i18n::tr("Restaurar","Restore")).clicked(){let r=self.c.restore(Path::new(&self.snapshot_path));if r.is_ok(){self.auto=false;self.clock.reset();self.last_tick=Instant::now();self.sensor=self.c.studio.snapshot_bytes().ok().and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v|v["payload"]["sensor_on"].as_bool()).unwrap_or(false);self.charge=self.c.studio.device().battery();}self.c.result(crate::i18n::tr("Restaurar snapshot","Restore snapshot"),r);}
  });
  ui.label(RichText::new(crate::i18n::tr("Snapshot v4 (origem e tempo de ativacao). V1/V2/V3 requerem suas versoes; nao e dump de firmware.","Snapshot v4 (activation origin and time). V1/V2/V3 require their matching versions; not a firmware dump.")).small().color(AMBER));
 }
 fn events(&self,ui:&mut egui::Ui){
  let d=self.c.studio.device();let (a,b,c)=d.losses();
  ui.heading(crate::i18n::tr("Eventos e armazenamento virtual","Virtual events and storage"));
  ui.label((if crate::i18n::english(){format!("Alarms: {} | samples: {} | notifications: {}",d.alarm_count(),d.samples().len(),d.notifications().len())}else{format!("Alarmes: {} | amostras: {} | notificacoes: {}",d.alarm_count(),d.samples().len(),d.notifications().len())}));
  ui.label((if crate::i18n::english(){format!("Dropped: samples {a} | notifications {b} | events {c}")}else{format!("Descartes: amostras {a} | notificacoes {b} | eventos {c}")}));
  egui::CollapsingHeader::new(crate::i18n::tr("Eventos do dispositivo","Device events")).default_open(true).show(ui,|ui|{for e in d.events().iter().rev(){ui.monospace(format!("{:>8}s  {:?}",e.at,e.event));}});
  ui.collapsing(crate::i18n::tr("Amostras sinteticas","Synthetic samples"),|ui|{for e in d.samples().iter().rev(){ui.monospace(format!("{:>8}s  {:?}",e.at,e.value));}});
  ui.collapsing(crate::i18n::tr("Notificacoes sinteticas","Synthetic notifications"),|ui|{for e in d.notifications().iter().rev(){ui.label(format!("{}s: {}",e.at,e.text));}});
  ui.collapsing(crate::i18n::tr("Log do aplicativo","Application log"),|ui|{for e in self.c.log.iter().rev(){ui.label(e);}});
 }
}
impl eframe::App for App{
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  self.physical.poll();self.discovery.poll();
  if self.physical.busy(){
   if ctx.input(|i|i.viewport().close_requested()){
    self.physical.cancel();
    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
   }
   ctx.request_repaint_after(Duration::from_millis(100));
  }
  let now=Instant::now();let elapsed=now.saturating_duration_since(self.last_tick);self.last_tick=now;
  self.clock.configure(self.auto,self.speed);
  let tick=self.clock.tick(self.c.mode,elapsed);
  if tick.seconds>0{
   let was_full=self.c.studio.device().profile()==Profile::FullAccess;
   let was_connected=self.c.connected();
   if let Err(e)=self.c.advance(tick.seconds){self.auto=false;self.c.note(format!("Relogio automatico pausado: {e}"));}
   else if was_full&&self.c.studio.device().profile()!=Profile::FullAccess{self.c.note(crate::i18n::tr("Acesso completo expirou; perfil anterior restaurado.","Full access expired; previous profile restored."));}
   else if was_connected&&!self.c.connected(){self.c.note(crate::i18n::tr("Bateria virtual descarregada; sessao encerrada.","Virtual battery depleted; session closed."));}
  }
  if tick.skipped_wall_seconds>0{self.c.note((if crate::i18n::english(){format!("Suspension: {} s of real time discarded by catch-up limit.",tick.skipped_wall_seconds)}else{format!("Suspensao: {} s de tempo real descartados pelo limite de catch-up.",tick.skipped_wall_seconds)}));}
  self.draw(ctx);
  if self.auto&&self.c.mode==Mode::Virtual{ctx.request_repaint_after(Duration::from_millis(100));}
  qa::update(self,ctx);
  if let Some(start)=self.smoke{
   if start.elapsed()>=Duration::from_secs(3){println!("NATIVE_WINDOW_SMOKE_OK");ctx.send_viewport_cmd(egui::ViewportCommand::Close);}else{ctx.request_repaint_after(Duration::from_millis(100));}
  }
 }
}
fn selftest(root:&Path)->Result<(),String>{
 physical::verify_installed(root)?;
 let mut c=Controller::default();c.connect()?;c.access(2,true)?;c.draft.brightness=40;c.apply(None)?;c.query(Kind::Brightness)?;c.advance(2)?;if c.apply(None).is_ok(){return Err("access expiry".into())}
 c.switch(Mode::Replay);if c.connected(){return Err("mode isolation".into())}
 lab_ui::selftest()?;ls16_studio::energy::verify()?;ls16_studio::callbacks::verify()?;ls16_studio::transitions::verify_contract()?;
 let profiles=ls16_studio::h012::run_profiles().map_err(|e|format!("{e:?}"))?;if profiles.len()!=6{return Err("profile count".into())}
 println!("PUBLIC_SELFTEST_OK: reader hash, simulator, contracts, six synthetic workloads; no BLE operation or private capture");
 Ok(())
}
fn private_selftest(root:&Path)->Result<(),String>{
 physical::verify_installed(root)?;println!("PHYSICAL_READER_HASH_OK; not launched");
 let path=root.join("H002_H003_RESULTS").join("H003_REPLAY_PRIVATE.json");let h=History::load(&path)?;let n=h.labels().len();for i in 0..n{h.view(i)?;}
 let cov=h.coverage();if (n,cov.distinct_gets,cov.interpreted_gets,cov.dynamic_gets,cov.interpreted,cov.partial,cov.opaque,cov.empty)!=(225,45,38,8,130,70,11,14){return Err(format!("coverage mismatch: {cov:?}"))}
 let inv=inventory::load(root)?;if inv.count!=7||inv.modules.words.len()!=8{return Err("inventory mismatch".into())}
 let mut p=Controller::default();p.connect()?;p.access(60,true)?;p.screen_preset(ScreenProfile::Normal)?;p.apply(None)?;p.set_draft_flag(24,true)?;p.draft.display_secs=15;p.apply(None)?;p.query_screen(ScreenGet::Raise)?;p.disconnect()?;p.display(true)?;if !p.wrist_raise()?{return Err("wrist wake mismatch".into())}if p.studio.wake()!=Some((ls16_device_model::studio::WakeOrigin::Wrist,5)){return Err("wrist deadline mismatch".into())}p.advance(5)?;if p.studio.screen_mode()!=ScreenMode::Ambient{return Err("AOD mismatch".into())}
 let snapshot=p.studio.snapshot_bytes().map_err(|e|format!("{e:?}"))?;
 let restored=ls16_device_model::studio::Studio::from_snapshot_bytes(&snapshot).map_err(|e|format!("{e:?}"))?;
 if restored.screen_mask().ok()!=Some((1<<14)|(1<<24)){return Err("screen snapshot mismatch".into())}
 println!("EXTENDED_COVERAGE_OK: 38/45 interpreted/partial, 8 dynamic keys in H003; 8 historical module words; screen snapshot v4");
 lab_ui::selftest()?;println!("REV80_POWER_OK: {}/6 groups",ls16_studio::energy::verify()?);println!("REV81_CONTRACT_OK: {}/2322 cases",ls16_studio::callbacks::verify()?);println!("REV78_79_CONTRACT_OK: {}/50 cases",ls16_studio::transitions::verify_contract()?);println!("B45_CONFIG_FTL_OK: seven historical payloads and selected symbolic trace");let mut c=Controller::default();c.connect()?;c.access(2,true)?;c.draft.brightness=40;c.apply(None)?;c.query(Kind::Brightness)?;c.advance(2)?;if c.apply(None).is_ok(){return Err("access expiry".into())}
 c.switch(Mode::Replay);if c.connected(){return Err("mode isolation".into())}c.history=Some(h);c.replay(0)?;
 let mut h009=Controller::default();h009.connect()?;h009.access(60,true)?;h009.draft.brightness=60;h009.apply(None)?;h009.draft.brightness=40;
 let result=h009.apply_h009(ls16_studio::ConfigControl::Brightness,true,None)?;
 if result.outcome!=ls16_studio::ConfigOutcome::LogicalMatch||result.persistence_proved{return Err("H009 mismatch".into())}
 println!("H009_VIRTUAL_TRANSACTION_OK");
 let matched=(0..n).filter(|&i|c.history.as_ref().unwrap().h010_check(i)==ls16_studio::HistoryCheck::StructureMatched).count();
 let demo=h009.history_demo(ls16_studio::HistoryDemo::Matched)?;
 if matched!=3||!demo.task_count_satisfied||demo.frames!=2||demo.points!=3||demo.full_semantics_proved||demo.current_device_state_proved{return Err("H010 mismatch".into())}
 println!("H010_OFFLINE_HISTORY_OK: 3 verified historical pairs, synthetic frame/point distinction");

 let profiles=ls16_studio::h012::run_profiles().map_err(|e|format!("H012: {e:?}"))?;
 let exposure:Vec<_>=profiles.iter().map(|(_,e)|(e.display_logical_s,e.temporary_access_s,e.queries)).collect();
 if exposure!=[(20,0,0),(10,0,0),(0,0,0),(10,0,6),(10,30,8),(10,60,9)]{return Err("H012 workload mismatch".into())}
 println!("H012_POWER_LAB_OK: six synthetic workloads; no electrical measurements");

 println!("STUDIO_SELFTEST_OK: {n} historical observations; settings GET, expiry, mode isolation");
 Ok(())
}
fn main()->eframe::Result{
 i18n::init();
 let replay_args=std::env::args().skip(1).collect::<Vec<_>>();
 if replay_args.first().is_some_and(|a|a=="--private-self-test"){
  if replay_args.len()!=2{std::process::exit(2)}
  if let Err(e)=private_selftest(Path::new(&replay_args[1])){eprintln!("{e}");std::process::exit(1)}return Ok(())
 }
 if replay_args.first().is_some_and(|a|a=="--layout-audit"){
  if replay_args.len()>2{std::process::exit(2)}
  let root=replay_args.get(1).map(PathBuf::from).unwrap_or_else(universal::sample_root);
  match universal::audit(&root){Ok(r) if r["all_verified"]==true=>{},_=>{eprintln!("Firmware integrity check failed");std::process::exit(1)}}
  match ota_layout::audit(&root){Ok(r)=>println!("{}",serde_json::to_string_pretty(&r).unwrap()),Err(e)=>{eprintln!("{e}");std::process::exit(1)}};return Ok(())
 }
 if replay_args.first().is_some_and(|a|a=="--firmware-audit"){
  if replay_args.len()>2{std::process::exit(2)}
  let root=replay_args.get(1).map(PathBuf::from).unwrap_or_else(universal::sample_root);
  match universal::audit(&root){Ok(r)=>{println!("{}",serde_json::to_string_pretty(&r).unwrap());if r["all_verified"]!=true{std::process::exit(1)}},Err(e)=>{eprintln!("{e}");std::process::exit(1)}};return Ok(())
 }
 if replay_args.first().is_some_and(|a|a=="--replay-audit"){
  if replay_args.len()!=3{std::process::exit(2)}
  let result=(||->Result<(),String>{use std::io::Write;
   let h=History::load(Path::new(&replay_args[1]))?;let v=h.transport_summary()?;let c=h.coverage();
   if v["records"]!=c.observations||v["typed_records"]!=c.interpreted+c.partial||v["typed_gets"]!=c.interpreted_gets{return Err("Coverage mismatch".into())}
   let mut f=std::fs::OpenOptions::new().write(true).create_new(true).open(&replay_args[2]).map_err(|_|"Output unavailable".to_string())?;
   f.write_all(serde_json::to_string(&v).map_err(|_|"JSON".to_string())?.as_bytes()).map_err(|_|"Write error".to_string())
  })();if result.is_err(){std::process::exit(1)}return Ok(())
 }
 let mut args=std::env::args().skip(1);let mut root=std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.to_path_buf())).unwrap_or_else(||PathBuf::from("."));let mut check=false;let mut smoke=false;let mut capture=None;
 while let Some(a)=args.next(){match a.as_str(){"--root"=>root=PathBuf::from(args.next().expect("root path")),"--self-test"=>check=true,"--smoke-window"=>smoke=true,"--qa-capture"=>capture=Some(PathBuf::from(args.next().expect("capture directory"))),_=>{eprintln!("Unknown argument: {a}");std::process::exit(2);}}}
 if check{if let Err(e)=selftest(&root){eprintln!("{e}");std::process::exit(1);}return Ok(())}
 let opts=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1120.0,820.0]).with_min_inner_size([880.0,600.0]),..Default::default()};
 eframe::run_native("Haylou Studio Universal 0.3.0",opts,Box::new(move|cc|{let mut style=(*cc.egui_ctx.style()).clone();
style.visuals=egui::Visuals::dark();
style.visuals.widgets.noninteractive.fg_stroke.color=Color32::from_rgb(215,221,230);
style.visuals.widgets.inactive.fg_stroke.color=Color32::from_rgb(220,225,233);
style.visuals.widgets.hovered.fg_stroke.color=Color32::WHITE;
style.visuals.widgets.inactive.bg_fill=Color32::from_rgb(48,54,64);
style.visuals.panel_fill=Color32::from_rgb(24,28,35);
style.visuals.window_fill=Color32::from_rgb(28,33,41);
for (text_style,size) in [(egui::TextStyle::Small,12.0),(egui::TextStyle::Body,15.0),(egui::TextStyle::Button,14.0),(egui::TextStyle::Heading,21.0),(egui::TextStyle::Monospace,14.0)]{
 if let Some(font)=style.text_styles.get_mut(&text_style){font.size=size;}
}
style.spacing.item_spacing=egui::vec2(8.0,6.0);
style.spacing.button_padding=egui::vec2(8.0,4.0);
style.spacing.interact_size.y=24.0;
cc.egui_ctx.set_style(style);let mut app=App::new(&root,smoke);if let Some(path)=capture{qa::setup(&mut app,path)?;}Ok(Box::new(app))}))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn header_version_matches_package(){assert!(studio_version_label().starts_with(concat!(env!("CARGO_PKG_VERSION")," | ")));}
 #[test]fn draw_all_virtual_tabs(){let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);for t in[Tab::Control,Tab::Screen,Tab::Protocol,Tab::Storage,Tab::Events,Tab::Lab,Tab::Power]{app.tab=t;let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));assert!(!out.shapes.is_empty());}}
 #[test]fn draw_replay_panel(){let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);app.c.switch(Mode::Replay);let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));assert!(!out.shapes.is_empty());}
}

#[cfg(test)]mod physical_ui_tests{
 use super::*;
 #[test]fn physical_mode_revokes_virtual_session(){let mut app=App::new(Path::new("."),false);app.c.connect().unwrap();app.c.access(60,true).unwrap();app.auto=true;app.enter_physical();assert!(app.physical_mode&&!app.auto&&!app.c.connected());assert_eq!(app.c.mode,Mode::Replay);assert!(!app.physical.busy());}
 #[test]fn render_physical_without_radio(){let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);app.enter_physical();let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));assert!(!out.shapes.is_empty());assert!(!app.physical.busy());}
}
#[cfg(test)]mod h008b_ui_tests{
 use super::*;
 #[test]fn draw_inventory_without_loading_or_radio(){let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);app.c.switch(Mode::Replay);app.replay_inventory=true;let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));assert!(!out.shapes.is_empty());assert!(!app.physical.busy());}
}
#[cfg(test)]mod h008e_gui_tests{
 use super::*;
 #[test]fn lab_does_not_mutate_studio(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  let prior=app.c.studio.snapshot_bytes().unwrap();
  app.tab=Tab::Lab;app.lab.example_ftl().unwrap();let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));
  assert!(!out.shapes.is_empty());assert_eq!(app.c.studio.snapshot_bytes().unwrap(),prior);assert!(!app.physical.busy());
 }
}
#[cfg(test)]mod h008f_gui_tests{
 use super::*;
 #[test]fn all_50_cases_preserve_snapshot_and_transport(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  app.c.display(true).unwrap();app.c.press(Button::Crown).unwrap();
  let before=app.c.studio.snapshot_bytes().unwrap();app.tab=Tab::Lab;
  for a in 0..5{for b in 0..5{for f in [false,true]{
   app.lab.example_transition(a,b,f).unwrap();
   assert!(!ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx)).shapes.is_empty());
   assert_eq!(app.c.studio.snapshot_bytes().unwrap(),before);
   assert!(!app.physical.busy());assert!(!app.c.connected());assert!(!app.physical_mode);
  }}}
 }
 #[test]fn active_virtual_session_is_unchanged(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  app.c.connect().unwrap();app.c.access(60,true).unwrap();
  let before=(app.c.studio.settings().unwrap(),app.c.studio.screen_mask().unwrap(),app.c.studio.device().profile(),app.c.studio.device().now(),app.c.access_remaining(),app.c.studio.wake(),app.c.studio.screen_mode());
  let log=app.c.log.clone();let draft=app.c.draft;app.tab=Tab::Lab;
  for a in 0..5{for b in 0..5{for f in [false,true]{
   app.lab.example_transition(a,b,f).unwrap();
   assert!(!ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx)).shapes.is_empty());
   assert!(app.c.connected());assert!(!app.physical.busy());assert!(!app.physical_mode);
   assert_eq!((app.c.studio.settings().unwrap(),app.c.studio.screen_mask().unwrap(),app.c.studio.device().profile(),app.c.studio.device().now(),app.c.access_remaining(),app.c.studio.wake(),app.c.studio.screen_mode()),before);
   assert_eq!(app.c.log,log);assert_eq!(app.c.draft,draft);
   assert!(matches!(app.c.studio.snapshot_bytes(),Err(ls16_device_model::studio::StudioError::Connected)));
  }}}
 }
 #[test]fn snapshot_directory_is_separate(){let p=snapshot_name(Path::new("."));assert!(p.contains("STUDIO_SNAPSHOTS_UNIVERSAL_PUBLIC"));}
}

#[cfg(test)]mod h008g_gui_tests{
 use super::*;
 #[test]fn callback_lab_preserves_disconnected_snapshot(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  app.c.display(true).unwrap();app.c.press(Button::Crown).unwrap();
  let prior=app.c.studio.snapshot_bytes().unwrap();let log=app.c.log.clone();app.tab=Tab::Lab;
  for a in 0..5{for b in 0..5{for f in [false,true]{for v in [0,8,16,32,56,255]{
   app.lab.example_callback(a,b,f,[v,!v]).unwrap();
   assert!(!ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx)).shapes.is_empty());
   assert_eq!(app.c.studio.snapshot_bytes().unwrap(),prior);assert_eq!(app.c.log,log);
   assert!(!app.c.connected()&&!app.physical.busy()&&!app.physical_mode);
  }}}}
 }
 #[test]fn callback_lab_preserves_active_session(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  app.c.connect().unwrap();app.c.access(60,true).unwrap();
  let before=(app.c.studio.settings().unwrap(),app.c.studio.screen_mask().unwrap(),app.c.studio.device().profile(),app.c.studio.device().now(),app.c.access_remaining(),app.c.studio.wake(),app.c.studio.screen_mode());
  let log=app.c.log.clone();let draft=app.c.draft;app.tab=Tab::Lab;
  for a in 0..5{for b in 0..5{for f in [false,true]{for v in [0,8,16,32,56,255]{
   app.lab.example_callback(a,b,f,[v,!v]).unwrap();
   assert!(!ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx)).shapes.is_empty());
   assert_eq!((app.c.studio.settings().unwrap(),app.c.studio.screen_mask().unwrap(),app.c.studio.device().profile(),app.c.studio.device().now(),app.c.access_remaining(),app.c.studio.wake(),app.c.studio.screen_mode()),before);
   assert_eq!(app.c.log,log);assert_eq!(app.c.draft,draft);assert!(app.c.connected()&&!app.physical.busy()&&!app.physical_mode);
  }}}}
 }
}

#[cfg(test)]mod h008h_gui_tests{
 use super::*;
 #[test]fn power_lab_preserves_snapshot(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  let before=app.c.studio.snapshot_bytes().unwrap();let log=app.c.log.clone();app.tab=Tab::Lab;
  for a in 0..5{for b in 0..5{for f in [false,true]{for v in [0,8,16,32,56,255]{
   app.lab.example_energy(a,b,f,[v,!v]).unwrap();
   assert!(!ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx)).shapes.is_empty());
   assert_eq!(app.c.studio.snapshot_bytes().unwrap(),before);assert_eq!(app.c.log,log);assert!(!app.c.connected()&&!app.physical.busy()&&!app.physical_mode);
  }}}}
 }
 #[test]fn power_lab_preserves_connected_session(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  app.c.connect().unwrap();app.c.access(60,true).unwrap();let log=app.c.log.clone();let draft=app.c.draft;
  let before=(app.c.studio.settings().unwrap(),app.c.studio.screen_mask().unwrap(),app.c.studio.device().profile(),app.c.studio.device().now(),app.c.access_remaining(),app.c.studio.wake(),app.c.studio.screen_mode());app.tab=Tab::Lab;
  for a in 0..5{for b in 0..5{for f in [false,true]{for v in [0,8,16,32,56,255]{
   app.lab.example_energy(a,b,f,[v,!v]).unwrap();
   assert!(!ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx)).shapes.is_empty());
   assert_eq!((app.c.studio.settings().unwrap(),app.c.studio.screen_mask().unwrap(),app.c.studio.device().profile(),app.c.studio.device().now(),app.c.access_remaining(),app.c.studio.wake(),app.c.studio.screen_mode()),before);
   assert_eq!(app.c.log,log);assert_eq!(app.c.draft,draft);assert!(app.c.connected()&&!app.physical.busy()&&!app.physical_mode);
  }}}}
 }
}

#[cfg(test)]
mod audit_snapshot_tests {
    use super::*;
    use std::fs;

    #[test]
    fn default_snapshot_saves_and_still_refuses_to_overwrite() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ls16-snapshot-{}-{unique}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut app = App::new(&root, false);
        let path = PathBuf::from(&app.snapshot_path);
        assert!(!path.parent().unwrap().exists());
        app.c.connect().unwrap();
        assert!(app.save_snapshot().is_err());
        assert!(!path.parent().unwrap().exists());
        app.c.disconnect().unwrap();
        app.save_snapshot().expect("the generated path must work on first use");
        let first = fs::read(&path).unwrap();
        assert_eq!(first, app.c.studio.snapshot_bytes().unwrap());
        assert!(app.save_snapshot().is_err());
        assert_eq!(fs::read(&path).unwrap(), first);

        let custom = root.join("missing-custom-dir/custom.json");
        app.snapshot_path = custom.to_string_lossy().into_owned();
        assert!(app.save_snapshot().is_err());
        assert!(!custom.parent().unwrap().exists());

        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
        fs::remove_dir(root).unwrap();
    }
}

#[cfg(test)]
mod universal_gui_regression{
 use super::*;
 #[test]
 fn firmware_lab_renders_without_touching_ls16_state(){
  let ctx=egui::Context::default();let mut app=App::new(Path::new("."),false);
  let prior=app.c.studio.snapshot_bytes().unwrap();let log=app.c.log.clone();
  app.universal_open=true;let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));
  assert!(!out.shapes.is_empty());assert_eq!(app.c.studio.snapshot_bytes().unwrap(),prior);assert_eq!(app.c.log,log);assert!(!app.physical.busy());
  app.universal_open=false;let out=ctx.run(egui::RawInput::default(),|ctx|app.draw(ctx));
  assert!(!out.shapes.is_empty());assert_eq!(app.c.studio.snapshot_bytes().unwrap(),prior);
 }
}
