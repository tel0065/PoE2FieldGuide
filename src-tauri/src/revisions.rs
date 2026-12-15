//! Bounded, read-only revision browser and restoration preview.
use rusqlite::Connection;
use serde::Serialize;
use crate::store::{self,R,err,Character};
#[derive(Clone,Serialize)]
pub struct Entry{pub revision:u64,pub source:String,pub evidence:String,pub observed_at:String,pub name:String,pub level:Option<u8>}
#[derive(Serialize)]
pub struct Page{pub profile_id:String,pub current_revision:u64,pub entries:Vec<Entry>,pub next_before:Option<u64>}
#[derive(Serialize)]
pub struct Preview{pub profile_id:String,pub current_revision:u64,pub target:u64,pub current:Character,pub prior:Character,pub source:String,pub observed_at:String}
pub fn page(c:&mut Connection,id:&str,before:Option<u64>)->R<Page>{
 let t=c.transaction().map_err(err)?;
 let p=store::get(&t,id)?;
 let before=before.unwrap_or(p.revision.checked_add(1).ok_or("Revision overflow")?);
 let mut entries={
 let mut q=t.prepare("SELECT revision,source,evidence,observed_at,json_extract(state,'$.name'),json_extract(state,'$.level') FROM revisions WHERE profile_id=?1 AND revision<?2 ORDER BY revision DESC LIMIT 51").map_err(err)?;
 let rows=q.query_map(rusqlite::params![id,before],|r|Ok(Entry{revision:r.get(0)?,source:r.get(1)?,evidence:r.get(2)?,observed_at:r.get(3)?,name:r.get(4)?,level:r.get(5)?})).map_err(err)?;
 rows.collect::<Result<Vec<_>,_>>().map_err(err)?
 };
 let more=entries.len()>50;entries.truncate(50);
 let next_before=if more{entries.last().map(|e|e.revision)}else{None};
 t.commit().map_err(err)?;
 Ok(Page{profile_id:id.into(),current_revision:p.revision,entries,next_before})
}
pub fn preview(c:&mut Connection,id:&str,revision:u64,target:u64)->R<Preview>{
 let t=c.transaction().map_err(err)?;let p=store::get(&t,id)?;
 if p.revision!=revision{return Err("Stale revision; reload and review".into())}
 let (raw,key,source,observed_at):(String,Option<String>,String,String)=t.query_row("SELECT state,planner_key,source,observed_at FROM revisions WHERE profile_id=?1 AND revision=?2",rusqlite::params![id,target],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(err)?;
 let prior=store::join_state(&t,&raw,key)?;
 t.commit().map_err(err)?;
 Ok(Preview{profile_id:id.into(),current_revision:revision,target,current:p.state,prior,source,observed_at})
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn pages_and_preview_are_read_only_and_restore_is_guarded(){
 let mut c=store::open(std::path::Path::new(":memory:")).unwrap();
 let mut p=store::create(&mut c,Character{name:"History".into(),league:None,class_name:None,level:Some(1),reference:None,rewards:Default::default(),inventory:Default::default(),notes:"original".into(),planner:None},"manual").unwrap();
 for i in 2..=55{let mut s=p.state.clone();s.level=Some(i);s.notes=format!("note {i}");p=store::update_manual(&mut c,&p.id,p.revision,s).unwrap();}
 let a=page(&mut c,&p.id,None).unwrap();assert_eq!(a.entries.len(),50);assert_eq!(a.entries[0].revision,55);assert_eq!(a.next_before,Some(6));
 let b=page(&mut c,&p.id,a.next_before).unwrap();assert_eq!(b.entries.len(),5);assert_eq!(b.entries[4].revision,1);assert_eq!(b.next_before,None);
 let v=preview(&mut c,&p.id,p.revision,1).unwrap();assert_eq!(v.prior.notes,"original");assert_eq!(v.current.level,Some(55));assert_eq!(store::get(&c,&p.id).unwrap().revision,55);
 assert!(preview(&mut c,&p.id,54,1).is_err());assert!(preview(&mut c,&p.id,55,100).is_err());
 let restored=store::rollback(&mut c,&p.id,55,1).unwrap();assert_eq!(restored.revision,56);assert_eq!(restored.state,v.prior);
 assert!(store::rollback(&mut c,&p.id,55,1).is_err());
 }
}
