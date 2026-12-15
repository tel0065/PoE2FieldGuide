import {test} from 'node:test';
import assert from 'node:assert/strict';
import {blank} from '../src/contract.ts';
import {desktopBridge,projectProfile} from '../src/desktop/native-library.ts';

const profile={id:'a'.repeat(32),revision:7,updated_at:'2026-12-15T00:00:00Z',state:blank('Unknown')};
test('desktop library preserves unknown state and independent identity',()=>{
  const card=projectProfile(profile);
  assert.equal(card.id,profile.id);assert.equal(card.revision,7);
  assert.equal(card.level,null);assert.equal(card.league,null);assert.equal(card.className,null);
  assert.equal(card.buildReference,null);assert.equal(card.planner,null);
});
test('saved planner is distinct from recorded character level',()=>{
  const p={...profile,state:{...profile.state,level:14,planner:{digest:'b'.repeat(64),level:12,class_name:'Duelist',nodes:[1,2],groups:[],items:[]}}};
  const card=projectProfile(p);
  assert.equal(card.level,14);assert.equal(card.planner.level,12);assert.equal(card.planner.nodeCount,2);
  assert.equal(card.className,null);
});
test('library queries actual native service, preserves empty state and never seeds examples',async()=>{
  const calls=[];const bridge=desktopBridge(async cmd=>{calls.push(cmd);return [];});
  assert.deepEqual(await bridge.library(),{kind:'ready',characters:[]});
  assert.deepEqual(calls,['list_profiles']);
  const other={...profile,id:'b'.repeat(32)};
  const result=await desktopBridge(async()=>[profile,other]).library();
  assert.equal(result.kind,'ready');assert.deepEqual(result.characters.map(c=>c.id),[profile.id,other.id]);
});
test('unavailable bridge and native failure are not a successful empty library',async()=>{
  assert.equal((await desktopBridge(undefined).library()).kind,'unavailable');
  assert.equal((await desktopBridge(async()=>{throw Error('Database unavailable')}).library()).kind,'error');
});
test('monitor remains attributed to its real owner rather than selected character',async()=>{
  const status={state:'monitoring',profile:profile.id,resets:0,inserted:3,error:null};
  const bridge=desktopBridge(async cmd=>{assert.equal(cmd,'monitor_status');return status;});
  assert.equal((await bridge.connection(profile.id)).ownsSelectedProfile,true);
  assert.equal((await bridge.connection('b'.repeat(32))).ownsSelectedProfile,false);
  assert.equal((await bridge.connection(null)).ownsSelectedProfile,false);
  assert.equal((await desktopBridge(undefined).connection(null)).kind,'unavailable');
});
