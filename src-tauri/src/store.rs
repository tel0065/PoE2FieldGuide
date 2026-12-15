use rusqlite::{Connection,params,OptionalExtension,TransactionBehavior};
use serde::{Serialize,Deserialize};
use std::{path::Path,collections::BTreeMap};
use crate::pob::Planner;
pub type R<T> = Result<T,String>;
pub fn err(e:impl std::fmt::Display)->String{e.to_string()}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Character {pub name:String,pub league:Option<String>,pub class_name:Option<String>,pub level:Option<u8>,pub reference:Option<String>,pub rewards:BTreeMap<String,String>,pub inventory:BTreeMap<String,u32>,pub notes:String,pub planner:Option<Planner>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {pub id:String,pub revision:u64,pub state:Character,pub updated_at:String}
#[derive(Serialize,Deserialize)] #[serde(deny_unknown_fields)]
pub struct Backup{pub format:u32,pub state:Character}
fn safe(s:&str,max:usize)->bool{!s.trim().is_empty()&&s.chars().count()<=max&&!s.chars().any(char::is_control)}
pub fn validate(s:&Character)->R<()> {
 if !safe(&s.name,64)||s.league.as_ref().is_some_and(|v|!safe(v,100))||s.class_name.as_ref().is_some_and(|v|!safe(v,100))||s.level.is_some_and(|v| !(1..=100).contains(&v))||s.reference.as_ref().is_some_and(|v|!safe(v,128))||s.notes.len()>32768||s.rewards.len()>2048||s.inventory.len()>2048 {return Err("Invalid character data".into())}
 for(k,v)in &s.rewards{if !safe(k,128)||!["unknown","unclaimed","held","applied","in_progress","unavailable"].contains(&v.as_str()){return Err("Invalid reward observation".into())}}
 for(k,v)in &s.inventory{if !safe(k,128)||*v>1_000_000{return Err("Invalid inventory".into())}}
 if let Some(p)=&s.planner{p.validate()?;if p.digest==crate::pob::KNOWN_GUIDE{return Err("Known guide fixture cannot be persisted as character planner".into())}} Ok(())
}
// The initial schema is preserved verbatim for legacy database tests.
// All migrations run within one immediate transaction.
pub fn open(path:&Path)->R<Connection>{
 let mut c=Connection::open(path).map_err(err)?;
 c.busy_timeout(std::time::Duration::from_secs(3)).map_err(err)?;
 c.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;").map_err(err)?;
 let version:i64=c.query_row("PRAGMA user_version",[],|r|r.get(0)).map_err(err)?;
 if version==2{return Ok(c)}
 if !(0..=1).contains(&version){return Err("Unsupported database version; migration not automatic".into())}
 let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
 let mut version:i64=t.query_row("PRAGMA user_version",[],|r|r.get(0)).map_err(err)?;
 if version==0{
  let tables:i64=t.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",[],|r|r.get(0)).map_err(err)?;
  if tables!=0{return Err("Unversioned database; explicit migration required".into())}
  t.execute_batch(include_str!("schema.sql")).map_err(err)?;
  version=1;
 }
 if version==1{migrate_v2(&t)?;}else if version!=2{return Err("Unsupported database version".into())}
 t.commit().map_err(err)?;
 Ok(c)
}

// Content key hashes the complete serialized planner, not only its source digest.
// This also deduplicates planners shared by multiple character profiles.
fn split_state(c:&Connection,s:&Character)->R<(String,Option<String>)>{
 encode(s)?; // Preserve the existing complete snapshot size and validation limits.
 let mut core=s.clone();
 let Some(planner)=core.planner.take() else{return Ok((encode(&core)?,None))};
 let payload=serde_json::to_string(&planner).map_err(err)?;
 let key=crate::pob::digest(payload.as_bytes());
 c.execute("INSERT INTO planner_snapshots(key,payload) VALUES(?1,?2) ON CONFLICT(key) DO NOTHING",params![key,payload]).map_err(err)?;
 let existing:String=c.query_row("SELECT payload FROM planner_snapshots WHERE key=?1",[&key],|r|r.get(0)).map_err(err)?;
 if existing!=payload{return Err("Planner content key conflict".into())}
 Ok((encode(&core)?,Some(key)))
}
pub(crate) fn join_state(c:&Connection,raw:&str,key:Option<String>)->R<Character>{
 let mut s:Character=serde_json::from_str(raw).map_err(err)?;
 if s.planner.is_some(){return Err("Unexpected inline planner in version 2 state".into())}
 if let Some(key)=key{
  let payload:String=c.query_row("SELECT payload FROM planner_snapshots WHERE key=?1",[&key],|r|r.get(0)).map_err(err)?;
  if crate::pob::digest(payload.as_bytes())!=key{return Err("Stored planner checksum mismatch".into())}
  s.planner=Some(serde_json::from_str(&payload).map_err(err)?);
 }
 validate(&s)?;
 Ok(s)
}
fn migrate_v2(c:&Connection)->R<()>{
 c.execute_batch(include_str!("migration_v2.sql")).map_err(err)?;
 // Page by primary key, not a mutable cursor or an unbounded memory buffer.
 let mut last=String::new();
 loop{
  let row:Option<(String,String)>=c.query_row("SELECT id,state FROM profiles WHERE id>?1 ORDER BY id LIMIT 1",[&last],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(err)?;
  let Some((id,raw))=row else{break};
  let s:Character=serde_json::from_str(&raw).map_err(err)?;
  let (core,key)=split_state(c,&s)?;
  c.execute("UPDATE profiles SET state=?1,planner_key=?2 WHERE id=?3",params![core,key,id]).map_err(err)?;
  last=id;
 }
 let mut last_id=String::new();let mut last_revision=0u64;
 loop{
  let row:Option<(String,u64,String)>=c.query_row("SELECT profile_id,revision,state FROM revisions WHERE (profile_id,revision)>(?1,?2) ORDER BY profile_id,revision LIMIT 1",params![last_id,last_revision],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().map_err(err)?;
  let Some((id,revision,raw))=row else{break};
  let s:Character=serde_json::from_str(&raw).map_err(err)?;
  let (core,key)=split_state(c,&s)?;
  c.execute("UPDATE revisions SET state=?1,planner_key=?2 WHERE profile_id=?3 AND revision=?4",params![core,key,id,revision]).map_err(err)?;
  last_id=id;last_revision=revision;
 }
 // Verify each current profile still exactly matches its latest stored revision.
 let inconsistent:i64=c.query_row("SELECT count(*) FROM profiles p LEFT JOIN revisions r ON p.id=r.profile_id AND p.revision=r.revision WHERE r.profile_id IS NULL OR p.state<>r.state OR p.planner_key IS NOT r.planner_key OR p.revision<>(SELECT max(revision) FROM revisions WHERE profile_id=p.id)",[],|r|r.get(0)).map_err(err)?;
 if inconsistent!=0{return Err("Current profile and revision history disagree; migration rolled back".into())}
 let fk_error:Option<String>=c.query_row("PRAGMA foreign_key_check",[],|r|r.get(0)).optional().map_err(err)?;
 if fk_error.is_some(){return Err("Foreign key violation; migration rolled back".into())}
 c.execute_batch("PRAGMA user_version=2;").map_err(err)?;
 Ok(())
}
fn now(c:&Connection)->R<String>{c.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')",[],|r|r.get(0)).map_err(err)}
pub fn get(c:&Connection,id:&str)->R<Record>{let (revision,raw,updated_at,key):(u64,String,String,Option<String>)=c.query_row("SELECT revision,state,updated_at,planner_key FROM profiles WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional().map_err(err)?.ok_or("Profile not found")?;let state=join_state(c,&raw,key)?;Ok(Record{id:id.into(),revision,state,updated_at})}
pub fn list(c:&Connection)->R<Vec<Record>>{let mut q=c.prepare("SELECT id FROM profiles ORDER BY updated_at DESC,id LIMIT 501").map_err(err)?;let ids=q.query_map([],|r|r.get::<_,String>(0)).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;if ids.len()>500{return Err("Profile limit exceeded".into())}ids.iter().map(|id|get(c,id)).collect()}
fn encode(s:&Character)->R<String>{validate(s)?;let raw=serde_json::to_string(s).map_err(err)?;if raw.len()>2_000_000{return Err("Profile exceeds size limit".into())}Ok(raw)}
pub fn create(c:&mut Connection,s:Character,source:&str)->R<Record>{let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;let (raw,key)=split_state(&t,&s)?;let count:i64=t.query_row("SELECT count(*) FROM profiles",[],|r|r.get(0)).map_err(err)?;if count>=500{return Err("Profile limit reached".into())}let id:String=t.query_row("SELECT lower(hex(randomblob(16)))",[],|r|r.get(0)).map_err(err)?;let ts=now(&t)?;t.execute("INSERT INTO profiles(id,revision,state,updated_at,planner_key) VALUES(?1,1,?2,?3,?4)",params![id,raw,ts,key]).map_err(err)?;t.execute("INSERT INTO revisions(profile_id,revision,state,source,evidence,observed_at,planner_key) VALUES(?1,1,?2,?3,'explicit create',?4,?5)",params![id,raw,source,ts,key]).map_err(err)?;t.commit().map_err(err)?;get(c,&id)}
fn write(c:&Connection,id:&str,rev:u64,s:&Character,source:&str,evidence:&str)->R<()> {let (raw,key)=split_state(c,s)?;let ts=now(c)?;let next=rev.checked_add(1).ok_or("Revision overflow")?;if c.execute("UPDATE profiles SET revision=?1,state=?2,updated_at=?3,planner_key=?6 WHERE id=?4 AND revision=?5",params![next,raw,ts,id,rev,key]).map_err(err)?!=1{return Err("Stale revision; reload and review".into())}c.execute("INSERT INTO revisions(profile_id,revision,state,source,evidence,observed_at,planner_key) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![id,next,raw,source,evidence,ts,key]).map_err(err)?;Ok(())}
pub fn update_manual(c:&mut Connection,id:&str,rev:u64,mut s:Character)->R<Record>{let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;let old=get(&t,id)?;if old.revision!=rev{return Err("Stale revision; reload and review".into())}s.planner=old.state.planner.clone();if s==old.state{t.commit().map_err(err)?;return Ok(old)}write(&t,id,rev,&s,"manual","explicit manual save")?;t.commit().map_err(err)?;get(c,id)}
pub fn apply_planner(c:&mut Connection,id:&str,rev:u64,p:Planner,accept_level:bool,accept_class:bool,accept_planner:bool)->R<Record>{if p.digest==crate::pob::KNOWN_GUIDE{return Err("Known guide fixture is preview only; import your actual character instead".into())}if !(accept_level||accept_class||accept_planner){return Err("Select changes to apply".into())}p.validate()?;let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;let old=get(&t,id)?;if old.revision!=rev{return Err("Stale revision; reload and review".into())}let mut s=old.state.clone();if accept_level{s.level=p.level.ok_or("Imported level unknown").map(Some)?;}if accept_class{s.class_name=Some(p.class_name.clone().ok_or("Imported class unknown")?);}let digest=p.digest.clone();if accept_planner{s.planner=Some(p);}if s==old.state{t.commit().map_err(err)?;return Ok(old)}write(&t,id,rev,&s,"pob",&digest)?;t.commit().map_err(err)?;get(c,id)}
pub fn rollback(c:&mut Connection,id:&str,rev:u64,target:u64)->R<Record>{let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;let (raw,key):(String,Option<String>)=t.query_row("SELECT state,planner_key FROM revisions WHERE profile_id=?1 AND revision=?2",params![id,target],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;let s=join_state(&t,&raw,key)?;write(&t,id,rev,&s,"restore",&format!("revision {target}"))?;t.commit().map_err(err)?;get(c,id)}
pub fn export(c:&Connection,id:&str)->R<String>{serde_json::to_string_pretty(&Backup{format:1,state:get(c,id)?.state}).map_err(err)}
pub fn restore_copy(c:&mut Connection,raw:&str)->R<Record>{if raw.len()>2_000_000{return Err("Backup too large".into())}let b:Backup=serde_json::from_str(raw).map_err(err)?;if b.format!=1{return Err("Unsupported backup version".into())}create(c,b.state,"backup")}
pub fn observe(c:&Connection,id:&str,event:&crate::log::Event)->R<bool>{event.validate()?;get(c,id)?;let raw=serde_json::to_string(event).map_err(err)?;let count:i64=c.query_row("SELECT count(*) FROM observations WHERE profile_id=?1",[id],|r|r.get(0)).map_err(err)?;if count>=20000{return Err("Observation storage limit; stop and review/export".into())}Ok(c.execute("INSERT INTO observations VALUES(?1,?2,?3,'pending') ON CONFLICT(profile_id,event_id) DO NOTHING",params![id,event.id,raw]).map_err(err)?==1)}
pub fn pending(c:&Connection,id:&str)->R<Vec<crate::log::Event>>{let mut q=c.prepare("SELECT event FROM observations WHERE profile_id=?1 AND disposition='pending' ORDER BY rowid LIMIT 500").map_err(err)?;let raw=q.query_map([id],|r|r.get::<_,String>(0)).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;raw.iter().map(|s|serde_json::from_str(s).map_err(err)).collect()}
pub fn decide(c:&mut Connection,id:&str,rev:u64,event_id:&str,apply:bool)->R<Record>{let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;let rec=get(&t,id)?;if rec.revision!=rev{return Err("Stale revision".into())}let raw:String=t.query_row("SELECT event FROM observations WHERE profile_id=?1 AND event_id=?2 AND disposition='pending'",params![id,event_id],|r|r.get(0)).map_err(err)?;let e:crate::log::Event=serde_json::from_str(&raw).map_err(err)?;if apply{let mut s=rec.state;match e.kind{crate::log::Kind::Level{character,level,..} if character==s.name&&s.level.map_or(true,|old|level>=old)=>s.level=Some(level),_=>return Err("Observation is unattributed, mismatched, or older; manual review required".into())}write(&t,id,rev,&s,"log",event_id)?;}t.execute("UPDATE observations SET disposition=?1 WHERE profile_id=?2 AND event_id=?3",params![if apply{"applied"}else{"dismissed"},id,event_id]).map_err(err)?;t.commit().map_err(err)?;get(c,id)}
