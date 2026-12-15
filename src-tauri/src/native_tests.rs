use super::*;
use std::{collections::BTreeMap,io::Write};
fn blank(n:&str)->Character{Character{name:n.into(),league:None,class_name:None,level:None,reference:None,rewards:BTreeMap::new(),inventory:BTreeMap::new(),notes:"keep".into(),planner:None}}
fn temp(s:&str)->PathBuf{std::env::temp_dir().join(format!("fm4-{s}-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()))}
#[test]fn actual_fixture_xml_and_code(){let x=include_str!("../../fixtures/Blackguard_PT8_Reference.xml");let code=include_str!("../../fixtures/Blackguard_PT8_Reference_Import.txt");let p=pob::parse(x).unwrap();assert_eq!(p,pob::parse(code).unwrap());assert_eq!(p.digest,pob::KNOWN_GUIDE);assert_eq!((p.tree_count,p.skill_set_count,p.item_set_count),(40,40,20));assert_eq!((p.nodes.len(),p.groups.len(),p.items.len(),p.slots.len()),(196,9,17,14));assert_eq!(p.spec_index,Some(19));assert_eq!(p.skill_set.as_deref(),Some("18"));assert_eq!(p.item_set.as_deref(),Some("18"));assert_eq!(p.weapon_nodes.values().map(Vec::len).collect::<Vec<_>>(),vec![31,31,31]);}
#[test]fn malformed_planner(){for s in ["not base64!","<PathOfBuilding/>","<!DOCTYPE a><PathOfBuilding2/>","<PathOfBuilding2><Build level=\"101\"/></PathOfBuilding2>","<PathOfBuilding2><Build/><Tree activeSpec=\"2\"><Spec/></Tree></PathOfBuilding2>","<PathOfBuilding2><Build/><Skills activeSkillSet=\"1\"><SkillSet id=\"1\"/><SkillSet id=\"1\"/></Skills></PathOfBuilding2>"]{assert!(pob::parse(s).is_err(),"{s}");}}
#[test]fn profiles_cas_restore_and_backup(){let mut c=store::open(std::path::Path::new(":memory:")).unwrap();let mut s=blank("First");s.inventory.insert("gem".into(),1);s.rewards.insert("reward".into(),"applied".into());let a=store::create(&mut c,s,"manual").unwrap();let b=store::create(&mut c,blank("Second"),"manual").unwrap();let p=pob::parse("<PathOfBuilding2><Build level=\"22\" className=\"Duelist\"/></PathOfBuilding2>").unwrap();let next=store::apply_planner(&mut c,&a.id,1,p,true,true,true).unwrap();assert_eq!(next.state.level,Some(22));assert_eq!(next.state.inventory["gem"],1);assert_eq!(next.state.rewards["reward"],"applied");assert_eq!(store::get(&c,&b.id).unwrap().state.level,None);assert!(store::update_manual(&mut c,&a.id,1,blank("Stale")).is_err());let restored=store::rollback(&mut c,&a.id,2,1).unwrap();assert_eq!(restored.revision,3);assert_eq!(restored.state.level,None);let backup=store::export(&c,&a.id).unwrap();let copy=store::restore_copy(&mut c,&backup).unwrap();assert_ne!(a.id,copy.id);assert_eq!(copy.state,restored.state);assert!(store::restore_copy(&mut c,"{\"format\":2,\"state\":{}}").is_err());assert!(store::apply_planner(&mut c,&a.id,3,pob::parse(include_str!("../../fixtures/Blackguard_PT8_Reference.xml")).unwrap(),true,true,true).is_err());}
#[test]fn parser_and_dedup(){let p=log::Parser::new();let line="2026/12/14 12:00:00 12345 abcdef12 [INFO Client 123] : First (Duelist) is now level 22";let e=p.parse(line).unwrap();assert!(p.parse("2026/12/14 12:00:00 12345 abcdef12 [INFO Client 123] @From X: First is now level 99").is_none());assert!(p.parse(&line.replace("22","101")).is_none());let mut c=store::open(std::path::Path::new(":memory:")).unwrap();let a=store::create(&mut c,blank("First"),"manual").unwrap();assert!(store::observe(&c,&a.id,&e).unwrap());assert!(!store::observe(&c,&a.id,&e).unwrap());assert_eq!(store::get(&c,&a.id).unwrap().state.level,None);let n=store::decide(&mut c,&a.id,1,&e.id,true).unwrap();assert_eq!(n.state.level,Some(22));assert!(!store::observe(&c,&a.id,&e).unwrap());assert!(store::decide(&mut c,&a.id,2,&e.id,true).is_err());}
#[test]fn tail_partial_append_reset(){let dir=temp("tail");std::fs::create_dir(&dir).unwrap();let path=dir.join("Client.txt");std::fs::write(&path,b"").unwrap();let mut t=log::Tail::start(&path,false).unwrap();let mut f=std::fs::OpenOptions::new().append(true).open(&path).unwrap();write!(f,"2026/12/14 12:00:00 [INFO Client 123] : You have entered Clearfell.").unwrap();assert!(t.tick().unwrap().0.is_empty());writeln!(f).unwrap();assert_eq!(t.tick().unwrap().0.len(),1);assert!(t.tick().unwrap().0.is_empty());drop(f);std::fs::write(&path,b"").unwrap();assert!(t.tick().unwrap().1);std::fs::remove_dir_all(dir).unwrap();}

#[test]
fn shared_planner_storage_and_noop_saves(){
 let mut c=store::open(std::path::Path::new(":memory:")).unwrap();
 let a=store::create(&mut c,blank("First"),"manual").unwrap();
 let p=pob::parse("<PathOfBuilding2><Build level=\"22\" className=\"Duelist\"/></PathOfBuilding2>").unwrap();
 let a=store::apply_planner(&mut c,&a.id,a.revision,p.clone(),true,true,true).unwrap();
 let b=store::create(&mut c,a.state.clone(),"backup").unwrap();
 let key_count=|c:&rusqlite::Connection| c.query_row("SELECT count(*) FROM planner_snapshots",[],|r|r.get::<_,i64>(0)).unwrap();
 assert_eq!(key_count(&c),1);
 let same=store::update_manual(&mut c,&a.id,a.revision,a.state.clone()).unwrap();
 assert_eq!(same.revision,a.revision);
 let same=store::apply_planner(&mut c,&a.id,a.revision,p.clone(),true,true,true).unwrap();
 assert_eq!(same.revision,a.revision);
 assert!(store::update_manual(&mut c,&a.id,1,a.state.clone()).is_err());
 assert!(store::apply_planner(&mut c,&a.id,1,p.clone(),true,true,true).is_err());
 let mut next=a.state.clone();next.notes="updated".into();next.level=Some(23);
 let a2=store::update_manual(&mut c,&a.id,a.revision,next).unwrap();
 assert_eq!(a2.revision,a.revision+1);assert_eq!(key_count(&c),1);
 let restored=store::rollback(&mut c,&a.id,a2.revision,a.revision).unwrap();
 assert_eq!(restored.state,a.state);assert_eq!(restored.revision,a2.revision+1);
 assert_eq!(store::get(&c,&b.id).unwrap().state,b.state);
 let raw:String=c.query_row("SELECT state FROM profiles WHERE id=?1",[&a.id],|r|r.get(0)).unwrap();
 assert!(serde_json::from_str::<Character>(&raw).unwrap().planner.is_none());
 assert_eq!(key_count(&c),1);
 let backup=store::export(&c,&a.id).unwrap();
 let copy=store::restore_copy(&mut c,&backup).unwrap();
 assert_eq!(copy.state,a.state);assert_eq!(key_count(&c),1);
}

#[test]
fn v1_migration_preserves_profiles_revisions_and_observations(){
 let dir=temp("migration");std::fs::create_dir(&dir).unwrap();let path=dir.join("profiles.sqlite3");
 let id="a".repeat(32);let other="b".repeat(32);
 let mut first=blank("MigrationTest");
 first.planner=Some(pob::parse("<PathOfBuilding2><Build level=\"10\" className=\"Duelist\"/></PathOfBuilding2>").unwrap());
 first.level=Some(10);let mut second=first.clone();second.level=Some(20);second.notes="new notes".into();
 let event=log::Parser::new().parse("2026/12/14 12:00:00 [INFO Client 123] : MigrationTest is now level 21").unwrap();
 let t1="2026-12-14T00:00:00Z";let t2="2026-12-14T01:00:00Z";
 {
  let c=rusqlite::Connection::open(&path).unwrap();
  c.execute_batch(include_str!("schema.sql")).unwrap();
  let old=serde_json::to_string(&first).unwrap();let new=serde_json::to_string(&second).unwrap();
  c.execute("INSERT INTO profiles VALUES(?1,2,?2,?3)",rusqlite::params![id,new,t2]).unwrap();
  c.execute("INSERT INTO revisions VALUES(?1,1,?2,'manual','create',?3)",rusqlite::params![id,old,t1]).unwrap();
  c.execute("INSERT INTO revisions VALUES(?1,2,?2,'manual','edit',?3)",rusqlite::params![id,new,t2]).unwrap();
  c.execute("INSERT INTO profiles VALUES(?1,1,?2,?3)",rusqlite::params![other,old,t1]).unwrap();
  c.execute("INSERT INTO revisions VALUES(?1,1,?2,'backup','copy',?3)",rusqlite::params![other,old,t1]).unwrap();
  c.execute("INSERT INTO observations VALUES(?1,?2,?3,'pending')",rusqlite::params![id,event.id,serde_json::to_string(&event).unwrap()]).unwrap();
 }
 {
  let mut c=store::open(&path).unwrap();
  assert_eq!(c.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).unwrap(),2);
  let cur=store::get(&c,&id).unwrap();assert_eq!(cur.state,second);assert_eq!(cur.revision,2);assert_eq!(cur.updated_at,t2);
  assert_eq!(store::get(&c,&other).unwrap().state,first);
  assert_eq!(store::pending(&c,&id).unwrap(),vec![event.clone()]);
  let meta:(String,String,String)=c.query_row("SELECT source,evidence,observed_at FROM revisions WHERE profile_id=?1 AND revision=1",[&id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).unwrap();
  assert_eq!(meta,("manual".to_owned(),"create".to_owned(),t1.to_owned()));
  assert_eq!(c.query_row("SELECT count(*) FROM planner_snapshots",[],|r|r.get::<_,i64>(0)).unwrap(),1);
  let restored=store::rollback(&mut c,&id,2,1).unwrap();assert_eq!(restored.state,first);assert_eq!(restored.revision,3);
 }
 {
  let c=store::open(&path).unwrap();assert_eq!(store::get(&c,&id).unwrap().state,first);
  assert_eq!(store::pending(&c,&id).unwrap(),vec![event]);
 }
 std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn invalid_v1_migration_rolls_back_schema_and_data(){
 let dir=temp("bad-migration");std::fs::create_dir(&dir).unwrap();let path=dir.join("profiles.sqlite3");
 let id="a".repeat(32);let raw=serde_json::to_string(&blank("Legacy")).unwrap();
 {
  let c=rusqlite::Connection::open(&path).unwrap();c.execute_batch(include_str!("schema.sql")).unwrap();
  c.execute("INSERT INTO profiles VALUES(?1,1,?2,'time')",rusqlite::params![id,raw]).unwrap();
  c.execute("INSERT INTO revisions VALUES(?1,1,'{}','manual','invalid','time')",[&id]).unwrap();
 }
 assert!(store::open(&path).is_err());
 {
  let c=rusqlite::Connection::open(&path).unwrap();
  assert_eq!(c.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).unwrap(),1);
  assert_eq!(c.query_row("SELECT state FROM profiles WHERE id=?1",[&id],|r|r.get::<_,String>(0)).unwrap(),raw);
  assert_eq!(c.query_row("SELECT count(*) FROM sqlite_master WHERE name='planner_snapshots'",[],|r|r.get::<_,i64>(0)).unwrap(),0);
 }
 std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn distinct_planner_payloads_with_same_source_digest_are_not_conflated(){
 let mut c=store::open(std::path::Path::new(":memory:")).unwrap();
 let p=pob::parse("<PathOfBuilding2><Build level=\"22\" className=\"Duelist\"/></PathOfBuilding2>").unwrap();
 let mut a=blank("First");a.planner=Some(p.clone());
 let mut b=blank("Second");let mut q=p;q.level=Some(23);b.planner=Some(q);
 let a=store::create(&mut c,a,"backup").unwrap();
 let b=store::create(&mut c,b,"backup").unwrap();
 assert_ne!(a.state.planner,b.state.planner);
 assert_eq!(c.query_row("SELECT count(*) FROM planner_snapshots",[],|r|r.get::<_,i64>(0)).unwrap(),2);
 let key:String=c.query_row("SELECT planner_key FROM profiles WHERE id=?1",[&a.id],|r|r.get(0)).unwrap();
 c.execute("UPDATE planner_snapshots SET payload='{}' WHERE key=?1",[key]).unwrap();
 assert!(store::get(&c,&a.id).is_err());assert_eq!(store::get(&c,&b.id).unwrap().state,b.state);
}

#[test]
fn v1_valid_but_inconsistent_current_state_rolls_back(){
 let dir=temp("inconsistent-migration");std::fs::create_dir(&dir).unwrap();let path=dir.join("profiles.sqlite3");
 let id="a".repeat(32);let old=blank("Legacy");let mut current=old.clone();current.level=Some(10);
 let raw=serde_json::to_string(&current).unwrap();
 {
  let c=rusqlite::Connection::open(&path).unwrap();c.execute_batch(include_str!("schema.sql")).unwrap();
  c.execute("INSERT INTO profiles VALUES(?1,1,?2,'time')",rusqlite::params![id,raw]).unwrap();
  c.execute("INSERT INTO revisions VALUES(?1,1,?2,'manual','create','time')",rusqlite::params![id,serde_json::to_string(&old).unwrap()]).unwrap();
 }
 assert!(store::open(&path).is_err());
 {
  let c=rusqlite::Connection::open(&path).unwrap();
  assert_eq!(c.query_row("PRAGMA user_version",[],|r|r.get::<_,i64>(0)).unwrap(),1);
  assert_eq!(c.query_row("SELECT state FROM profiles WHERE id=?1",[&id],|r|r.get::<_,String>(0)).unwrap(),raw);
 }
 std::fs::remove_dir_all(dir).unwrap();
}
