//! Public real-device desktop interface. The historical simulation code remains in research libraries only.
mod discovery;
mod device_card;
mod ota_package;
mod ota_library;
mod hello_app;
mod hello_controls;
mod i18n;
mod live;
use eframe::egui::{self,Color32,RichText};
use discovery::{Found,Support};
use live::{Action,Alarm,AlarmEdit,DumpCheck,Event,Log,Reading,Setting,State};
use i18n::tr;
use std::{collections::BTreeMap,path::PathBuf,sync::{Arc,mpsc::{self,Receiver,TryRecvError},atomic::{AtomicBool,Ordering}},time::Duration};

const FIELDS:&[&str]=&["workout_indicator","sleep_indicator","sedentary_interval_code","sedentary_schedule","sedentary_pause","model","standard_model","battery","charging","saving","brightness","duration","raise","aod","units","time_format","language","language_list","watchface_id","watchface_count","watchface_storage","protocol_version","watchface_version","album_storage","maps_storage","music_storage","reminder_count","alarm_count","social_mask","unparsed_watchface_bytes","face_styles","heart_interval","heart_bit_16","heart_bit_18","latest_bpm","weather_unit","pan_vibration","touch_vibration","heart_alarm","heart_alarm_upper","heart_alarm_lower","bt_indicator","energy_bit_11","feature_mask","capability_word_1","capability_word_2","module_metadata","manufacturer","hardware_revision","software_revision","service_count","characteristic_count"];
fn label(key:&str)->&str{match key{"workout_indicator"=>tr("Indicador de exercício","Workout indicator"),"sleep_indicator"=>tr("Indicador de sono","Sleep indicator"),"sedentary_interval_code"=>tr("Intervalo de sedentarismo (código)","Sedentary interval (code)"),"sedentary_schedule"=>tr("Horário de lembrete de sedentarismo","Sedentary reminder schedule"),"sedentary_pause"=>tr("Pausa do lembrete","Reminder pause"),
 "ota_channel_inventory"=>tr("Inventário de canais OTA","OTA channel inventory"),"legacy_diagnostic_channel"=>tr("Canal de diagnóstico legado","Legacy diagnostic channel"),"legacy_ota_service_visible"=>tr("Serviço OTA legado visível","Legacy OTA service visible"),"legacy_ota_control_writable"=>tr("Canal de controle OTA gravável","Writable OTA control channel"),"legacy_ota_data_writable"=>tr("Canal de dados OTA gravável","Writable OTA data channel"),
 "firmware_export_check"=>tr("Verificação de extração de firmware","Firmware extraction check"),
 "model"=>tr("Modelo lido (protocolo LS16)","Model read (LS16 protocol)"),"standard_model"=>tr("Modelo lido (GATT)","Model read (GATT)"),
 "firmware"=>tr("Firmware lido (LS16)","Firmware read (LS16)"),"standard_firmware"=>tr("Firmware lido (GATT)","Firmware read (GATT)"),
 "battery"=>tr("Bateria","Battery"),"charging"=>tr("Carregando","Charging"),"saving"=>tr("Economia de energia","Power saving"),
 "brightness"=>tr("Brilho","Brightness"),"duration"=>tr("Duração da tela","Display duration"),"raise"=>tr("Levantar pulso (bit 14)","Raise to wake (bit 14)"),"aod"=>tr("Tela sempre ativa (bit 24)","Always-on display (bit 24)"),
 "units"=>tr("Unidades","Units"),"time_format"=>tr("Formato de hora","Time format"),"language"=>tr("Idioma do relógio (código)","Watch language (code)"),
 "language_list"=>tr("Idiomas disponíveis","Supported languages"),"watchface_id"=>tr("Mostrador atual (ID)","Current watch face (ID)"),"watchface_count"=>tr("Mostradores identificados","Identified watch faces"),
 "watchface_storage"=>tr("Armazenamento de mostradores (SDK)","Watch-face storage (SDK)"),"protocol_version"=>tr("Versão do protocolo","Protocol version"),"watchface_version"=>tr("Versão dos mostradores","Watch-face version"),"album_storage"=>tr("Armazenamento de álbum","Album storage"),"maps_storage"=>tr("Armazenamento de mapas","Map storage"),"music_storage"=>tr("Armazenamento de música","Music storage"),"reminder_count"=>tr("Lembretes (contagem)","Reminders (count)"),"alarm_count"=>tr("Alarmes (contagem)","Alarms (count)"),"reminder_counts"=>tr("Contagem de lembretes e alarmes","Reminder/alarm counts"),"social_mask"=>tr("Notificações de apps (bits ativos)","App notifications (active bits)"),
 "unparsed_watchface_bytes"=>tr("Bytes de mostradores não interpretados","Unparsed watch-face bytes"),"face_styles"=>tr("Estilos de tela (códigos)","Display styles (codes)"),
 "weather_unit"=>tr("Unidade de temperatura","Temperature unit"),"latest_bpm"=>tr("Última amostra cardíaca (local)","Last heart-rate sample (local)"),"pan_vibration"=>tr("Vibração Pan (SDK)","Pan vibration (SDK)"),"touch_vibration"=>tr("Vibração ao toque (SDK)","Touch vibration (SDK)"),"alarms"=>tr("Alarmes","Alarms"),"readable_characteristics"=>tr("Características GATT legíveis","Readable GATT characteristics"),
 "heart_bit_16"=>tr("Frequência cardíaca em tempo real (bit 16)","Real-time heart rate (bit 16)"),"heart_bit_18"=>tr("Monitor cardíaco (bit 18)","Heart monitor (bit 18)"),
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
 "group_no_valid_reply"=>tr("Nenhuma resposta válida nesta categoria","No valid reply in this category"),"ota_service_visible"=>tr("Serviço OTA visível","OTA service visible"),"ota_service_not_visible"=>tr("Serviço OTA não visível no modo atual","OTA service not visible in current mode"),
 "dump_method_unavailable"=>tr("Verificação concluída: nenhum método de extração compatível","Check complete: no compatible extraction method"),"dump_check_inconclusive"=>tr("Verificação inconclusiva","Extraction check inconclusive"),"dump_check_cancelled"=>tr("Verificação cancelada","Extraction check cancelled"),
 "set_requested"=>tr("Alteração solicitada","SET requested"),"set_acknowledged"=>tr("Alteração aceita pelo relógio; aguardando releitura","SET acknowledged; awaiting readback"),"readback_confirmed"=>tr("Releitura confirmou a alteração","Readback confirmed change"),"write_uncertain"=>tr("Alteração não confirmada. Leia novamente antes de tentar outra vez; o relógio pode ter mudado.","Change unconfirmed. Read again before retrying; the watch may have changed."),"invalid_setting"=>tr("Alteração fora do perfil permitido","Change outside allowed profile"),"baseline_unavailable"=>tr("Valor atual não confirmado; nenhuma alteração foi enviada","Current value unconfirmed; no change sent"),"alarm_list_incomplete"=>tr("Lista de alarmes incompleta ou ambígua","Alarm list incomplete or ambiguous"),
 "hello_open_failed"=>tr("Não foi possível abrir o Hello App.","Could not open Hello App."),
 "completed"=>tr("Leitura concluída","Read complete"),"cancelled"=>tr("Leitura cancelada","Read cancelled"),"timeout"=>tr("Tempo limite","Timeout"),
 "transport_error"=>tr("Falha de comunicação","Communication error"),"validated"=>tr("Resposta validada","Validated response"),"invalid_response"=>tr("Resposta inválida","Invalid response"),"uninterpreted_response"=>tr("Resposta não interpretada","Uninterpreted response"),"empty_response"=>tr("Resposta vazia","Empty response"),
 "no_response"=>tr("Sem resposta","No response"),"ambiguous_response"=>tr("Resposta ambígua","Ambiguous response"),"candidate"=>tr("Resposta candidata","Candidate response"),"discarded"=>tr("Descartado","Discarded"),"transport_accepted"=>tr("Aceito pelo transporte","Transport accepted"),
 "read_requested"=>tr("Leitura solicitada","Read requested"),"get_requested"=>tr("GET solicitado","GET requested"),"write_requested"=>tr("ACK solicitado","ACK requested"),"requested"=>tr("Solicitado","Requested"),"confirmed"=>tr("Confirmado","Confirmed"),"connected"=>tr("Conectado","Connected"),
 "model_or_firmware_not_validated"=>tr("Modelo ou firmware diferente do perfil validado; GETs adicionais não executados.","Model or firmware differs from the validated profile; additional GETs not sent."),
 "vendor_characteristic_absent"=>tr("Canal proprietário esperado ausente","Expected vendor channel absent"),"existing_connection"=>tr("Outro aplicativo está usando a conexão. Desconecte nele para alterar o relógio.","Another app is using the link. Disconnect it there before changing the watch."),
 "shared_connection_read_only"=>tr("Conexão em uso. Apenas dados Bluetooth padrão foram consultados. Libere a conexão para controles e alarmes.","Link already in use. Only standard Bluetooth data was queried. Free the connection to use controls and alarms."),
 "cleanup_unconfirmed"|"connection_unconfirmed"=>tr("Estado da conexão não confirmado","Connection state unconfirmed"),"advertisement_changed"|"target_not_unique"=>tr("Não foi possível confirmar o dispositivo selecionado","Could not confirm selected device"),
 "adapter_unavailable"|"unsupported_platform"=>tr("Adaptador ou plataforma indisponível","Adapter or platform unavailable"),"exclusive_reader_busy"=>tr("Outro coletor está em uso","Another reader is active"),
 "link_lost"|"link_or_allowlist_failure"=>tr("Conexão perdida ou operação recusada","Connection lost or operation rejected"),"notification_stream_ended"|"notification_queue_busy"|"response_limit"=>tr("Canal de notificações instável","Notification channel unstable"),
 "github_cli_unavailable"=>tr("GitHub CLI não instalado. Abra o formulário pelo navegador.","GitHub CLI unavailable. Open the browser form."),"github_submission_failed"=>tr("Envio não confirmado. Verifique a autenticação do GitHub CLI e as issues antes de tentar novamente.","Submission not confirmed. Check GitHub CLI authentication and existing issues before retrying."),"github_submission_uncertain"=>tr("Resultado do envio incerto. Consulte as issues antes de reenviar.","Submission outcome uncertain. Check issues before resubmitting."),
 "export_failed"=>tr("Não foi possível salvar o log local","Could not save local log"),"no_communication"=>tr("Nenhuma comunicação registrada","No communication recorded"),"log_limit"=>tr("Limite de log excedido","Log limit exceeded"),"runtime_unavailable"=>tr("Leitor indisponível","Reader unavailable"),_=>tr("Falha ou resultado não confirmado","Failure or unconfirmed result")}}
fn display(r:&Reading)->String{match r{
 Reading::Text(s)=>s.clone(),Reading::Number(n)=>n.to_string(),Reading::Percent(n)=>format!("{n}%"),Reading::Seconds(n)=>format!("{n} s"),Reading::Kilobytes(n)=>format!("{n} KB"),Reading::Flag(v)=>if *v{tr("Sim","Yes")}else{tr("Não","No")}.into(),
 Reading::Metric(v)=>if *v{tr("Métricas","Metric")}else{tr("Imperiais","Imperial")}.into(),Reading::Hour24(v)=>if *v{"24 h"}else{"12 h"}.into(),Reading::Hex(n)=>format!("0x{n:08X}"),Reading::Count(n)=>n.to_string(),Reading::Ids(a)=>a.iter().map(u32::to_string).collect::<Vec<_>>().join(", "),Reading::HeartSample{bpm,unix}=>format!("{} BPM | {} {}",bpm,tr("amostra Unix","sample Unix"),unix),Reading::Temperature(c)=>if *c{"°C"}else{"°F"}.into()}}
#[derive(Clone,Copy,PartialEq,Eq)]enum Tab{Info,Controls,Log,Advanced}
struct App{hello:Option<hello_app::Server>,alarm_editor:Option<(u8,u8,u8)>,full_read_ready:bool, sidebar_active:bool,library_open:bool,library:ota_library::Panel,reference_card:device_card::Card,scanner:discovery::Panel,device:Option<Found>,catalog_rx:Option<Receiver<Result<Option<live::RemoteSupport>,&'static str>>>,catalog:Option<live::RemoteSupport>,catalog_checked:bool,catalog_error:bool,state:State,tab:Tab,fields:BTreeMap<&'static str,Reading>,alarms:Option<Vec<Alarm>>,drafts:BTreeMap<&'static str,u32>,confirm:Option<Action>,experimental:bool,action:Action,log:Vec<Log>,pending:Option<Receiver<Event>>,cancel:Arc<AtomicBool>,owned:bool,notice:Option<&'static str>,saved:Option<PathBuf>,share:bool,submission:Option<Receiver<Result<String,&'static str>>>,submitted:Option<String>,submission_error:Option<&'static str>,root:PathBuf}
impl App{
 fn new()->Self{Self{hello:None,alarm_editor:None,full_read_ready:false,sidebar_active:false,library_open:false,library:Default::default(),reference_card:Default::default(),scanner:discovery::Panel::new(),device:None,catalog_rx:None,catalog:None,catalog_checked:false,catalog_error:false,state:State::Idle,tab:Tab::Info,fields:BTreeMap::new(),alarms:None,drafts:BTreeMap::new(),confirm:None,experimental:false,action:Action::Read,log:vec![],pending:None,cancel:Arc::new(AtomicBool::new(false)),owned:false,notice:None,saved:None,share:false,submission:None,submitted:None,submission_error:None,root:std::env::current_exe().ok().and_then(|p|p.parent().map(|p|p.to_path_buf())).unwrap_or_else(||PathBuf::from("."))}}
 fn busy(&self)->bool{self.pending.is_some()}
 fn select(&mut self,d:Found){self.alarm_editor=None;self.full_read_ready=false;self.sidebar_active=false;self.reference_card.select(&d);self.device=Some(d);if !cfg!(test){self.refresh_catalog();}self.state=State::Idle;self.tab=Tab::Info;self.fields.clear();self.alarms=None;self.drafts.clear();self.confirm=None;self.experimental=false;self.action=Action::Read;self.log.clear();self.owned=false;self.notice=None;self.saved=None;self.share=false;self.submitted=None;self.submission_error=None;}
 fn refresh_catalog(&mut self){if let Some(d)=&self.device{self.catalog=None;self.catalog_checked=false;self.catalog_error=false;let(tx,rx)=mpsc::channel();self.catalog_rx=Some(rx);live::fetch_catalog(d.model.clone(),tx);}}
 fn start(&mut self){self.start_action(Action::Read);}
 fn start_action(&mut self,action:Action){
  if self.busy()||self.submission.is_some()||!self.owned{return}
  let Some(target)=self.device.clone()else{return};
  if !matches!(action,Action::Read|Action::FirmwareCheck)&&!self.can_edit(){return}
  for k in ["firmware_export_check_status","firmware_export_check_error","firmware_export_capability_checked","firmware_export_method_available","legacy_diagnostic_channel","legacy_ota_service_visible","legacy_ota_control_writable","legacy_ota_data_writable"]{self.fields.remove(k);}
  match action{Action::Read=>{self.fields.clear();self.alarms=None;self.drafts.clear();},Action::FirmwareCheck=>{
   for k in ["model","firmware","standard_model","standard_firmware","hardware_revision","software_revision","service_count","characteristic_count","readable_characteristics"]{self.fields.remove(k);}
  },Action::Change(setting,_)=>{
   self.fields.remove(setting.key());self.drafts.remove(setting.key());
   if matches!(setting,Setting::Energy|Setting::HeartRealtime|Setting::HeartMonitor|Setting::Raise|Setting::Aod|Setting::PanVibration|Setting::TouchVibration){for k in ["feature_mask","raise","aod","pan_vibration","touch_vibration","energy_bit_11","heart_bit_16","heart_bit_18"]{self.fields.remove(k);}}
  },Action::Alarm(_,_)=>{self.alarms=None;},Action::ReadHeart=>{self.fields.remove("latest_bpm");},Action::FindWatch|Action::Clock(_)=>{}}
  self.sidebar_active=true;self.full_read_ready=false;self.action=action;self.confirm=None;self.experimental=false;self.log.clear();self.saved=None;self.share=false;self.notice=None;self.submitted=None;self.submission_error=None;self.state=State::Locating;self.cancel=Arc::new(AtomicBool::new(false));let(tx,rx)=mpsc::channel();self.pending=Some(rx);live::spawn(target,tx,self.cancel.clone(),action);
 }
 fn can_edit(&self)->bool{!self.busy()&&self.state==State::Disconnected&&self.owned&&self.submission.is_none()&&self.device.as_ref().is_some_and(|d|d.support==Support::Ls16)&&matches!(self.fields.get("model"),Some(Reading::Text(x)) if x=="LS16002")&&matches!(self.fields.get("firmware"),Some(Reading::Text(x)) if x=="V1.0.0R0.8T0.9H0.0B45")}
 fn save(&mut self){if self.busy()||self.log.is_empty()||self.saved.is_some(){return}if let Some(d)=&self.device{match live::export(&self.root.join("communication_logs").join(if self.action==Action::FirmwareCheck {"firmware_checks"} else {"sessions"}),d,&self.fields,&self.log){Ok(p)=>self.saved=Some(p),Err(e)=>self.notice=Some(e)}}}
 fn poll(&mut self){

  let catalog_result=self.catalog_rx.as_ref().and_then(|rx|match rx.try_recv(){Ok(r)=>Some(r),Err(TryRecvError::Disconnected)=>Some(Err("catalog_unavailable")),Err(TryRecvError::Empty)=>None});
  if let Some(r)=catalog_result{self.catalog_rx=None;self.catalog_checked=true;match r{Ok(v)=>self.catalog=v,Err(_)=>self.catalog_error=true}}
  let submission_result=self.submission.as_ref().and_then(|rx|match rx.try_recv(){Ok(r)=>Some(r),Err(TryRecvError::Disconnected)=>Some(Err("github_submission_uncertain")),Err(TryRecvError::Empty)=>None});
  if let Some(r)=submission_result{self.submission=None;match r{Ok(url)=>self.submitted=Some(url),Err(e)=>self.submission_error=Some(e)}}
  let mut done=None;
  if let Some(rx)=&self.pending{loop{match rx.try_recv(){
   Ok(Event::State(s))=>self.state=s,Ok(Event::Field(k,r))=>{self.fields.insert(k,r);},Ok(Event::Alarms(a))=>self.alarms=Some(a),
   Ok(Event::Log(r))=>{if self.log.len()<10000{self.log.push(r)}else{self.cancel.store(true,Ordering::Relaxed);}},
   Ok(Event::Done(s))=>{done=Some(s);break},Err(TryRecvError::Empty)=>break,Err(TryRecvError::Disconnected)=>{done=Some("cleanup_unconfirmed");self.state=State::Uncertain;break}
  }}}
  if let Some(s)=done{self.pending=None;self.notice=Some(s);self.full_read_ready=self.action==Action::Read&&s=="completed";
   if self.action==Action::FirmwareCheck{
    let result=DumpCheck::from_result(s);
    self.fields.insert("firmware_export_check_status",Reading::Text(result.code().into()));
    if result==DumpCheck::Inconclusive{self.fields.insert("firmware_export_check_error",Reading::Text(s.into()));}
    self.notice=Some(result.code());
   }
   if matches!(self.action,Action::Change(..)|Action::Alarm(..))&&(s!="completed"||self.state==State::Uncertain){self.fields.remove("model");self.fields.remove("firmware");self.confirm=None;self.experimental=false;}if matches!(self.state,State::Locating|State::Connecting)||(s=="shared_connection_read_only"){self.state=State::Idle;}self.save();}
 }
 fn field_row(&self,ui:&mut egui::Ui,key:&str){ui.label(label(key));if let Some(v)=self.fields.get(key){ui.label(if key=="language"{match v{Reading::Number(0)=>tr("Inglês (0)","English (0)").into(),Reading::Number(11)=>tr("Português (11)","Portuguese (11)").into(),_=>display(v)}}else{display(v)});}else{ui.label(RichText::new(tr("Não lido","Not read")).weak());}ui.end_row();}
 fn info(&mut self,ui:&mut egui::Ui){
  ui.heading(tr("Informações do dispositivo","Device information"));
  ui.label(tr("Somente respostas da sessão Bluetooth atual ou de leituras anteriores deste dispositivo. Alterações atualizam apenas os campos confirmados. Nenhum valor simulado.","Only responses from the current or previous reads of this device. Changes update only verified fields. No simulated values."));
  if self.device.as_ref().is_some_and(|d|d.support!=Support::Ls16){ui.colored_label(Color32::YELLOW,tr("Protocolo específico ainda sem suporte. Apenas leitura GATT padrão quando disponível.","Device-specific protocol not supported yet. Standard GATT reads only when available."));}
  ui.separator();
  egui::Grid::new("live_fields").num_columns(2).striped(true).min_col_width(200.0).show(ui,|ui|{for k in FIELDS{self.field_row(ui,k)}});
  if let Some(Reading::Hex(mask))=self.fields.get("feature_mask"){
   ui.collapsing(tr("Recursos — bits reportados pelo relógio (mapa SDK)","Features — watch-reported bits (SDK map)"),|ui|{
    ui.small(tr("Estados do mapa SDK; não comprovam presença de sensor ou comportamento físico.","SDK map states; do not prove sensor presence or physical behavior."));
    let names=[("Antiperda","Anti-loss"),("Sincronização automática","Auto sync"),("Sono","Sleep"),("Sono automático","Auto sleep"),("Chamadas","Call alerts"),("Chamadas perdidas","Missed calls"),("Mensagens","Messages"),("Redes sociais","Social apps"),("E-mail","Email"),("Calendário","Calendar"),("Sedentarismo","Sedentary reminder"),("Economia de energia","Power saving"),("Aviso duplo","Double alert"),("Campainha","Ringer"),("Levantar pulso","Raise to wake"),("Meta atingida","Goal reached"),("Frequência cardíaca em tempo real","Real-time heart rate"),("Superalarme","Super alarm"),("Monitor cardíaco","Heart monitor"),("Sensor de três eixos","Three-axis sensor"),("Vibração Pan","Pan vibration"),("Monitor de fadiga","Fatigue monitor"),("Vibração ao toque","Touch vibration"),("Duplo clique para voltar","Double click to go back"),("Tela sempre ativa","Always-on display"),("Modo esportivo","Sports mode"),("Monitor de estresse","Stress monitoring"),("Aviso de movimento","Movement alert"),("Exibição com tela apagada","Screen-off display"),("Monitor SpO2","SpO2 monitoring")];
    egui::Grid::new("feature_bits").striped(true).show(ui,|ui|{for (i,(pt,en)) in names.iter().enumerate(){ui.label(tr(pt,en));ui.label(if mask&(1u32<<i)!=0{tr("Ativo no mapa","Set in map")}else{tr("Inativo no mapa","Clear in map")});ui.end_row();}});
   });
  }

 }

 fn choice_label(setting:Setting,v:u32)->String{match setting{
 Setting::Brightness=>format!("{v}%"),Setting::Duration=>format!("{v} s"),Setting::Metric=>if v==1{tr("Métricas","Metric")}else{tr("Imperiais","Imperial")}.into(),
 Setting::Hour24=>if v==1{"24 h"}else{"12 h"}.into(),Setting::Temperature=>if v==1{"°C"}else{"°F"}.into(),Setting::HeartMode=>if v==0{tr("Desligado (código 0)","Off (code 0)").into()}else{format!("{} {v}",tr("Modo SDK","SDK mode"))},
 Setting::Language=>if v==0{tr("Inglês (0)","English (0)").into()}else if v==11{tr("Português (11)","Portuguese (11)").into()}else{v.to_string()},Setting::Watchface=>format!("ID {v}"),_=>if v==1{tr("Ativo","On")}else{tr("Inativo","Off")}.into()}}
 fn controls(&mut self,ui:&mut egui::Ui){
  ui.heading(tr("Controles do relógio","Watch controls"));
  ui.label(tr("Comandos do coletor antigo, restritos ao LS16002/B45. Cada alteração abre uma sessão real, confere o valor atual, envia um SET e exige ACK e releitura. Não há repetição automática.","Legacy collector commands, restricted to LS16002/B45. Each change opens a real session, reads the current value, sends one SET and requires ACK and readback. No automatic retry."));
  if !self.can_edit(){ui.label(tr("Leia primeiro o relógio e confirme propriedade. Os controles só são habilitados com modelo e firmware compatíveis.","Read the watch first and confirm ownership. Controls are enabled only with compatible model and firmware."));}
  let can=self.can_edit();
  egui::Grid::new("setting_editors").striped(true).num_columns(4).show(ui,|ui|{
   for setting in live::SETTINGS{
    let k=setting.key();let current=self.fields.get(k).and_then(|x|setting.value(x));
    ui.label(label(k));ui.label(current.map(|v|Self::choice_label(setting,v)).unwrap_or_else(||tr("Não lido","Not read").into()));
    let opts:Vec<u32>=if setting==Setting::Watchface{match self.fields.get("watchface_ids"){Some(Reading::Ids(a))=>a.clone(),_=>vec![]}}else{setting.choices().to_vec()};
    let draft=self.drafts.entry(k).or_insert_with(||current.filter(|v|opts.contains(v)).or_else(||opts.first().copied()).unwrap_or(0));
    ui.add_enabled_ui(can&&current.is_some()&&!opts.is_empty(),|ui|{egui::ComboBox::from_id_salt(k).selected_text(Self::choice_label(setting,*draft)).show_ui(ui,|ui|{for v in &opts{ui.selectable_value(draft,*v,Self::choice_label(setting,*v));}});});
    let value=*draft;
    if ui.add_enabled(can&&current.is_some()&&current!=Some(value)&&opts.contains(&value),egui::Button::new(tr("Preparar","Prepare"))).clicked(){self.confirm=Some(Action::Change(setting,value));self.experimental=false;}
    ui.end_row();
   }
  });
  ui.collapsing(tr("Alarmes","Alarms"),|ui|{
   if let Some(alarms)=&self.alarms{
    if alarms.is_empty(){ui.label(tr("Nenhum alarme existente confirmado.","No existing alarms confirmed."));}
    for alarm in alarms{
     let times=alarm.times.iter().map(|(h,m)|format!("{h:02}:{m:02}")).collect::<Vec<_>>().join(", ");
     ui.horizontal(|ui|{
      ui.label(format!("ID {} | {}",alarm.id,times));
      ui.label(if alarm.enabled{tr("Ativo","On")}else{tr("Inativo","Off")});
      if ui.add_enabled(can,egui::Button::new(if alarm.enabled{tr("Desativar","Disable")}else{tr("Ativar","Enable")})).clicked(){self.confirm=Some(Action::Alarm(alarm.id,AlarmEdit::Enabled(!alarm.enabled)));self.experimental=false;}
      if let [(h,m)]=alarm.times.as_slice() {
        if ui.add_enabled(can,egui::Button::new(tr("Editar horário","Edit time"))).clicked(){
          self.alarm_editor=Some((alarm.id,*h,*m));
        }
      }
     });
    }
   }else{ui.label(tr("A lista precisa ser lida integralmente antes de qualquer alteração.","The full list must be read before any change."));}
   ui.small(tr("Alteração de estado de alarmes existentes: experimental. Criação, exclusão e mudança de horários ainda não validadas.","Existing alarm state changes are experimental. Creation, deletion and time changes are not yet validated."));
   if let Some((id,mut hour,mut minute))=self.alarm_editor{
    let mut send=false;
    ui.horizontal_wrapped(|ui|{
     ui.label(tr("Novo horário", "New time"));
     ui.add(egui::DragValue::new(&mut hour).range(0..=23));
     ui.label(":");
     ui.add(egui::DragValue::new(&mut minute).range(0..=59));
     send=ui.add_enabled(can,egui::Button::new(tr("Enviar horário","Send time"))).clicked();
    });
    self.alarm_editor=Some((id,hour,minute));
    if send{self.alarm_editor=None;self.confirm=Some(Action::Alarm(id,AlarmEdit::Time(hour,minute)));}
   }
   ui.small(tr("Horários existentes podem ser alterados. Criar outro alarme ainda exige validar a atribuição de um novo slot.",
               "Existing alarm times can be edited. Creating another alarm still requires verified slot assignment."));

  });
  if let Some(action)=self.confirm{
   ui.separator();ui.group(|ui|{
    let (description,experimental)=match action{Action::Change(setting,v)=>(format!("{} → {}",label(setting.key()),Self::choice_label(setting,v)),!setting.confirmed(v)),Action::Alarm(id,AlarmEdit::Enabled(on))=>(format!("{} ID {} → {}",tr("Alarme","Alarm"),id,if on{tr("Ativo","On")}else{tr("Inativo","Off")}),true),Action::Alarm(id,AlarmEdit::Time(h,m))=>(format!("{} ID {id} → {h:02}:{m:02}",tr("Alarme","Alarm")),true),Action::FindWatch=>(tr("Localizar relógio","Find watch").into(),false),Action::Clock(_)=>(tr("Sincronizar hora","Sync clock").into(),false),Action::Read|Action::FirmwareCheck|Action::ReadHeart=>(String::new(),false)};
    ui.strong(description);
    ui.label(if experimental{tr("Experimental: formato conhecido no coletor antigo, sem comprovação física suficiente para esta operação/valor.","Experimental: legacy collector format, without sufficient physical evidence for this operation/value.")}else{tr("Há evidência histórica de ACK e releitura para esta operação/valor.","Historical ACK/readback evidence exists for this operation/value.")});
    if matches!(action,Action::Change(Setting::HeartMode|Setting::HeartRealtime|Setting::HeartMonitor,_)){ui.colored_label(Color32::YELLOW,tr("Altera a configuração de monitoramento, não é medição clínica. Não use para decisões médicas.","Changes the monitoring setting, not a clinical measurement. Do not use for medical decisions."));}
    if matches!(action,Action::Change(Setting::Energy,_)){ui.colored_label(Color32::YELLOW,tr("A economia de energia pode alterar o comportamento da conexão. Se a releitura falhar, confira o relógio antes de repetir.","Power saving may change connection behavior. If readback fails, check the watch before retrying."));}
    if matches!(action,Action::Change(Setting::Language,_)){ui.small(tr("A lista completa de idiomas ainda não foi interpretada. Apenas os códigos inglês/português do SDK são oferecidos.","The full language list has not been decoded. Only the SDK English/Portuguese codes are offered."));}
    ui.checkbox(&mut self.experimental,tr("Autorizo esta alteração específica no meu relógio.","I authorize this specific change on my watch."));
    ui.horizontal(|ui|{if ui.add_enabled(can&&self.experimental,egui::Button::new(tr("Aplicar e confirmar por releitura","Apply and verify by readback"))).clicked(){self.start_action(action)}if ui.button(tr("Cancelar","Cancel")).clicked(){self.confirm=None;self.experimental=false;}});
   });
  }
  ui.horizontal(|ui|{
   if ui.add_enabled(can,egui::Button::new(tr("Atualizar última amostra cardíaca","Refresh last heart-rate sample"))).clicked(){self.start_action(Action::ReadHeart);}
   if ui.add_enabled(can,egui::Button::new(tr("Localizar relógio","Find watch"))).clicked(){self.confirm=Some(Action::FindWatch);self.experimental=false;}
   if let Some(r)=self.fields.get("latest_bpm"){ui.label(display(r));}
  });
  ui.small(tr("A amostra cardíaca é a última informada pelo relógio, não uma medição iniciada neste momento. Não vai para o log público.","The heart-rate sample is the last one reported by the watch, not a measurement started now. It is not included in public logs."));
  ui.small(tr("Indicador Bluetooth, limites cardíacos e instalação de novos mostradores: leitura quando disponível; escrita ainda pendente. Uma configuração lida não prova que exista comando de escrita compatível.","Bluetooth indicator, heart-rate limits and installation of new watch faces: read where available; writes pending. A readable setting does not prove a compatible write command."));
 }
 fn advanced(&mut self,ui:&mut egui::Ui){
  let Some(device)=self.device.clone() else{return};
  ui.heading(tr("Avançado","Advanced"));
  ui.group(|ui|{
   ui.strong(tr("Firmware instalado","Installed firmware"));
   let state=if self.busy()&&self.action==Action::FirmwareCheck {DumpCheck::Checking} else {DumpCheck::from_fields(&self.fields)};
   ui.label(match state {
    DumpCheck::Checking=>tr("Verificando…","Checking…"),
    DumpCheck::Unavailable=>tr("Leitura da flash indisponível","Flash readback unavailable"),
    DumpCheck::Inconclusive=>tr("Verificação inconclusiva","Check inconclusive"),
    DumpCheck::Cancelled=>tr("Verificação cancelada","Check cancelled"),
    _=>tr("Leitura da flash ainda não verificada","Flash readback not yet checked"),
   });
   if ui.add_enabled(self.owned&&!self.busy()&&self.submission.is_none(),
    egui::Button::new(tr("Verificar leitura da memória","Check memory readback"))).clicked(){self.start_action(Action::FirmwareCheck);}
   ui.collapsing(tr("Detalhes técnicos","Technical details"),|ui|{
    ui.small(tr("A verificação inventaria a conexão. O resultado é salvo localmente em communication_logs/firmware_checks.",
                "The check inventories the connection. Its result is saved locally in communication_logs/firmware_checks."));
    egui::Grid::new("firmware_details").striped(true).show(ui,|ui|{
     for k in ["service_count","characteristic_count","readable_characteristics","firmware_export_check_status",
               "firmware_export_check_error","module_metadata","IMG_SBL","IMG_DSPSYSTEM","IMG_DSPAPP","IMG_DSPCONFIG",
               "IMG_MCUCONFIG","IMG_ANC","IMG_STACKPATCH","IMG_SYSPATCH"] {self.field_row(ui,k)}
    });
   });
  });
  ui.add_space(8.0);
  ui.group(|ui|{
   ui.strong(tr("Contribuir com suporte","Contribute device support"));
   if !self.full_read_ready{
    ui.small(tr("Faça uma leitura completa para preparar o relatório público.","Run a complete read to prepare the public report."));
    if ui.add_enabled(self.owned&&!self.busy()&&self.submission.is_none(),
      egui::Button::new(tr("Ler tudo","Read all"))).clicked(){self.start();}
   }
   ui.horizontal_wrapped(|ui|{
    if let Some(path)=&self.saved{
     if ui.button(tr("Abrir pasta","Open folder")).clicked(){open_zip(path);}
     if ui.button(tr("Copiar caminho","Copy path")).clicked(){ui.ctx().copy_text(path.join("communication.zip").display().to_string());}
    }
    if ui.add_enabled(self.full_read_ready&&self.saved.is_some()&&!self.busy()&&self.submission.is_none()
       &&self.submitted.is_none(),egui::Button::new(tr("Enviar ao GitHub","Send to GitHub"))).clicked(){self.share=true;}
   });
   if self.share&&self.full_read_ready {
    ui.small(tr("O GitHub receberá o relatório público revisável da leitura completa. A captura detalhada fica no PC.",
                "GitHub receives the reviewable public report from the complete read. The detailed capture stays on the PC."));
    if ui.button(tr("Confirmar publicação","Confirm publication")).clicked(){
     let(tx,rx)=mpsc::channel();self.submission=Some(rx);self.submission_error=None;self.share=false;
     live::submit_issue(device.clone(),self.fields.clone(),self.log.clone(),tx);
    }
    if ui.button(tr("Cancelar","Cancel")).clicked(){self.share=false;}
   }
   if let Some(e)=self.submission_error{
    ui.colored_label(Color32::YELLOW,result_label(e));
    if ui.button(tr("Copiar relatório público","Copy public report")).clicked(){
     ui.ctx().copy_text(live::issue_report(&device,&self.fields,&self.log));
    }
    ui.hyperlink_to(tr("Abrir formulário no GitHub","Open GitHub form"),live::issue_url(&device,&self.fields));
   }
   if let Some(url)=&self.submitted{ui.hyperlink_to(tr("Relatório publicado","Published report"),url);}
   if self.submission.is_some(){ui.spinner();}
   if self.full_read_ready{
    ui.collapsing(tr("Prévia do relatório público","Public report preview"),|ui|{
     ui.monospace(live::issue_report(&device,&self.fields,&self.log));
    });
   }
  });
  if ui.button(tr("Acervo de pacotes locais","Local package archive")).clicked(){self.library_open=true;}
 }
 fn watch_card(&mut self,ui:&mut egui::Ui){
  if let Some(d)=&self.device{
   self.reference_card.draw(ui,d,self.state,&self.fields);
   if self.sidebar_active {ui.small(tr("Endereço Bluetooth","Bluetooth address"));ui.monospace(&d.address);}
  }
  ui.add_enabled_ui(!self.busy(),|ui|{ui.checkbox(&mut self.owned,tr("Meu relógio","My watch"));});
  ui.horizontal_wrapped(|ui|{
   if ui.add_enabled(self.owned&&!self.busy()&&self.submission.is_none(),egui::Button::new(tr("Ler tudo","Read all"))).clicked(){self.start();}
   if self.busy()&&ui.button(tr("Parar leitura","Stop read")).clicked(){self.cancel.store(true,Ordering::Relaxed);}
  });
  if let Some(n)=self.notice{ui.small(result_label(n));}
 }
 fn log_panel(&mut self,ui:&mut egui::Ui){
  ui.heading(tr("Log de comunicação","Communication log"));
  let (requests,valid,changes,unknown)=live::summary(&self.log);
  ui.horizontal_wrapped(|ui|{ui.label(format!("{}: {requests}",tr("Consultas enviadas","Read requests")));ui.label(format!("{}: {valid}",tr("Respostas validadas","Validated results")));ui.label(format!("{}: {changes}",tr("Alterações confirmadas","Confirmed changes")));ui.label(format!("{}: {unknown}",tr("Eventos não resolvidos","Unresolved events")));});
  ui.small(tr("Uma resposta validada indica que o formato pôde ser interpretado. Não garante suporte a escrita ou dump de firmware.","A validated reply means its format was interpreted. It does not guarantee write or firmware-dump support."));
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
  self.poll_hello(ctx);
  if self.submission.is_some(){ctx.request_repaint_after(Duration::from_millis(150));if ctx.input(|i|i.viewport().close_requested()){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);}}
  if self.busy(){ctx.request_repaint_after(Duration::from_millis(100));if ctx.input(|i|i.viewport().close_requested()){ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);self.cancel.store(true,Ordering::Relaxed);}}
  egui::TopBottomPanel::top("navigation").show(ctx,|ui|{ui.horizontal(|ui|{
   ui.heading("Haylou Studio Universal");
   if ui.button("Hello App").clicked() {
    let opened=(||->std::io::Result<()>{
     if self.hello.is_none(){self.hello=Some(hello_app::Server::start(ctx.clone())?);}
     self.hello.as_ref().expect("local server started").show()
    })();
    self.notice=opened.err().map(|_|"hello_open_failed");
   }
   if self.notice==Some("hello_open_failed"){ui.label(result_label("hello_open_failed"));}
   ui.toggle_value(&mut self.library_open,tr("Acervo OTA","OTA archive"));
   if ui.selectable_label(!i18n::english(),"Português (BR)").clicked(){i18n::set_english(false)}
   if ui.selectable_label(i18n::english(),"English").clicked(){i18n::set_english(true)}
   if ui.add_enabled(!self.busy()&&self.submission.is_none(),egui::Button::new(tr("Dispositivos","Devices"))).clicked(){self.device=None;self.catalog_rx=None;self.catalog=None;self.fields.clear();self.alarms=None;self.drafts.clear();self.confirm=None;self.log.clear();self.state=State::Idle;self.saved=None;self.notice=None;}
  });});
  if !self.library_open&&self.device.is_some(){
   egui::TopBottomPanel::bottom("dock").show(ctx,|ui|{
    ui.add_space(7.0);
    ui.columns(4, |columns|{
     for (column,(tab,caption)) in columns.iter_mut().zip([
      (Tab::Info,tr("Relógio","Watch")),(Tab::Controls,tr("Controles","Controls")),
      (Tab::Log,tr("Comunicação","Communication")),(Tab::Advanced,tr("Avançado","Advanced")),
     ]){
      if column.add_sized([column.available_width(),35.0],egui::Button::new(caption).selected(self.tab==tab)).clicked(){self.tab=tab;}
     }
    });
    ui.add_space(7.0);
   });
  }
  if self.sidebar_active&&!self.library_open&&self.device.is_some(){
   let width=(ctx.screen_rect().width()*0.27).clamp(200.0,290.0);
   egui::SidePanel::left("paired_watch").exact_width(width).show(ctx,|ui|{
    egui::ScrollArea::vertical().id_salt("watch_left").show(ui,|ui|self.watch_card(ui));
   });
  }
  egui::CentralPanel::default().show(ctx,|ui|{
   if self.library_open { egui::ScrollArea::vertical().show(ui, |ui| self.library.show(ui)); return; }
   if self.device.is_none(){egui::ScrollArea::vertical().show(ui,|ui|{if let Some(d)=self.scanner.draw(ui){self.select(d)}});return}
   egui::ScrollArea::vertical().show(ui,|ui|{
    if !self.sidebar_active{self.watch_card(ui);ui.separator();}
    match self.tab{Tab::Info=>self.info(ui),Tab::Controls=>self.controls(ui),Tab::Log=>self.log_panel(ui),Tab::Advanced=>self.advanced(ui)}
   });
  });
 }
}
fn open_zip(p:&std::path::Path){
 #[cfg(windows)]{let zip=p.join("communication.zip");if zip.is_file(){let _=std::process::Command::new("explorer.exe").arg(format!("/select,{}",zip.display())).spawn();}}
}
fn studio_theme(ctx:&egui::Context){
 let mut v=egui::Visuals::dark();
 v.panel_fill=Color32::from_rgb(9,10,11);
 v.window_fill=Color32::from_rgb(26,28,32);
 v.widgets.inactive.bg_fill=Color32::from_rgb(36,39,46);
 v.widgets.hovered.bg_fill=Color32::from_rgb(52,56,64);
 v.selection.bg_fill=Color32::from_rgb(35,55,83);
 v.selection.stroke.color=Color32::from_rgb(158,200,255);
 v.override_text_color=Some(Color32::from_rgb(245,246,248));
 v.hyperlink_color=Color32::from_rgb(158,200,255);
 ctx.set_visuals(v);
}
fn main()->eframe::Result{
 i18n::init();
 let args:Vec<String>=std::env::args().collect();
 if args.len()==2&&args[1]=="--hello-app" {
  if let Err(error)=hello_app::open(){eprintln!("{error}");std::process::exit(1);}
  return Ok(())
 }
 if args.len()==4&&args[1]=="--ota-extract"{let result=std::fs::read(&args[2]).map_err(|_|"ota_read_failed").and_then(|b|ota_package::extract(&b,std::path::Path::new(&args[3])));match result{Ok(p)=>println!("OFFICIAL_OTA_EXTRACT_OK {}",p.display()),Err(_)=>std::process::exit(1)}return Ok(())}
 if args.len()==3&&args[1]=="--ota-inspect" {
  match ota_library::inspect(std::path::Path::new(&args[2])) {
   Ok(result)=>println!("{}",serde_json::to_string_pretty(&result).expect("serializable inspection")),
   Err(code)=>{eprintln!("{code}");std::process::exit(1);}
  }
  return Ok(())
 }
 if args.len()==3&&args[1]=="--ota-audit"{if !ota_package::offline_audit(std::path::Path::new(&args[2])){std::process::exit(1)}println!("OFFICIAL_OTA_AUDIT_OK: exact ZIP and BIN hashes");return Ok(())}

 if std::env::args().any(|x|x=="--self-test"){if !live::selfcheck(){std::process::exit(1)}println!("LIVE_SELFTEST_OK: fixed GET and setting allowlists, catalog history; no hardware accessed");return Ok(())}
 let opts=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1100.0,780.0]).with_min_inner_size([800.0,540.0]),..Default::default()};
 let open_local=args.len()==2&&args[1]=="--hello-studio";
 eframe::run_native(concat!("Haylou Studio Universal ",env!("CARGO_PKG_VERSION")),opts,Box::new(move |cc|{
  studio_theme(&cc.egui_ctx);
  let mut app=App::new();
  if open_local{
   match hello_app::Server::start(cc.egui_ctx.clone()).and_then(|server|{server.show()?;Ok(server)}){
    Ok(server)=>app.hello=Some(server),
    Err(_)=>app.notice=Some("hello_open_failed"),
   }
  }
  Ok(Box::new(app))
 }))
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn initial_fields_are_empty(){let a=App::new();assert!(a.fields.is_empty()&&a.device.is_none()&&a.log.is_empty());assert_eq!(a.state,State::Idle);}
 #[test]fn select_resets_previous_state(){let mut a=App::new();a.fields.insert("battery",Reading::Percent(99));a.select(Found{label:"Haylou Solar".into(),model:"Solar (LS05)".into(),support:Support::Offline,address:"02:00:00:00:00:16".into(),link:None,seen_in_scan:false});assert!(a.fields.is_empty());assert!(!a.owned);assert_eq!(a.state,State::Idle);}
 #[test]fn display_real_values(){assert_eq!(display(&Reading::Percent(73)),"73%");assert_eq!(display(&Reading::Seconds(5)),"5 s");}
}
