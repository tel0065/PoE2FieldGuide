//! File workflow for a portable full-history archive. No filesystem API exposed to the WebView.
use std::{fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf},time::{SystemTime,UNIX_EPOCH}};
use crate::{history,store::{R,err}};

pub fn read_archive(path:&Path)->R<Vec<u8>> {
 let f=File::open(path).map_err(err)?;
 let meta=f.metadata().map_err(err)?;
 if !meta.is_file()||meta.len()>history::MAX_ARCHIVE as u64{return Err("Select a regular history file within 32 MiB".into())}
 let mut raw=Vec::new();f.take(history::MAX_ARCHIVE as u64+1).read_to_end(&mut raw).map_err(err)?;
 if raw.len()>history::MAX_ARCHIVE{return Err("History archive exceeds 32 MiB".into())}
 Ok(raw)
}
struct Temporary(PathBuf);
impl Drop for Temporary {fn drop(&mut self){let _=fs::remove_file(&self.0);}}

// Publish only after the bytes are fully written and synced. hard_link is atomic,
// refuses an existing destination (even in a race), and uses the same filesystem.
// Unsupported filesystems fail safely; do not fall back to overwriting or a partial export.
pub fn save_new(path:&Path,raw:&[u8])->R<()>{
 history::inspect(raw)?;
 if path.file_name().is_none(){return Err("Choose a backup filename".into())}
 let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
 let nonce=SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_nanos();
 let mut created=None;
 for i in 0..16{
  let p=parent.join(format!(".poe2-history-{}-{nonce}-{i}.partial",std::process::id()));
  let mut options=OpenOptions::new();options.write(true).create_new(true);
  #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt;options.mode(0o600); }
  match options.open(&p){Ok(f)=>{created=Some((Temporary(p),f));break},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(err(e))}
 }
 let (temp,mut f)=created.ok_or("Could not reserve temporary backup file")?;
 f.write_all(raw).map_err(err)?;f.sync_all().map_err(err)?;drop(f);
 fs::hard_link(&temp.0,path).map_err(|e|format!("Could not publish new backup (existing file or unsupported filesystem); choose a new local filename: {e}"))?;
 // File content has been synced; best-effort directory sync on Unix.
 #[cfg(unix)] {if let Ok(dir)=File::open(parent){let _=dir.sync_all();}}
 Ok(())
}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::store;
 use std::collections::BTreeMap;
 #[test]fn export_no_overwrite_and_bounded_read(){
  let dir=std::env::temp_dir().join(format!("fm4-file-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
  fs::create_dir(&dir).unwrap();let path=dir.join("history.json");
  let mut c=store::open(Path::new(":memory:")).unwrap();
  let p=store::create(&mut c,store::Character{name:"FileTest".into(),league:None,class_name:None,level:None,reference:None,rewards:BTreeMap::new(),inventory:BTreeMap::new(),notes:"".into(),planner:None},"manual").unwrap();
  let raw=history::export(&mut c,&p.id).unwrap();
  assert!(save_new(&path,b"{}").is_err());assert!(!path.exists());
  save_new(&path,&raw).unwrap();assert_eq!(read_archive(&path).unwrap(),raw);
  assert!(save_new(&path,&raw).is_err());assert_eq!(fs::read(&path).unwrap(),raw);
  assert_eq!(fs::read_dir(&dir).unwrap().count(),1);
  let big=dir.join("big.json");File::create(&big).unwrap().set_len(history::MAX_ARCHIVE as u64+1).unwrap();assert!(read_archive(&big).is_err());
  assert!(read_archive(&dir).is_err());fs::remove_dir_all(dir).unwrap();
 }
}
