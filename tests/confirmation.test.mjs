import {test} from 'node:test';
import assert from 'node:assert/strict';
import {confirmAction} from '../src/confirmation.ts';

class Element extends EventTarget {
  constructor(doc, tag) { super(); this.doc=doc; this.tag=tag; this.children=[]; this.open=false; this.isConnected=false; this.attributes={}; }
  append(...children) { this.children.push(...children); for(const child of children) { child.parent=this; child.isConnected=true; } }
  setAttribute(k,v) { this.attributes[k]=v; }
  focus() { this.doc.activeElement=this; }
  showModal() { if(this.doc.failOpen) throw Error('unavailable'); this.open=true; }
  close() { this.open=false; this.dispatchEvent(new Event('close')); }
  remove() { this.isConnected=false; if(this.parent) this.parent.children=this.parent.children.filter(c=>c!==this); }
  click() { this.dispatchEvent(new Event('click')); }
}
function fixture({unsupported=false,failOpen=false}={}) {
  const doc={failOpen,createElement(tag){const e=new Element(this,tag);if(unsupported&&tag==='dialog')e.showModal=undefined;return e;}};
  doc.body=doc.createElement('body');
  const origin=doc.createElement('button');doc.body.append(origin);origin.focus();
  const modal=()=>doc.body.children.find(e=>e.tag==='dialog');
  return {doc,origin,modal,buttons:()=>modal().children[2].children};
}
const options={title:'Confirm',message:'Profile A / level 12 to 13',approve:'Apply level'};
test('confirmation remains pending until explicit approval',async()=>{
  const f=fixture();let settled=false;
  const p=confirmAction(options,f.doc).then(v=>{settled=true;return v;});
  await Promise.resolve();assert.equal(settled,false);
  assert.equal(f.modal().open,true);assert.equal(f.modal().attributes['aria-labelledby'],'confirmation-title');
  assert.equal(f.modal().children[1].textContent,options.message);assert.equal(f.doc.activeElement,f.buttons()[0]);
  f.buttons()[1].click();assert.equal(await p,true);assert.equal(f.modal(),undefined);assert.equal(f.doc.activeElement,f.origin);
});
test('Cancel does not approve',async()=>{
  const f=fixture();const p=confirmAction(options,f.doc);f.buttons()[0].click();assert.equal(await p,false);assert.equal(f.modal(),undefined);
});
test('Escape is default-safe and does not approve',async()=>{
  const f=fixture();const p=confirmAction(options,f.doc);const event=new Event('cancel',{cancelable:true});f.modal().dispatchEvent(event);assert.equal(event.defaultPrevented,true);assert.equal(await p,false);
});
test('unexpected close never approves',async()=>{
  const f=fixture();const p=confirmAction(options,f.doc);f.modal().close();assert.equal(await p,false);assert.equal(f.modal(),undefined);
});
test('unsupported or failed modal fails closed and releases lock',async()=>{
  for(const opt of [{unsupported:true},{failOpen:true}]){const f=fixture(opt);assert.equal(await confirmAction(options,f.doc),false);assert.equal(f.modal(),undefined);}
  const f=fixture();const p=confirmAction(options,f.doc);f.buttons()[1].click();assert.equal(await p,true);
});
test('overlapping requests cannot approve or replace active prompt',async()=>{
  const f=fixture();const p=confirmAction(options,f.doc);const first=f.modal();assert.equal(await confirmAction(options,f.doc),false);assert.equal(f.modal(),first);f.buttons()[0].click();assert.equal(await p,false);
});
