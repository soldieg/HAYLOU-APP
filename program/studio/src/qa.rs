//! Automated captures of this application's own rendered viewport only.
use super::{App,Tab,Mode,Kind,Sensor,Profile,Button,egui,Instant,Duration,PathBuf};
use std::io;
pub struct Capture{dir:PathBuf,stage:usize,requested:bool,since:Instant}
const NAMES:[&str;22]=["01-control.png","02-screen.png","03-protocol.png","04-events.png","05-snapshots.png","06-replay.png","07-inventory.png","08-physical-idle.png","09-wrist-interactive.png","10-aod-ambient.png","11-b45-config.png","12-ftl-lab.png","13-transition-1-0-flag1.png","14-transition-2-0.png","15-transition-no-write.png","16-callback-blocked.png","17-callback-reachable.png","18-callback-before.png","19-power-suspend.png","20-power-blocked.png","21-power-restore.png","22-power-lab-h012.png"];
fn error(s:String)->io::Error{io::Error::other(s)}
pub fn setup(app:&mut App,dir:PathBuf)->Result<(),Box<dyn std::error::Error+Send+Sync>>{
 std::fs::create_dir(&dir)?;
 app.c.profile(Profile::Economy).map_err(error)?;
 app.c.connect().map_err(error)?;app.c.access(300,true).map_err(error)?;
 app.c.draft.brightness=60;app.c.draft.display_secs=10;app.c.apply(None).map_err(error)?;
 app.c.display(true).map_err(error)?;app.c.press(Button::Crown).map_err(error)?;
 app.c.enable_sensor(true).map_err(error)?;app.sensor=true;app.c.sample(Sensor::Steps(42)).map_err(error)?;
 app.c.notify("Synthetic QA notification").map_err(error)?;app.c.alarm(90).map_err(error)?;
 app.c.query(Kind::Brightness).map_err(error)?;
 app.c.note("QA: synthetic scenario, no hardware connected");
 app.qa=Some(Capture{dir,stage:0,requested:false,since:Instant::now()});Ok(())
}
fn next(app:&mut App,stage:usize)->Result<(),String>{
 match stage{
  1=>{app.tab=Tab::Screen;app.c.screen_preset(super::ScreenProfile::Economy)?;app.c.apply(None)?;app.c.screen_preset(super::ScreenProfile::Normal)?;app.c.note("QA: economia confirmada; normal apenas no rascunho");}
  2=>{app.tab=Tab::Protocol;app.query=Kind::Brightness;app.c.query_screen(super::ScreenGet::Raise)?;}
  3=>app.tab=Tab::Events,
  4=>{app.c.finish_access()?;app.c.disconnect()?;app.tab=Tab::Storage;app.c.note("QA: disconnected and ready for a new synthetic snapshot");}
  5=>{app.c.switch(Mode::Replay);let path=app.root.join("H002_H003_RESULTS").join("H003_REPLAY_PRIVATE.json");app.c.load_history(&path)?;app.c.note("QA: historical coverage only; no raw records displayed");}
  6=>{app.replay_inventory=true;app.inventory.load()?;}, 7=>{app.enter_physical();},
 8=>{app.physical_mode=false;app.c.switch(Mode::Virtual);app.c.connect()?;app.c.access(60,true)?;app.c.screen_preset(super::ScreenProfile::Normal)?;app.c.set_draft_flag(24,true)?;app.c.draft.display_secs=15;app.c.apply(None)?;app.c.disconnect()?;app.c.display(true)?;app.c.wrist_raise()?;app.tab=Tab::Screen;app.c.note("QA: movimento sintetico, sem conexao");},
 9=>{app.c.advance(5)?;app.c.note("QA: pulso expirou em 5s, timeout normal 15s; AOD sintetico");},
 10=>{app.tab=Tab::Lab;app.c.note("QA: referencia B45 separada do estado virtual");},
 11=>{app.lab.example_ftl()?;app.c.note("QA: cenario FTL simbolico, sem hardware");},
 12=>{app.lab.example_transition(1,0,true)?;app.c.note("QA: REV78/79 offline");},
 13=>{app.lab.example_transition(2,0,false)?;},
 14=>{app.lab.example_transition(4,1,true)?;},
 15=>{app.lab.example_callback(2,0,false,[0,8])?;app.c.note("QA: REV81 mock, sem hardware");},
 16=>{app.lab.example_callback(2,0,false,[24,8])?;},
 17=>{app.lab.example_callback(4,0,false,[56,0])?;},
 18=>{app.lab.example_energy(0,2,false,[0,0])?;app.c.note("QA: REV80 simbolico, sem hardware");},
 19=>{app.lab.example_energy(2,0,false,[0,8])?;},
 20=>{app.lab.example_energy(2,0,false,[16,8])?;},
  21=>{app.tab=Tab::Power;app.power.run();app.c.note("QA: seis perfis sinteticos do H012");}, _=>{}
 }Ok(())
}
pub fn update(app:&mut App,ctx:&egui::Context){
 let Some(mut qa)=app.qa.take()else{return;};
 if qa.since.elapsed()>Duration::from_secs(15){eprintln!("QA_CAPTURE_TIMEOUT at {}",qa.stage);std::process::exit(1);}
 let shot=ctx.input(|i|i.events.iter().find_map(|e|match e{egui::Event::Screenshot{image,..}=>Some(image.clone()),_=>None}));
 if qa.requested {
  if let Some(img)=shot{
   let bytes:Vec<u8>=img.pixels.iter().flat_map(|p|p.to_array()).collect();
   let path=qa.dir.join(NAMES[qa.stage]);
   if let Err(e)=image::save_buffer(&path,&bytes,img.size[0]as u32,img.size[1]as u32,image::ColorType::Rgba8){eprintln!("QA_CAPTURE_ERROR {e}");std::process::exit(1);}
   println!("QA_CAPTURE {} {}x{}",NAMES[qa.stage],img.size[0],img.size[1]);
   qa.stage+=1;
   if qa.stage==NAMES.len(){println!("QA_CAPTURE_COMPLETE");ctx.send_viewport_cmd(egui::ViewportCommand::Close);return;}
   if let Err(e)=next(app,qa.stage){eprintln!("QA_SCENARIO_ERROR {e}");std::process::exit(1);}
   qa.requested=false;qa.since=Instant::now();
  }
 }else if qa.since.elapsed()>=Duration::from_millis(450){
  ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));qa.requested=true;
 }
 app.qa=Some(qa);ctx.request_repaint_after(Duration::from_millis(100));
}
