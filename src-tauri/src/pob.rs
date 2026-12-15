use serde::{Serialize,Deserialize};
use base64::{engine::general_purpose::URL_SAFE,engine::general_purpose::URL_SAFE_NO_PAD,Engine};
use sha2::{Sha256,Digest};
use std::{io::Read,collections::{BTreeMap,BTreeSet}};
use roxmltree::{Document,Node};
use crate::store::{R,err};
pub const KNOWN_GUIDE:&str="101f01ec6bc32d849bf082ec53c534c2462c79fb18d48c706e90b4f67beaccd0";
const MAX_XML:usize=4_000_000;const MAX_CODE:usize=1_500_000;
pub fn digest(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]#[serde(deny_unknown_fields)]
pub struct Planner{pub digest:String,pub level:Option<u8>,pub class_name:Option<String>,pub ascendancy:Option<String>,pub tree_version:Option<String>,pub spec_index:Option<usize>,pub skill_set:Option<String>,pub item_set:Option<String>,pub tree_count:usize,pub skill_set_count:usize,pub item_set_count:usize,pub nodes:Vec<u32>,pub weapon_nodes:BTreeMap<String,Vec<u32>>,pub tree_details:BTreeMap<String,Vec<BTreeMap<String,String>>>,pub groups:Vec<Group>,pub items:Vec<Item>,pub slots:Vec<Slot>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]#[serde(deny_unknown_fields)]pub struct Group{pub attributes:BTreeMap<String,String>,pub gems:Vec<BTreeMap<String,String>>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]#[serde(deny_unknown_fields)]pub struct Item{pub id:String,pub text:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq)]#[serde(deny_unknown_fields)]pub struct Slot{pub attributes:BTreeMap<String,String>}
fn unique(v:&[u32])->bool{v.iter().all(|n|*n>0)&&v.iter().collect::<BTreeSet<_>>().len()==v.len()}
fn map_ok(m:&BTreeMap<String,String>)->bool{m.len()<=64&&m.iter().all(|(k,v)|!k.is_empty()&&k.len()<=128&&v.len()<=65536&&!v.contains('\0'))}
impl Planner{pub fn validate(&self)->R<()>{
 if self.digest.len()!=64||!self.digest.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))||self.level.is_some_and(|v|!(1..=100).contains(&v))||[&self.class_name,&self.ascendancy,&self.tree_version,&self.skill_set,&self.item_set].iter().any(|s|s.as_ref().is_some_and(|v|v.len()>128||v.chars().any(char::is_control)))||self.tree_count>256||self.skill_set_count>256||self.item_set_count>256||self.spec_index.is_some_and(|i|i==0||i>self.tree_count)||self.nodes.len()>10000||!unique(&self.nodes)||self.weapon_nodes.len()>3||self.groups.len()>128||self.items.len()>2048||self.slots.len()>128{return Err("Invalid planner bounds".into())}
 let all=self.nodes.iter().collect::<BTreeSet<_>>();for(k,v)in &self.weapon_nodes{if !["WeaponSet1","WeaponSet2","WeaponSet3"].contains(&k.as_str())||!unique(v)||v.iter().any(|n|!all.contains(n)){return Err("Invalid scoped allocation".into())}}
 let mut ids=BTreeSet::new();for i in &self.items{if i.id.parse::<u32>().ok().filter(|v|*v>0).is_none()||!ids.insert(i.id.as_str())||i.text.len()>65536||i.text.contains('\0'){return Err("Invalid item".into())}}
 for s in &self.slots{if !map_ok(&s.attributes){return Err("Invalid slot".into())}if let Some(id)=s.attributes.get("itemId"){if id!="0"&&!ids.contains(id.as_str()){return Err("Dangling item slot".into())}}}
 for g in &self.groups{if !map_ok(&g.attributes)||g.gems.len()>32||g.gems.iter().any(|m|!map_ok(m)){return Err("Invalid skill group".into())}}
 if self.tree_details.get("Socket").is_some_and(|v|v.iter().any(|m|m.get("itemId").is_some_and(|id|id!="0"&&!ids.contains(id.as_str())))){return Err("Dangling tree jewel".into())}
 if self.tree_details.len()>8||self.tree_details.values().any(|v|v.len()>2048||v.iter().any(|m|!map_ok(m))){return Err("Invalid tree details".into())}
 Ok(())}}
fn attr(n:Node,k:&str)->Option<String>{n.attribute(k).map(str::to_owned)}
fn attrs(n:Node)->BTreeMap<String,String>{n.attributes().map(|a|(a.name().to_owned(),a.value().to_owned())).collect()}
fn nodes(n:Node)->R<Vec<u32>>{let s=n.attribute("nodes").unwrap_or("");if s.is_empty(){return Ok(vec![])}s.split(',').map(|v|v.parse::<u32>().map_err(err)).collect()}
fn child<'a,'b>(n:Node<'a,'b>,tag:&str)->R<Option<Node<'a,'b>>>{let mut iter=n.children().filter(|c|c.has_tag_name(tag));let first=iter.next();if iter.next().is_some(){return Err(format!("Duplicate {tag}"))}Ok(first)}
fn choose<'a,'b>(n:Option<Node<'a,'b>>,tag:&str,active:&str)->R<(usize,Option<Node<'a,'b>>)> {let Some(n)=n else{return Ok((0,None))};let values=n.children().filter(|x|x.has_tag_name(tag)).collect::<Vec<_>>();let mut ids=BTreeSet::new();for v in &values{let id=v.attribute("id").ok_or("Missing set id")?;if !ids.insert(id){return Err("Duplicate set id".into())}}let selection=match n.attribute(active){None=>None,Some(id)=>Some(*values.iter().find(|v|v.attribute("id")==Some(id)).ok_or("Active set missing")?)};Ok((values.len(),selection))}
pub fn parse(input:&str)->R<Planner>{
 let input=input.trim().trim_start_matches('\u{feff}');if input.is_empty(){return Err("Empty planner".into())}
 let xml=if input.starts_with('<'){if input.len()>MAX_XML{return Err("XML too large".into())}input.to_owned()}else{if input.len()>MAX_CODE{return Err("Share code too large".into())}let compressed=URL_SAFE.decode(input).or_else(|_|URL_SAFE_NO_PAD.decode(input)).map_err(|_|"Invalid URL-safe base64 code")?;let mut out=Vec::new();flate2::read::ZlibDecoder::new(compressed.as_slice()).take((MAX_XML+1) as u64).read_to_end(&mut out).map_err(|_|"Invalid zlib stream")?;if out.len()>MAX_XML{return Err("Decompressed XML too large".into())}String::from_utf8(out).map_err(err)?};
 if xml.contains("<!DOCTYPE")||xml.contains("<!ENTITY"){return Err("DTD and entities prohibited".into())}
 let doc=Document::parse_with_options(&xml,roxmltree::ParsingOptions{allow_dtd:false,nodes_limit:150000,..Default::default()}).map_err(err)?;let root=doc.root_element();if !root.has_tag_name("PathOfBuilding2"){return Err("Expected PoE2 PathOfBuilding2 XML".into())}
 if doc.descendants().any(|n|n.ancestors().take(65).count()>64){return Err("XML nesting exceeds limit".into())}
 let b=child(root,"Build")?.ok_or("Missing Build")?;let level=b.attribute("level").map(|s|s.parse::<u8>().map_err(err)).transpose()?;
 let tree=child(root,"Tree")?;let specs=tree.map(|t|t.children().filter(|x|x.has_tag_name("Spec")).collect::<Vec<_>>()).unwrap_or_default();let idx=tree.and_then(|t|t.attribute("activeSpec")).map(|v|v.parse::<usize>().map_err(err)).transpose()?;let spec=idx.map(|i|i.checked_sub(1).and_then(|j|specs.get(j)).copied().ok_or("Active tree missing")).transpose()?;
 let (skill_set_count,ss)=choose(child(root,"Skills")?,"SkillSet","activeSkillSet")?;let item_root=child(root,"Items")?;let (item_set_count,is)=choose(item_root,"ItemSet","activeItemSet")?;
 let mut weapon_nodes:BTreeMap<String,Vec<u32>>=BTreeMap::new();let mut tree_details:BTreeMap<String,Vec<BTreeMap<String,String>>>=BTreeMap::new();if let Some(s)=spec{for tag in ["WeaponSet1","WeaponSet2","WeaponSet3"]{if let Some(n)=child(s,tag)?{weapon_nodes.insert(tag.into(),nodes(n)?);}}for (tag,inner) in [("Sockets","Socket"),("Overrides","VariantOverride"),("Overrides","AttributeOverride")]{if let Some(n)=child(s,tag)?{tree_details.insert(inner.into(),n.children().filter(|x|x.has_tag_name(inner)).map(attrs).collect());}}tree_details.insert("Spec".into(),vec![attrs(s)]);}
 let groups=ss.map(|s|s.children().filter(|x|x.has_tag_name("Skill")).map(|g|Group{attributes:attrs(g),gems:g.children().filter(|x|x.has_tag_name("Gem")).map(attrs).collect()}).collect()).unwrap_or_default();
 let slots:Vec<Slot>=is.map(|s|s.children().filter(|x|x.has_tag_name("Slot")).map(|n|Slot{attributes:attrs(n)}).collect()).unwrap_or_default();
 let mut wanted:BTreeSet<String>=slots.iter().filter_map(|s|s.attributes.get("itemId").cloned()).filter(|s|s!="0").collect();if let Some(v)=tree_details.get("Socket"){for s in v{if let Some(id)=s.get("itemId"){if id!="0"{wanted.insert(id.clone());}}}}
 let mut items=vec![];let mut seen=BTreeSet::new();if let Some(r)=item_root{for n in r.children().filter(|x|x.has_tag_name("Item")){let id=attr(n,"id").ok_or("Missing item id")?;if !seen.insert(id.clone()){return Err("Duplicate item ID".into())}if wanted.contains(&id){items.push(Item{id,text:n.text().unwrap_or("").to_owned()});}}}if wanted.iter().any(|id|!items.iter().any(|i|&i.id==id)){return Err("Missing selected item definition".into())}
 let p=Planner{digest:digest(xml.as_bytes()),level,class_name:attr(b,"className"),ascendancy:attr(b,"ascendClassName"),tree_version:spec.and_then(|n|attr(n,"treeVersion")),spec_index:idx,skill_set:ss.and_then(|n|attr(n,"id")),item_set:is.and_then(|n|attr(n,"id")),tree_count:specs.len(),skill_set_count,item_set_count,nodes:spec.map(nodes).transpose()?.unwrap_or_default(),weapon_nodes,tree_details,groups,items,slots};p.validate()?;Ok(p)
}
