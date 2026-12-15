//! Portable per-character history, format 2. Independent of SQLite schema version.
//! File selection, review and explicit approval are wired in a later substage.
use rusqlite::{params,Connection,TransactionBehavior};
use serde::{Deserialize,Serialize};
use std::{collections::{BTreeMap,BTreeSet},io::{self,Write}};
use crate::{log::Event,pob::{self,Planner},store::{self,Character,Record,R,err}};

pub const MAX_ARCHIVE:usize=32*1024*1024;
const MAX_REVISIONS:usize=10_000;
const MAX_OBSERVATIONS:usize=20_000;
const MAX_STATE:usize=2_000_000;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
struct Revision {
 revision:u64,state:Character,planner_key:Option<String>,source:String,evidence:String,observed_at:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
struct SharedPlanner { key:String,payload:Planner }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
struct Observation { event:Event,disposition:String }
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
struct Body {
 origin_profile:String,current_revision:u64,updated_at:String,
 revisions:Vec<Revision>,planners:Vec<SharedPlanner>,observations:Vec<Observation>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive { format:u32,body:Body,checksum:String }
#[derive(Clone,Debug,Serialize,PartialEq)]
pub struct Summary {
 pub name:String,pub league:Option<String>,pub level:Option<u8>,pub origin_profile:String,
 pub current_revision:u64,pub revisions:usize,pub planners:usize,
 pub pending:usize,pub applied:usize,pub dismissed:usize,pub checksum:String,
}
struct Bounded(Vec<u8>);
impl Write for Bounded {
 fn write(&mut self,b:&[u8])->io::Result<usize>{
  if b.len()>MAX_ARCHIVE-self.0.len(){return Err(io::Error::new(io::ErrorKind::InvalidData,"History archive exceeds 32 MiB"))}
  self.0.extend_from_slice(b);Ok(b.len())
 }
 fn flush(&mut self)->io::Result<()>{Ok(())}
}
fn bytes<T:Serialize>(value:&T)->R<Vec<u8>>{
 let mut out=Bounded(Vec::new());serde_json::to_writer(&mut out,value).map_err(err)?;Ok(out.0)
}
fn hex(s:&str,n:usize)->bool{s.len()==n&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn timestamp(s:&str,log:bool)->bool{
 let b=s.as_bytes();
 if log {if b.len()!=19{return false}} else if !(b.len()==20||b.len()==24)||b.last()!=Some(&b'Z'){return false}
 let sep=if log{b'/'}else{b'-'};let middle=if log{b' '}else{b'T'};
 if b[4]!=sep||b[7]!=sep||b[10]!=middle||b[13]!=b':'||b[16]!=b':'{return false}
 let num=|start:usize,end:usize|->Option<u32>{
  let v=b.get(start..end)?;if !v.iter().all(u8::is_ascii_digit){return None}
  std::str::from_utf8(v).ok()?.parse().ok()
 };
 let (Some(y),Some(m),Some(d),Some(h),Some(min),Some(sec))=(num(0,4),num(5,7),num(8,10),num(11,13),num(14,16),num(17,19))else{return false};
 let max_day=match m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if y%4==0&&(y%100!=0||y%400==0){29}else{28},_=>0};
 y>0&&d>0&&d<=max_day&&h<24&&min<60&&sec<60&&(b.len()!=24||(b[19]==b'.'&&num(20,23).is_some()))
}
impl Archive{
 fn validate(&self)->R<()>{
  if self.format!=2{return Err("Unsupported full-history format".into())}
  let b=&self.body;
  if !hex(&b.origin_profile,32)||b.revisions.is_empty()||b.revisions.len()>MAX_REVISIONS||b.observations.len()>MAX_OBSERVATIONS||b.planners.len()>b.revisions.len()||b.current_revision!=b.revisions.len() as u64||!timestamp(&b.updated_at,false){return Err("Invalid history bounds or identity".into())}
  if !hex(&self.checksum,64)||pob::digest(&bytes(b)?)!=self.checksum{return Err("History checksum mismatch".into())}
  let mut keys=BTreeMap::new();
  for p in &b.planners{
   p.payload.validate()?;
   let raw=serde_json::to_vec(&p.payload).map_err(err)?;
   if p.payload.digest==pob::KNOWN_GUIDE||raw.len()>MAX_STATE||!hex(&p.key,64)||pob::digest(&raw)!=p.key||keys.insert(p.key.as_str(),raw.len()).is_some(){return Err("Invalid or duplicate planner payload".into())}
  }
  let mut used=BTreeSet::new();
  for (i,r) in b.revisions.iter().enumerate(){
   if r.revision!=(i+1) as u64||r.state.planner.is_some()||!timestamp(&r.observed_at,false)||!["manual","pob","log","restore","backup"].contains(&r.source.as_str())||r.evidence.chars().count()>256||r.evidence.chars().any(char::is_control){return Err("Invalid revision metadata".into())}
   store::validate(&r.state)?;
   let mut size=serde_json::to_vec(&r.state).map_err(err)?.len();
   if let Some(k)=&r.planner_key{
    let n=*keys.get(k.as_str()).ok_or("Missing shared planner")?;
    used.insert(k.as_str());size=size.saturating_add(n).saturating_sub(4);
   }
   if size>MAX_STATE{return Err("Reconstructed character exceeds size limit".into())}
  }
  if used.len()!=keys.len()||b.revisions.last().map(|r|r.observed_at.as_str())!=Some(b.updated_at.as_str()){return Err("Unused planner or current revision mismatch".into())}
  let mut ids=BTreeSet::new();
  for o in &b.observations{
   o.event.validate()?;
   if !timestamp(&o.event.timestamp,true)||!ids.insert(o.event.id.as_str())||!["pending","applied","dismissed"].contains(&o.disposition.as_str()){return Err("Invalid or duplicate observation".into())}
  }
  // Every applied event has a matching log revision; every log revision has applied evidence.
  // Character renaming/restoration can change the current name, so compare the historical state.
  let events:BTreeMap<_,_>=b.observations.iter().map(|o|(o.event.id.as_str(),o)).collect();
  let mut applied=BTreeSet::new();
  for r in b.revisions.iter().filter(|r|r.source=="log"){
   let o=events.get(r.evidence.as_str()).ok_or("Missing log revision evidence")?;
   if o.disposition!="applied"||!applied.insert(r.evidence.as_str()){return Err("Invalid applied evidence".into())}
   match &o.event.kind{
    crate::log::Kind::Level{character,level,..} if character==&r.state.name&&Some(*level)==r.state.level=>{},
    _=>return Err("Log evidence disagrees with historical state".into())
   }
  }
  if b.observations.iter().filter(|o|o.disposition=="applied").count()!=applied.len(){return Err("Applied observation lacks revision".into())}
  Ok(())
 }
 fn summary(&self)->R<Summary>{
  let b=&self.body;let r=b.revisions.last().ok_or("Empty history")?;
  Ok(Summary{name:r.state.name.clone(),league:r.state.league.clone(),level:r.state.level,origin_profile:b.origin_profile.clone(),current_revision:b.current_revision,revisions:b.revisions.len(),planners:b.planners.len(),pending:b.observations.iter().filter(|o|o.disposition=="pending").count(),applied:b.observations.iter().filter(|o|o.disposition=="applied").count(),dismissed:b.observations.iter().filter(|o|o.disposition=="dismissed").count(),checksum:self.checksum.clone()})
 }
}
fn parse(raw:&[u8])->R<Archive>{
 if raw.len()>MAX_ARCHIVE{return Err("History archive exceeds 32 MiB".into())}
 let a:Archive=serde_json::from_slice(raw).map_err(err)?;a.validate()?;Ok(a)
}
pub fn inspect(raw:&[u8])->R<Summary>{parse(raw)?.summary()}

// All reads, including observations, use one transaction snapshot. Check counts and
// stored byte lengths before collecting rows so oversized histories fail visibly.
pub fn export(c:&mut Connection,id:&str)->R<Vec<u8>>{
 let t=c.transaction().map_err(err)?;
 let (current_revision,current_raw,updated_at,current_key):(u64,String,String,Option<String>)=t.query_row("SELECT revision,state,updated_at,planner_key FROM profiles WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(err)?;
 let (n,rb):(i64,i64)=t.query_row("SELECT count(*),coalesce(sum(length(CAST(state AS BLOB))+length(CAST(evidence AS BLOB))+256),0) FROM revisions WHERE profile_id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
 let (m,ob):(i64,i64)=t.query_row("SELECT count(*),coalesce(sum(length(CAST(event AS BLOB))+128),0) FROM observations WHERE profile_id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
 let pb:i64=t.query_row("SELECT coalesce(sum(length(CAST(payload AS BLOB))+128),0) FROM planner_snapshots WHERE key IN (SELECT planner_key FROM revisions WHERE profile_id=?1)",[id],|r|r.get(0)).map_err(err)?;
 if n<1||n>MAX_REVISIONS as i64||m>MAX_OBSERVATIONS as i64||rb.saturating_add(ob).saturating_add(pb)>MAX_ARCHIVE as i64{return Err("History exceeds export limits; no history was truncated".into())}
 let mut revisions=Vec::new();
 {
  let mut q=t.prepare("SELECT revision,state,planner_key,source,evidence,observed_at FROM revisions WHERE profile_id=?1 ORDER BY revision").map_err(err)?;
  let mut rows=q.query([id]).map_err(err)?;
  while let Some(r)=rows.next().map_err(err)?{
   let raw:String=r.get(1).map_err(err)?;
   revisions.push(Revision{revision:r.get(0).map_err(err)?,state:serde_json::from_str(&raw).map_err(err)?,planner_key:r.get(2).map_err(err)?,source:r.get(3).map_err(err)?,evidence:r.get(4).map_err(err)?,observed_at:r.get(5).map_err(err)?});
  }
 }
 let latest=revisions.last().ok_or("Empty history")?;
 if latest.revision!=current_revision||latest.state!=serde_json::from_str::<Character>(&current_raw).map_err(err)?||latest.planner_key!=current_key{return Err("Current profile differs from revision history".into())}
 let mut planners=Vec::new();
 {
  let keys:BTreeSet<_>=revisions.iter().filter_map(|r|r.planner_key.as_deref()).collect();
  for k in keys{
   let raw:String=t.query_row("SELECT payload FROM planner_snapshots WHERE key=?1",[k],|r|r.get(0)).map_err(err)?;
   if pob::digest(raw.as_bytes())!=k{return Err("Stored planner checksum mismatch".into())}
   planners.push(SharedPlanner{key:k.to_owned(),payload:serde_json::from_str(&raw).map_err(err)?});
  }
 }
 let mut observations=Vec::new();
 {
  let mut q=t.prepare("SELECT event_id,event,disposition FROM observations WHERE profile_id=?1 ORDER BY rowid").map_err(err)?;
  let mut rows=q.query([id]).map_err(err)?;
  while let Some(r)=rows.next().map_err(err)?{
   let id:String=r.get(0).map_err(err)?;let raw:String=r.get(1).map_err(err)?;
   let event:Event=serde_json::from_str(&raw).map_err(err)?;
   if event.id!=id{return Err("Observation ID mismatch".into())}
   observations.push(Observation{event,disposition:r.get(2).map_err(err)?});
  }
 }
 let body=Body{origin_profile:id.to_owned(),current_revision,updated_at,revisions,planners,observations};
 let checksum=pob::digest(&bytes(&body)?);
 let a=Archive{format:2,body,checksum};a.validate()?;
 let raw=bytes(&a)?;t.commit().map_err(err)?;Ok(raw)
}

// The caller must separately approve the inspected checksum. No existing profile is
// overwritten, and no worker or log selection is modified by this function.
pub fn restore_copy(c:&mut Connection,raw:&[u8],approved_checksum:&str)->R<Record>{
 let a=parse(raw)?;
 if a.checksum!=approved_checksum{return Err("Backup changed after preview".into())}
 let b=a.body;
 let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
 let count:i64=t.query_row("SELECT count(*) FROM profiles",[],|r|r.get(0)).map_err(err)?;
 if count>=500{return Err("Profile limit reached".into())}
 let id:String=t.query_row("SELECT lower(hex(randomblob(16)))",[],|r|r.get(0)).map_err(err)?;
 for p in &b.planners{
  let payload=serde_json::to_string(&p.payload).map_err(err)?;
  t.execute("INSERT INTO planner_snapshots(key,payload) VALUES(?1,?2) ON CONFLICT(key) DO NOTHING",params![p.key,payload]).map_err(err)?;
  let old:String=t.query_row("SELECT payload FROM planner_snapshots WHERE key=?1",[&p.key],|r|r.get(0)).map_err(err)?;
  if old!=payload{return Err("Planner content key conflict".into())}
 }
 let latest=b.revisions.last().ok_or("Empty history")?;
 let current=serde_json::to_string(&latest.state).map_err(err)?;
 t.execute("INSERT INTO profiles(id,revision,state,updated_at,planner_key) VALUES(?1,?2,?3,?4,?5)",params![id,b.current_revision,current,b.updated_at,latest.planner_key]).map_err(err)?;
 for r in &b.revisions{
  let state=serde_json::to_string(&r.state).map_err(err)?;
  t.execute("INSERT INTO revisions(profile_id,revision,state,source,evidence,observed_at,planner_key) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![id,r.revision,state,r.source,r.evidence,r.observed_at,r.planner_key]).map_err(err)?;
 }
 for o in &b.observations{
  let raw=serde_json::to_string(&o.event).map_err(err)?;
  t.execute("INSERT INTO observations(profile_id,event_id,event,disposition) VALUES(?1,?2,?3,?4)",params![id,o.event.id,raw,o.disposition]).map_err(err)?;
 }
 let result=store::get(&t,&id)?;
 t.commit().map_err(err)?;Ok(result)
}

#[cfg(test)]
mod tests {
 use super::*;
 fn db()->Connection{store::open(std::path::Path::new(":memory:")).unwrap()}
 fn blank()->Character{Character{name:"HistoryTest".into(),league:Some("Synthetic".into()),class_name:None,level:Some(10),reference:None,rewards:BTreeMap::new(),inventory:BTreeMap::new(),notes:"original".into(),planner:None}}
 fn planner(level:u8)->Planner{pob::parse(&format!("<PathOfBuilding2><Build level=\"{level}\" className=\"Duelist\"/></PathOfBuilding2>")).unwrap()}
 fn event(message:&str,second:u8)->Event{crate::log::Parser::new().parse(&format!("2026/12/14 12:00:{second:02} [INFO Client 123] : {message}")).unwrap()}
 fn fixture(c:&mut Connection)->(Record,Vec<Event>){
  let a=store::create(c,blank(),"manual").unwrap();
  let a=store::apply_planner(c,&a.id,a.revision,planner(11),true,true,true).unwrap();
  let mut s=a.state.clone();s.notes="changed".into();s.inventory.insert("gem".into(),3);s.rewards.insert("quest".into(),"applied".into());
  let a=store::update_manual(c,&a.id,a.revision,s).unwrap();
  let a=store::apply_planner(c,&a.id,a.revision,planner(12),true,true,true).unwrap();
  let a=store::rollback(c,&a.id,a.revision,3).unwrap();
  let e1=event("HistoryTest (Duelist) is now level 13",1);
  let e2=event("You have entered Clearfell.",2);
  let e3=event("HistoryTest (Duelist) is now level 14",3);
  for e in [&e1,&e2,&e3]{assert!(store::observe(c,&a.id,e).unwrap());}
  let a=store::decide(c,&a.id,a.revision,&e1.id,true).unwrap();
  let a=store::decide(c,&a.id,a.revision,&e2.id,false).unwrap();
  (a,vec![e1,e2,e3])
 }
 fn counts(c:&Connection)->(i64,i64,i64,i64){
  c.query_row("SELECT (SELECT count(*) FROM profiles),(SELECT count(*) FROM revisions),(SELECT count(*) FROM planner_snapshots),(SELECT count(*) FROM observations)",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).unwrap()
 }
 fn reseal(a:&mut Archive)->Vec<u8>{a.checksum=pob::digest(&bytes(&a.body).unwrap());bytes(a).unwrap()}
 #[test]
 fn full_history_roundtrip_and_replay(){
  let mut c=db();let (original,events)=fixture(&mut c);
  let raw=export(&mut c,&original.id).unwrap();let summary=inspect(&raw).unwrap();
  assert_eq!((summary.revisions,summary.planners,summary.applied,summary.dismissed,summary.pending),(6,2,1,1,1));
  let copy=restore_copy(&mut c,&raw,&summary.checksum).unwrap();
  assert_ne!(copy.id,original.id);assert_eq!(copy.revision,original.revision);assert_eq!(copy.state,original.state);assert_eq!(copy.updated_at,original.updated_at);
  let before=parse(&raw).unwrap().body;let mut after=parse(&export(&mut c,&copy.id).unwrap()).unwrap().body;
  assert_eq!(after.origin_profile,copy.id);after.origin_profile=before.origin_profile.clone();assert_eq!(before,after);
  assert_eq!(counts(&c),(2,12,2,6));
  for e in &events{assert!(!store::observe(&c,&copy.id,e).unwrap());}
  assert_eq!(store::pending(&c,&copy.id).unwrap(),vec![events[2].clone()]);
  let changed=store::decide(&mut c,&copy.id,copy.revision,&events[2].id,true).unwrap();assert_eq!(changed.state.level,Some(14));assert_eq!(store::get(&c,&original.id).unwrap().state.level,Some(13));
  let restored=store::rollback(&mut c,&copy.id,changed.revision,1).unwrap();assert_eq!(restored.state,blank());
  let old=store::export(&c,&original.id).unwrap();let legacy=store::restore_copy(&mut c,&old).unwrap();assert_eq!(legacy.state,original.state);assert_eq!(legacy.revision,1);
 }
 #[test]
 fn rejects_bad_checksum_stale_approval_and_malformed_input(){
  let mut c=db();let (a,_)=fixture(&mut c);let raw=export(&mut c,&a.id).unwrap();let saved=counts(&c);
  assert!(restore_copy(&mut c,&raw,&"0".repeat(64)).is_err());
  assert!(inspect(b"{}").is_err());assert!(inspect(&vec![b' ';MAX_ARCHIVE+1]).is_err());
  let mut archive=parse(&raw).unwrap();archive.body.revisions[0].state.notes="corrupted".into();
  assert!(inspect(&bytes(&archive).unwrap()).is_err());
  archive.format=3;assert!(inspect(&reseal(&mut archive)).is_err());
  assert_eq!(counts(&c),saved);
 }
 #[test]
 fn rejects_resealed_invalid_references_metadata_and_observations(){
  let mut c=db();let (a,_)=fixture(&mut c);let raw=export(&mut c,&a.id).unwrap();
  let original=parse(&raw).unwrap();let mut invalid=Vec::new();
  let mut b=original.clone();b.body.planners.pop();invalid.push(b);
  let mut b=original.clone();b.body.planners.push(b.body.planners[0].clone());invalid.push(b);
  let mut b=original.clone();b.body.planners[0].key="0".repeat(64);invalid.push(b);
  let mut b=original.clone();b.body.revisions[1].revision=1;invalid.push(b);
  let mut b=original.clone();b.body.current_revision=1;invalid.push(b);
  let mut b=original.clone();b.body.updated_at="2026-02-30T00:00:00Z".into();invalid.push(b);
  let mut b=original.clone();b.body.observations.push(b.body.observations[0].clone());invalid.push(b);
  let mut b=original.clone();b.body.observations[0].disposition="dismissed".into();invalid.push(b);
  let mut b=original.clone();b.body.observations[0].event.timestamp="2026/99/14 12:00:01".into();invalid.push(b);
  let mut b=original.clone();b.body.revisions[0].state.planner=Some(planner(11));invalid.push(b);
  for (i,mut b) in invalid.into_iter().enumerate(){let raw=reseal(&mut b);assert!(inspect(&raw).is_err(),"invalid case {i} accepted");}
 }
 #[test]
 fn interrupted_import_rolls_back_every_table(){
  let mut source=db();let (a,_)=fixture(&mut source);let raw=export(&mut source,&a.id).unwrap();let summary=inspect(&raw).unwrap();
  let mut target=db();let existing=store::create(&mut target,blank(),"manual").unwrap();let saved=counts(&target);
  target.execute_batch("CREATE TRIGGER fail_history_import BEFORE INSERT ON observations WHEN NEW.disposition='dismissed' BEGIN SELECT RAISE(ABORT,'test interruption'); END;").unwrap();
  assert!(restore_copy(&mut target,&raw,&summary.checksum).is_err());assert_eq!(counts(&target),saved);assert_eq!(store::get(&target,&existing.id).unwrap().state,existing.state);
  target.execute_batch("DROP TRIGGER fail_history_import;").unwrap();
  let copy=restore_copy(&mut target,&raw,&summary.checksum).unwrap();assert_eq!(copy.state,a.state);assert_eq!(counts(&target),(2,7,2,3));
 }
 #[test]
 fn large_history_reconstructs_after_disk_reopen(){
  let dir=std::env::temp_dir().join(format!("fm4-history-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
  std::fs::create_dir(&dir).unwrap();let path=dir.join("profiles.sqlite3");
  let (id,state,revision,raw,checksum);
  {
   let mut c=store::open(&path).unwrap();let a=store::create(&mut c,blank(),"manual").unwrap();
   let mut a=store::apply_planner(&mut c,&a.id,a.revision,planner(12),true,true,true).unwrap();
   for i in 0..1000{let mut s=a.state.clone();s.notes=format!("revision {i}");a=store::update_manual(&mut c,&a.id,a.revision,s).unwrap();}
   raw=export(&mut c,&a.id).unwrap();let summary=inspect(&raw).unwrap();assert_eq!(summary.revisions,1002);assert_eq!(summary.planners,1);assert!(raw.len()<1_000_000);
   checksum=summary.checksum;let copy=restore_copy(&mut c,&raw,&checksum).unwrap();id=copy.id;state=copy.state;revision=copy.revision;
  }
  {
   let mut c=store::open(&path).unwrap();let copy=store::get(&c,&id).unwrap();assert_eq!(copy.state,state);assert_eq!(copy.revision,revision);let before=parse(&raw).unwrap().body;let mut after=parse(&export(&mut c,&id).unwrap()).unwrap().body;after.origin_profile=before.origin_profile.clone();assert_eq!(before,after);
  }
  std::fs::remove_dir_all(dir).unwrap();
 }
}
