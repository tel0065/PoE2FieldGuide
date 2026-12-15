#![cfg_attr(not(debug_assertions), windows_subsystem="windows")]
mod store;mod pob;mod log;mod discovery;
mod history;mod history_files;mod revisions;
use store::{R,err,Character,Record};use std::io::Read;use std::{path::PathBuf,sync::{Mutex,Arc,mpsc::{self,Sender}},thread::{self,JoinHandle},time::Duration};use serde::Serialize;use tauri::{Manager,State};use tauri_plugin_dialog::DialogExt;
#[derive(Clone,Serialize)]struct Monitor{state:String,profile:Option<String>,resets:u64,inserted:u64,error:Option<String>}
struct Worker{stop:Sender<()>,join:Option<JoinHandle<()>>,status:Arc<Mutex<Monitor>>}
impl Drop for Worker{fn drop(&mut self){let _=self.stop.send(());if let Some(h)=self.join.take(){let _=h.join();}}}
#[derive(Default)]struct Runtime{selected:Mutex<Option<PathBuf>>,worker:Mutex<Option<Worker>>,review:Mutex<Option<Review>>,history_review:Mutex<Option<(Vec<u8>,String)>>}
#[derive(Clone,Serialize)]struct Review{profile_id:String,revision:u64,planner:pob::Planner,reference_only:bool}
fn database_path(app:&tauri::AppHandle)->R<PathBuf>{let p=app.path().app_data_dir().map_err(err)?;std::fs::create_dir_all(&p).map_err(err)?;Ok(p.join("profiles-stage4.sqlite3"))}
fn db(app:&tauri::AppHandle)->R<rusqlite::Connection>{store::open(&database_path(app)?)}
#[tauri::command]fn list_profiles(app:tauri::AppHandle)->R<Vec<Record>>{store::list(&db(&app)?)}
#[tauri::command]fn create_profile(app:tauri::AppHandle,mut character:Character)->R<Record>{character.planner=None;store::create(&mut db(&app)?,character,"manual")}
#[tauri::command]fn save_character(app:tauri::AppHandle,id:String,revision:u64,character:Character)->R<Record>{store::update_manual(&mut db(&app)?,&id,revision,character)}
#[tauri::command]fn export_profile(app:tauri::AppHandle,id:String)->R<String>{store::export(&db(&app)?,&id)}
#[tauri::command]fn import_profile_copy(app:tauri::AppHandle,backup:String)->R<Record>{store::restore_copy(&mut db(&app)?,&backup)}
#[tauri::command]async fn export_history_file(app:tauri::AppHandle,id:String)->R<Option<String>>{
 let raw=history::export(&mut db(&app)?,&id)?;
 let picked=app.dialog().file().add_filter("Field Manual history",&["json"]).set_file_name(format!("character-{}-history.json",&id[..8])).blocking_save_file();
 let Some(p)=picked else{return Ok(None)};
 let path=p.into_path().map_err(err)?;history_files::save_new(&path,&raw)?;Ok(Some(path.to_string_lossy().into_owned()))
}
#[tauri::command]async fn browse_history_file(app:tauri::AppHandle,state:State<'_,Runtime>)->R<Option<history::Summary>>{
 *state.history_review.lock().map_err(err)?=None;
 let picked=app.dialog().file().add_filter("Field Manual history",&["json"]).blocking_pick_file();
 let Some(p)=picked else{return Ok(None)};
 let raw=history_files::read_archive(&p.into_path().map_err(err)?)?;
 let summary=history::inspect(&raw)?;
 *state.history_review.lock().map_err(err)?=Some((raw,summary.checksum.clone()));
 Ok(Some(summary))
}
#[tauri::command]fn cancel_history_review(state:State<Runtime>)->R<()>{*state.history_review.lock().map_err(err)?=None;Ok(())}
#[tauri::command]fn import_history_copy(app:tauri::AppHandle,state:State<Runtime>,checksum:String)->R<Record>{
 let (raw,expected)=state.history_review.lock().map_err(err)?.take().ok_or("Browse and review a history file first")?;
 if expected!=checksum{return Err("History review changed; browse again".into())}
 history::restore_copy(&mut db(&app)?,&raw,&checksum)
}
#[tauri::command]fn list_revisions(app:tauri::AppHandle,id:String,before:Option<u64>)->R<revisions::Page>{revisions::page(&mut db(&app)?,&id,before)}
#[tauri::command]fn preview_revision(app:tauri::AppHandle,id:String,revision:u64,target:u64)->R<revisions::Preview>{revisions::preview(&mut db(&app)?,&id,revision,target)}
#[tauri::command]fn restore_revision(app:tauri::AppHandle,id:String,revision:u64,target:u64)->R<Record>{store::rollback(&mut db(&app)?,&id,revision,target)}
#[tauri::command]fn review_pob(app:tauri::AppHandle,state:State<Runtime>,id:String,input:String)->R<Review>{let rec=store::get(&db(&app)?,&id)?;let mut review=state.review.lock().map_err(err)?;*review=None;let planner=pob::parse(&input)?;let reference_only=planner.digest==pob::KNOWN_GUIDE;let r=Review{profile_id:id,revision:rec.revision,planner,reference_only};*review=Some(r.clone());Ok(r)}
#[tauri::command]async fn browse_pob(app:tauri::AppHandle,state:State<'_,Runtime>,id:String)->R<Option<Review>>{let picked=app.dialog().file().add_filter("PoB XML or share code",&["xml","txt"]).blocking_pick_file();let Some(p)=picked else{return Ok(None)};let p=p.into_path().map_err(err)?;let mut input=String::new();std::fs::File::open(p).map_err(err)?.take(4_000_001).read_to_string(&mut input).map_err(err)?;if input.len()>4_000_000{return Err("Planner file exceeds limit".into())}review_pob(app,state,id,input).map(Some)}
#[tauri::command]fn apply_pob(app:tauri::AppHandle,state:State<Runtime>,id:String,revision:u64,digest:String,level:bool,class_name:bool,planner:bool)->R<Record>{let mut review=state.review.lock().map_err(err)?;let r=review.as_ref().ok_or("Create an import review first")?;if r.profile_id!=id||r.revision!=revision||r.planner.digest!=digest{return Err("Review stale or belongs to another profile".into())}let out=store::apply_planner(&mut db(&app)?,&id,revision,r.planner.clone(),level,class_name,planner)?;*review=None;Ok(out)}
#[tauri::command]fn pending_events(app:tauri::AppHandle,id:String)->R<Vec<log::Event>>{store::pending(&db(&app)?,&id)}
#[tauri::command]fn decide_event(app:tauri::AppHandle,id:String,revision:u64,event_id:String,apply:bool)->R<Record>{store::decide(&mut db(&app)?,&id,revision,&event_id,apply)}
#[tauri::command]fn discover_logs()->Vec<String>{discovery::candidates().iter().map(|p|p.to_string_lossy().into_owned()).collect()}
#[tauri::command]async fn browse_log(app:tauri::AppHandle,state:State<'_,Runtime>)->R<Option<String>>{let picked=app.dialog().file().add_filter("Game log",&["txt"]).blocking_pick_file();if let Some(p)=picked{let p=discovery::validate(&p.into_path().map_err(err)?)?;let mut w=state.worker.lock().map_err(err)?;*w=None;*state.selected.lock().map_err(err)?=Some(p.clone());Ok(Some(p.to_string_lossy().into_owned()))}else{Ok(None)}}
#[tauri::command]fn select_detected_log(path:String,state:State<Runtime>)->R<String>{let p=discovery::validate(&PathBuf::from(path))?;if !discovery::candidates().contains(&p){return Err("Use Browse for other locations".into())}let mut w=state.worker.lock().map_err(err)?;*w=None;*state.selected.lock().map_err(err)?=Some(p.clone());Ok(p.to_string_lossy().into_owned())}
#[tauri::command]fn start_monitor(app:tauri::AppHandle,state:State<Runtime>,id:String,historical:bool)->R<()>{let mut w=state.worker.lock().map_err(err)?;if w.is_some(){return Err("Stop current monitor first".into())}let path=state.selected.lock().map_err(err)?.clone().ok_or("Select a log")?;let path=discovery::validate(&path)?;let dbpath=database_path(&app)?;let conn=store::open(&dbpath)?;store::get(&conn,&id)?;drop(conn);let mut tail=log::Tail::start(&path,historical).map_err(err)?;let status=Arc::new(Mutex::new(Monitor{state:"starting".into(),profile:Some(id.clone()),resets:0,inserted:0,error:None}));let s=status.clone();let(tx,rx)=mpsc::channel();let join=thread::spawn(move||{let c=match store::open(&dbpath){Ok(c)=>c,Err(_)=>{if let Ok(mut v)=s.lock(){v.state="error".into();v.error=Some("Database unavailable".into());}return;}};let mut pending=Vec::new();loop{if pending.is_empty(){match tail.tick(){Ok((events,reset))=>{pending=events;if let Ok(mut v)=s.lock(){v.state="monitoring".into();v.error=None;if reset{v.resets+=1;}}},Err(e)=>{if let Ok(mut v)=s.lock(){v.state="unavailable".into();v.error=Some(format!("{:?}",e.kind()));}}}}let mut consumed=0;for event in &pending{match store::observe(&c,&id,event){Ok(inserted)=>{consumed+=1;if let Ok(mut v)=s.lock(){v.state="monitoring".into();v.error=None;v.inserted+=if inserted{1}else{0};}},Err(_)=>{if let Ok(mut v)=s.lock(){v.state="review_required".into();v.error=Some("Observation save blocked; stop/recover before continuing".into());}break;}}}pending.drain(..consumed);match rx.recv_timeout(Duration::from_millis(250)){Err(mpsc::RecvTimeoutError::Timeout)=>{},_=>break}}});*w=Some(Worker{stop:tx,join:Some(join),status});Ok(())}
#[tauri::command]fn stop_monitor(state:State<Runtime>)->R<()>{*state.worker.lock().map_err(err)?=None;Ok(())}
#[tauri::command]fn monitor_status(state:State<Runtime>)->R<Monitor>{let w=state.worker.lock().map_err(err)?;match w.as_ref(){Some(w)=>Ok(w.status.lock().map_err(err)?.clone()),None=>Ok(Monitor{state:"stopped".into(),profile:None,resets:0,inserted:0,error:None})}}
fn main(){tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app,_,_|{if let Some(w)=app.get_webview_window("main"){let _=w.unminimize();let _=w.set_focus();}})).plugin(tauri_plugin_dialog::init()).manage(Runtime::default()).invoke_handler(tauri::generate_handler![list_profiles,create_profile,save_character,export_profile,import_profile_copy,export_history_file,browse_history_file,cancel_history_review,import_history_copy,list_revisions,preview_revision,restore_revision,review_pob,browse_pob,apply_pob,pending_events,decide_event,discover_logs,browse_log,select_detected_log,start_monitor,stop_monitor,monitor_status]).build(tauri::generate_context!()).expect("stage4 development harness").run(|app,event|{if let tauri::RunEvent::Exit=event{let state=app.state::<Runtime>();if let Ok(mut w)=state.worker.lock(){*w=None;};}});}

#[cfg(test)] mod native_tests;
