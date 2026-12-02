//! Public real-device desktop interface. The historical simulation code remains in research libraries only.
mod discovery;
mod i18n;
mod live;
use eframe::egui::{self,Color32,RichText};
use discovery::{Found,Support};
use live::{Event,Log,Reading,State};
use i18n::tr;
use std::{collections::BTreeMap,path::PathBuf,sync::{Arc,mpsc::{self,Receiver,TryRecvError},atomic::{AtomicBool,Ordering}},time::Duration};

const FIELDS:&[&str]=&["model","standard_model","battery","charging","saving","brightness","duration","raise","aod","units","time_format","language","language_list","watchface_id","watchface_count","watchface_storage","protocol_version","watchface_version","album_storage","maps_storage","music_storage","reminder_count","alarm_count","social_mask","unparsed_watchface_bytes","face_styles","heart_interval","heart_alarm","heart_alarm_upper","heart_alarm_lower","bt_indicator","energy_bit_11","feature_mask","capability_word_1","capability_word_2","module_metadata","manufacturer","hardware_revision","software_revision","service_count","characteristic_count"];
fn label(key:&str)->&str{match key{
 "model"=>tr("Modelo lido (protocolo LS16)","Model read (LS16 protocol)"),"standard_model"=>tr("Modelo lido (GATT)","Model read (GATT)"),
 "firmware"=>tr("Firmware lido (LS16)","Firmware read (LS16)"),"standard_firmware"=>tr("Firmware lido (GATT)","Firmware read (GATT)"),
 "battery"=>tr("Bateria","Battery"),"charging"=>tr("Carregando","Charging"),"saving"=>tr("Economia de energia","Power saving"),
 "brightness"=>tr("Brilho","Brightness"),"duration"=>tr("Duração da tela","Display duration"),"raise"=>tr("Levantar pulso (bit 14)","Raise to wake (bit 14)"),"aod"=>tr("Tela sempre ativa (bit 24)","Always-on display (bit 24)"),
 "units"=>tr("Unidades","Units"),"time_format"=>tr("Formato de hora","Time format"),"language"=>tr("Idioma do relógio (código)","Watch language (code)"),
 "language_list"=>tr("Idiomas disponíveis","Supported languages"),"watchface_id"=>tr("Mostrador atual (ID)","Current watch face (ID)"),"watchface_count"=>tr("Mostradores identificados","Identified watch faces"),
 "watchface_storage"=>tr("Armazenamento de mostradores (SDK)","Watch-face storage (SDK)"),"protocol_version"=>tr("Versão do protocolo","Protocol version"),"watchface_version"=>tr("Versão dos mostradores","Watch-face version"),"album_storage"=>tr("Armazenamento de álbum","Album storage"),"maps_storage"=>tr("Armazenamento de mapas","Map storage"),"music_storage"=>tr("Armazenamento de música","Music storage"),"reminder_count"=>tr("Lembretes (contagem)","Reminders (count)"),"alarm_count"=>tr("Alarmes (contagem)","Alarms (count)"),"reminder_counts"=>tr("Contagem de lembretes e alarmes","Reminder/alarm counts"),"social_mask"=>tr("Notificações de apps (bits ativos)","App notifications (active bits)"),
 "unparsed_watchface_bytes"=>tr("Bytes de mostradores não interpretados","Unparsed watch-face bytes"),"face_styles"=>tr("Estilos de tela (códigos)","Display styles (codes)"),
 "heart_interval"=>tr("Monitoramento cardíaco (código de intervalo)","Heart monitoring (interval code)"),"heart_alarm"=>tr("Alerta cardíaco configurado","Heart alert setting"),"heart_alarm_upper"=>tr("Limite superior configurado","Configured upper limit"),"heart_alarm_lower"=>tr("Limite inferior configurado","Configured lower limit"),
 "bt_indicator"=>tr("Indicador Bluetooth do relógio","Watch Bluetooth indicator"),"energy_bit_11"=>tr("Energia (bit 11; interpretação parcial)","Power (bit 11; partial interpretation)"),"feature_mask"=>tr("Máscara de recursos","Feature mask"),
 "capability_word_1"=>tr("Capacidades — palavra 1","Capabilities — word 1"),"capability_word_2"=>tr("Capacidades — palavra 2","Capabilities — word 2"),"capabilities"=>tr("Capacidades","Capabilities"),
 "module_metadata"=>tr("Palavras de metadados reconhecidas","Recognized metadata words"),"manufacturer"=>tr("Fabricante informado","Reported manufacturer"),
 "hardware_revision"=>tr("Revisão de hardware","Hardware revision"),"software_revision"=>tr("Revisão de software","Software revision"),"service_count"=>tr("Serviços GATT","GATT services"),"characteristic_count"=>tr("Características GATT","GATT characteristics"),"battery_state"=>tr("Estado da bateria","Battery state"),
 "connect"=>tr("Conectar","Connect"),"disconnect"=>tr("Desconectar","Disconnect"),"transport_ack"=>tr("ACK de transporte","Transport ACK"),"subscribe_ack"=>tr("Assinar notificações ACK","Subscribe to ACK notifications"),"unsubscribe_ack"=>tr("Cancelar assinatura ACK","Unsubscribe ACK"),"gatt_service_discovery"=>tr("Descoberta GATT","GATT discovery"),"unassociated_notification"=>tr("Notificação não associada","Unassociated notification"),_=>key}}
fn state_label(s:State)->&'static str{match s{
 State::Idle=>tr("Não conectado","Not connected"),State::Locating=>tr("Localizando dispositivo","Locating device"),
 State::Connecting=>tr("Conectando","Connecting"),State::Connected=>tr("Conectado — leitura em andamento","Connected — reading"),
 State::Disconnecting=>tr("Encerrando conexão","Disconnecting"),State::Disconnected=>tr("Desconectado — última leitura","Disconnected — last read"),State::Uncertain=>tr("Estado de conexão não confirmado","Connection state unconfirmed")}}
fn result_label(s:&str)->&str{match s{
 "completed"=>tr("Leitura concluída","Read complete"),"cancelled"=>tr("Leitura cancelada","Read cancelled"),"timeout"=>tr("Tempo limite","Timeout"),
 "transport_error"=>tr("Falha de comunicação","Communication error"),"validated"=>tr("Resposta validada","Validated response"),"invalid_response"=>tr("Resposta inválida","Invalid response"),"uninterpreted_response"=>tr("Resposta não interpretada","Uninterpreted response"),"empty_response"=>tr("Resposta vazia","Empty response"),
 "no_response"=>tr("Sem resposta","No response"),"ambiguous_response"=>tr("Resposta ambígua","Ambiguous response"),"candidate"=>tr("Resposta candidata","Candidate response"),"discarded"=>tr("Descartado","Discarded"),"transport_accepted"=>tr("Aceito pelo transporte","Transport accepted"),
 "read_requested"=>tr("Leitura solicitada","Read requested"),"get_requested"=>tr("GET solicitado","GET requested"),"write_requested"=>tr("ACK solicitado","ACK requested"),"requested"=>tr("Solicitado","Requested"),"confirmed"=>tr("Confirmado","Confirmed"),"connected"=>tr("Conectado","Connected"),
 "model_or_firmware_not_validated"=>tr("Modelo ou firmware diferente do perfil validado; GETs adicionais não executados.","Model or firmware differs from the validated profile; additional GETs not sent."),
 "vendor_characteristic_absent"=>tr("Canal proprietário esperado ausente","Expected vendor channel absent"),"existing_connection"=>tr("Já existe uma conexão. Desconecte o outro aplicativo antes de ler.","Existing connection. Disconnect the other app before reading."),
 "cleanup_unconfirmed"|"connection_unconfirmed"=>tr("Estado da conexão não confirmado","Connection state unconfirmed"),"advertisement_changed"|"target_not_unique"=>tr("Não foi possível confirmar o dispositivo selecionado","Could not confirm selected device"),
 "adapter_unavailable"|"unsupported_platform"=>tr("Adaptador ou plataforma indisponível","Adapter or platform unavailable"),"exclusive_reader_busy"=>tr("Outro coletor está em uso","Another reader is active"),
 "link_lost"|"link_or_allowlist_failure"=>tr("Conexão perdida ou operação recusada","Connection lost or operation rejected"),"notification_stream_ended"|"notification_queue_busy"|"response_limit"=>tr("Canal de notificações instável","Notification channel unstable"),
 "github_cli_unavailable"=>tr("GitHub CLI não instalado. Abra o formulário pelo navegador.","GitHub CLI unavailable. Open the browser form."),"github_submission_failed"=>tr("Envio não confirmado. Verifique a autenticação do GitHub CLI e as issues antes de tentar novamente.","Submission not confirmed. Check GitHub CLI authentication and existing issues before retrying."),"github_submission_uncertain"=>tr("Resultado do envio incerto. Consulte as issues antes de reenviar.","Submission outcome uncertain. Check issues before resubmitting."),
 "export_failed"=>tr("Não foi possível salvar o log local","Could not save local log"),"no_communication"=>tr("Nenhuma comunicação registrada","No communication recorded"),"log_limit"=>tr("Limite de log excedido","Log limit exceeded"),"runtime_unavailable"=>tr("Leitor indisponível","Reader unavailable"),_=>tr("Falha ou resultado não confirmado","Failure or unconfirmed result")}}
fn display(r:&Reading)->String{match r{
 Reading::Text(s)=>s.clone(),Reading::Number(n)=>n.to_string(),Reading::Percent(n)=>format!("{n}%"),Reading::Seconds(n)=>format!("{n} s"),Reading::Kilobytes(n)=>format!("{n} KB"),Reading::Flag(v)=>if *v{tr("Sim","Yes")}else{tr("Não","No")}.into(),
 Reading::Metric(v)=>if *v{tr("Métricas","Metric")}else{tr("Imperiais","Imperial")}.into(),Reading::Hour24(v)=>if *v{"24 h"}else{"12 h"}.into(),Reading::Hex(n)=>format!("0x{n:08X}"),Reading::Count(n)=>n.to_string()}}
#[derive(Clone,Copy,PartialEq,Eq)]enum Tab{Info,Firmware,Log}
struct App{scanner:discovery::Panel,device:Option<Found>,state:State,tab:Tab,fields:BTreeMap<&'static str,Reading>,log:Vec<Log>,pending:Option<Receiver<Event>>,cancel:Arc<AtomicBool>,owned:bool,notice:Option<&'static str>,saved:Option<PathBuf>,share:bool,submission:Option<Receiver<Result<String,&'static str>>>,submitted:Option<String>,submission_error:Option<&'static str>,root:PathBuf}
impl App{
 fn new()->Self{Self{scanner:discovery::Panel::new(),device:None,state:State::Idle,tab:Tab::Info,fields:BTreeMap::new(),log:vec![],pending:None,cancel:Arc::new(AtomicBool::new(false)),owned:false,notice:None,saved:None,share:false,submission:None,submitted:None,submission_error:None,root:std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.to_path_buf())).unwrap_or_else(||PathBuf::from("."))}}
 fn busy(&self)->bool{self.pending.is_some()}
 fn select(&mut self,d:Found){self.device=Some(d);self.state=State::Idle;self.tab=Tab::Info;self.fields.clear();self.log.clear();self.owned=false;self.notice=None;self.saved=None;self.share=false;self.submitted=None;self.submission_error=None;}
 fn start(&mut self){if self.busy()||self.submission.is_some()||!self.owned{return}let Some(target)=self.device.clone()else{return};self.fields.clear();self.log.clear();self.saved=None;self.share=false;self.notice=None;self.submitted=None;self.submission_error=None;self.state=State::Locating;self.cancel=Arc::new(AtomicBool::new(false));let(tx,rx)=mpsc::channel();self.pending=Some(rx);live::spawn(target,tx,self.cancel.clone());}
 fn save(&mut self){if self.busy()||self.log.is_empty()||self.saved.is_some(){return}if let Some(d)=&self.device{match live::export(&self.root.join("communication_logs"),d,&self.fields,&self.log){Ok(p)=>self.saved=Some(p),Err(e)=>self.notice=Some(e)}}}
 fn poll(&mut self){
  let submission_result=self.submission.as_ref().and_then(|rx|match rx.try_recv(){Ok(r)=>Some(r),Err(TryRecvError::Disconnected)=>Some(Err("github_submission_uncertain")),Err(TryRecvError::Empty)=>None});
  if let Some(r)=submission_result{self.submission=None;match r{Ok(url)=>self.submitted=Some(url),Err(e)=>self.submission_error=Some(e)}}
  let mut done=None;
  if let Some(rx)=&self.pending{loop{match rx.try_recv(){
   Ok(Event::State(s))=>self.state=s,Ok(Event::Field(k,r))=>{self.fields.insert(k,r);},
   Ok(Event::Log(r))=>{if self.log.len()<10000{self.log.push(r)}else{self.cancel.store(true,Ordering::Relaxed);}},
   Ok(Event::Done(s))=>{done=Some(s);break},Err(TryRecvError::Empty)=>break,Err(TryRecvError::Disconnected)=>{done=Some("cleanup_unconfirmed");self.state=State::Uncertain;break}
  }}}
  if let Some(s)=done{self.pending=None;self.notice=Some(s);if matches!(self.state,State::Locating|State::Connecting){self.state=State::Idle;}self.save();}
 }
 fn field_row(&self,ui:&mut egui::Ui,key:&str){ui.label(label(key));if let Some(v)=self.fields.get(key){ui.label(display(v));}else{ui.label(RichText::new(tr("Não lido","Not read")).weak());}ui.end_row();}
 fn info(&self,ui:&mut egui::Ui){
  ui.heading(tr("Informações do dispositivo","Device information"));
  ui.label(tr("Somente respostas da sessão Bluetooth atual ou da última leitura concluída. Nenhum valor simulado.","Only responses from the current Bluetooth session or last completed read. No simulated values."));
  if self.device.as_ref().is_some_and(|d|d.support!=Support::Ls16){ui.colored_label(Color32::YELLOW,tr("Protocolo específico ainda sem suporte. Apenas leitura GATT padrão quando disponível.","Device-specific protocol not supported yet. Standard GATT reads only when available."));}
  egui::Grid::new("live_fields").num_columns(2).striped(true).min_col_width(200.0).show(ui,|ui|{for k in FIELDS{self.field_row(ui,k)}});
  if let Some(Reading::Hex(mask))=self.fields.get("feature_mask"){
   ui.collapsing(tr("Recursos — bits reportados pelo relógio (mapa SDK)","Features — watch-reported bits (SDK map)"),|ui|{
    ui.small(tr("Estados do mapa SDK; não comprovam presença de sensor ou comportamento físico.","SDK map states; do not prove sensor presence or physical behavior."));
    let names=[("Antiperda","Anti-loss"),("Sincronização automática","Auto sync"),("Sono","Sleep"),("Sono automático","Auto sleep"),("Chamadas","Call alerts"),("Chamadas perdidas","Missed calls"),("Mensagens","Messages"),("Redes sociais","Social apps"),("E-mail","Email"),("Calendário","Calendar"),("Sedentarismo","Sedentary reminder"),("Economia de energia","Power saving"),("Aviso duplo","Double alert"),("Campainha","Ringer"),("Levantar pulso","Raise to wake"),("Meta atingida","Goal reached"),("Frequência cardíaca em tempo real","Real-time heart rate"),("Superalarme","Super alarm"),("Monitor cardíaco","Heart monitor"),("Sensor de três eixos","Three-axis sensor"),("Vibração Pan","Pan vibration"),("Monitor de fadiga","Fatigue monitor"),("Vibração ao toque","Touch vibration"),("Duplo clique para voltar","Double click to go back"),("Tela sempre ativa","Always-on display"),("Modo esportivo","Sports mode"),("Monitor de estresse","Stress monitoring"),("Aviso de movimento","Movement alert"),("Exibição com tela apagada","Screen-off display"),("Monitor SpO2","SpO2 monitoring")];
    egui::Grid::new("feature_bits").striped(true).show(ui,|ui|{for (i,(pt,en)) in names.iter().enumerate(){ui.label(tr(pt,en));ui.label(if mask&(1u32<<i)!=0{tr("Ativo no mapa","Set in map")}else{tr("Inativo no mapa","Clear in map")});ui.end_row();}});
   });
  }

 }
 fn firmware(&mut self,ui:&mut egui::Ui){
  let Some(d)=self.device.as_ref()else{return};
  ui.heading(tr("Firmware do dispositivo","Device firmware"));
  egui::Grid::new("fw").striped(true).show(ui,|ui|{self.field_row(ui,"firmware");self.field_row(ui,"standard_firmware");self.field_row(ui,"hardware_revision");});
  ui.separator();
  ui.label(tr("Versão mais recente coletada pelo projeto (não necessariamente a última do fabricante):","Latest version collected by the project (not necessarily the manufacturer's latest):"));
  if let Some((v,_))=live::history(&d.model){ui.strong(v);let (versions,source)=if d.model.ends_with("(LS16)"){("B45","https://ls-app-file.haylou.com/firmwares/LS16_V1.0.0B45.zip")}else if d.model.ends_with("(LS05)"){("V001142, V001947","https://4pda.to/forum/index.php?showtopic=988205&st=2180")}else{("3.46, 3.55, 4.14, 4.21","https://ls-app-file.haylou.com/firmwares/V22.07.001.1.1.1.4.21_5_1_code_res_font.zip")};ui.label(format!("{} {versions}",tr("Histórico coletado:","Collected history:")));ui.hyperlink_to(tr("Origem do firmware coletado","Collected firmware source"),source);}else{ui.label(tr("Nenhum firmware disponível no acervo.","No firmware in the archive."));}
  ui.label(tr("Acervo: Solar Plus LS16 B45; Solar LS05 V001947; RS4 Plus LS11 4.21.","Archive: Solar Plus LS16 B45; Solar LS05 V001947; RS4 Plus LS11 4.21."));
  ui.colored_label(Color32::YELLOW,tr("Não existe método de dump integral validado nesta versão. Uma captura BIN/JSON de comunicação não é firmware.","No validated full-device firmware dump method in this version. A BIN/JSON communication capture is not firmware."));
  ui.separator();ui.heading(tr("Contribuir com suporte ao dispositivo","Contribute device support"));
  ui.label(tr("A leitura tenta obter o modelo e a versão real. O programa não inventa dados nem envia comandos de extração desconhecidos. O log é salvo localmente em dois arquivos técnicos, sem payload privado.","Reading attempts to obtain the real model and version. The program does not invent data or send unknown extraction commands. The log is saved locally as two technical files without private payloads."));
  if let Some(p)=&self.saved{ui.label(tr("Arquivos preparados para revisão:","Files prepared for review:"));ui.monospace(p.display().to_string());ui.label("communication.json");ui.label("communication.bin");ui.label("communication.zip");if ui.button(tr("Copiar caminho do ZIP","Copy ZIP path")).clicked(){ui.ctx().copy_text(p.join("communication.zip").display().to_string());}}
  else if !self.busy()&&!self.log.is_empty(){if ui.button(tr("Salvar par de arquivos","Save file pair")).clicked(){self.save();}}
  if let Some(d)=self.device.as_ref(){ui.collapsing(tr("Prévia do relatório público","Public report preview"),|ui|{ui.monospace(live::issue_report(d,&self.fields,&self.log));});}
  ui.checkbox(&mut self.share,tr("Revisei os dados e autorizo publicar este relatório técnico no GitHub público.","I reviewed the data and authorize publishing this technical report on public GitHub."));
  let url=self.device.as_ref().map(|d|live::issue_url(d,&self.fields)).unwrap_or_default();
  if ui.add_enabled(self.share&&!self.busy()&&self.submission.is_none()&&self.submitted.is_none()&&self.submission_error.is_none()&&!self.log.is_empty(),egui::Button::new(tr("Enviar relatório direto (GitHub CLI)","Submit report directly (GitHub CLI)"))).clicked(){
   if let Some(d)=self.device.clone(){let(tx,rx)=mpsc::channel();self.submission=Some(rx);live::submit_issue(d,self.fields.clone(),self.log.clone(),tx);}
  }
  if self.submission.is_some(){ui.spinner();ui.ctx().request_repaint_after(Duration::from_millis(150));}
  if let Some(url)=&self.submitted{ui.hyperlink_to(tr("Issue publicada — anexar ZIP revisado","Issue published — attach reviewed ZIP"),url);}
  if let Some(e)=self.submission_error{ui.colored_label(Color32::YELLOW,result_label(e));}
  if ui.add_enabled(self.share&&!self.busy()&&self.submission.is_none(),egui::Button::new(tr("Abrir formulário no navegador","Open browser form"))).clicked(){ui.ctx().open_url(egui::OpenUrl::new_tab(url));}
  ui.small(tr("O envio direto requer GitHub CLI instalado e autenticado pelo usuário. O formulário alternativo abre com modelo, firmware e origem preenchidos quando conhecidos. Anexe o communication.zip revisado (contém os dois arquivos) manualmente. O GitHub exige autenticação do usuário; nenhum token é incorporado ao programa. Não publique dados privados ou firmware sem autorização.","Direct submission requires GitHub CLI installed and authenticated by the user. The alternative form opens with model, firmware and source prefilled when known. Attach the reviewed communication.zip (contains both files) manually. GitHub requires user authentication; no token is embedded. Do not publish private data or firmware without permission."));
 }
 fn log_panel(&mut self,ui:&mut egui::Ui){
  ui.heading(tr("Log de comunicação","Communication log"));
  ui.label(tr("Somente operações entre computador e relógio: tempo relativo, direção, função, opcode, seletor, tamanho e resultado. Sem MAC, conta, localização, nome pessoal, Windows, dados de saúde ou conteúdo bruto.","Only PC/watch operations: relative time, direction, function, opcode, selector, size and result. No MAC, account, location, personal name, Windows, health data or raw payload."));
  if ui.add_enabled(!self.busy()&&!self.log.is_empty()&&self.saved.is_none(),egui::Button::new(tr("Salvar log","Save log"))).clicked(){self.save();}
  if self.saved.is_some(){ui.label(tr("Log BIN + JSON salvo localmente.","BIN + JSON log saved locally."));}
  egui::Grid::new("live_log").striped(true).show(ui,|ui|{
   for h in [tr("Tempo (ms)","Time (ms)"),tr("Direção","Direction"),tr("Operação","Operation"),"Opcode",tr("Seletor","Selector"),"Bytes",tr("Resultado","Result")]{ui.strong(h);}ui.end_row();
   for r in &self.log{ui.label(r.ms.to_string());ui.label(if r.direction=="pc_to_watch"{tr("PC → Relógio","PC → Watch")}else{tr("Relógio → PC","Watch → PC")});ui.label(label(r.operation));ui.monospace(r.opcode.map(|x|format!("0x{x:02X}")).unwrap_or_else(||"—".into()));ui.monospace(r.selector.map(|x|format!("0x{x:02X}")).unwrap_or_else(||"—".into()));ui.label(r.bytes.to_string());ui.label(result_label(r.result));ui.end_row();}
  });
 }
}
impl eframe::App for App{
 fn update(&mut self,ctx:&egui::Context,_:&mut eframe::Frame){
  self.poll();
  if self.submission.is_some(){ctx.request_repaint_after(Duration::from_millis(150));if ctx.input(|i|i.viewport().close_requested()){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}}
  if self.busy(){ctx.request_repaint_after(Duration::from_millis(100));if ctx.input(|i|i.viewport().close_requested()){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.cancel.store(true,Ordering::Relaxed);}}
  egui::TopBottomPanel::top("navigation").show(ctx,|ui|{ui.horizontal(|ui|{
   ui.heading("Haylou Studio Universal");
   if ui.selectable_label(!i18n::english(),"Português (BR)").clicked(){i18n::set_english(false)}
   if ui.selectable_label(i18n::english(),"English").clicked(){i18n::set_english(true)}
   if ui.add_enabled(!self.busy()&&self.submission.is_none(),egui::Button::new(tr("Dispositivos","Devices"))).clicked(){self.device=None;self.fields.clear();self.log.clear();self.state=State::Idle;self.saved=None;self.notice=None;}
  });});
  egui::CentralPanel::default().show(ctx,|ui|{
   if self.device.is_none(){egui::ScrollArea::vertical().show(ui,|ui|{if let Some(d)=self.scanner.draw(ui){self.select(d)}});return}
   if let Some(d)=&self.device{ui.heading(&d.model);ui.label(format!("{} {}",tr("Nome anunciado:","Advertised name:"),d.label));}
   ui.colored_label(if self.state==State::Connected{Color32::from_rgb(90,205,150)}else if self.state==State::Uncertain{Color32::LIGHT_RED}else{ui.visuals().text_color()},state_label(self.state));
   ui.add_enabled_ui(!self.busy(),|ui|{ui.checkbox(&mut self.owned,tr("Confirmo que o relógio é meu e está desconectado de outros coletores.","I confirm I own the watch and it is disconnected from other collectors."));});
   ui.horizontal(|ui|{
    if ui.add_enabled(self.owned&&!self.busy()&&self.submission.is_none(),egui::Button::new(tr("Ler dispositivo","Read device"))).clicked(){self.start();}
    if self.busy(){ui.spinner();if ui.button(tr("Parar leitura e desconectar","Stop reading and disconnect")).clicked(){self.cancel.store(true,Ordering::Relaxed);}}
    if let Some(n)=self.notice{ui.label(result_label(n));}
   });
   ui.horizontal(|ui|{ui.selectable_value(&mut self.tab,Tab::Info,tr("Dispositivo","Device"));ui.selectable_value(&mut self.tab,Tab::Firmware,"Firmware");ui.selectable_value(&mut self.tab,Tab::Log,tr("Comunicação","Communication"));});
   ui.separator();egui::ScrollArea::both().show(ui,|ui|match self.tab{Tab::Info=>self.info(ui),Tab::Firmware=>self.firmware(ui),Tab::Log=>self.log_panel(ui)});
  });
 }
}
fn main()->eframe::Result{
 i18n::init();
 if std::env::args().any(|x|x=="--self-test"){if !live::selfcheck(){std::process::exit(1)}println!("LIVE_SELFTEST_OK: fixed read-only allowlist and catalog history; no hardware accessed");return Ok(())}
 let opts=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1100.0,780.0]).with_min_inner_size([800.0,540.0]),..Default::default()};
 eframe::run_native("Haylou Studio Universal 0.4.0",opts,Box::new(|_|Ok(Box::new(App::new()))))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn initial_fields_are_empty(){let a=App::new();assert!(a.fields.is_empty()&&a.device.is_none()&&a.log.is_empty());assert_eq!(a.state,State::Idle);}
 #[test]fn select_resets_previous_state(){let mut a=App::new();a.fields.insert("battery",Reading::Percent(99));a.select(Found{label:"Haylou Solar".into(),model:"Solar (LS05)".into(),support:Support::Offline,address:"02:00:00:00:00:16".into()});assert!(a.fields.is_empty());assert!(!a.owned);assert_eq!(a.state,State::Idle);}
 #[test]fn display_real_values(){assert_eq!(display(&Reading::Percent(73)),"73%");assert_eq!(display(&Reading::Seconds(5)),"5 s");}
}
