import type {Character,Profile} from './contract.ts';
export type HistorySummary={name:string;league:string|null;level:number|null;origin_profile:string;current_revision:number;revisions:number;planners:number;pending:number;applied:number;dismissed:number;checksum:string};
export type RevisionEntry={revision:number;source:string;evidence:string;observed_at:string;name:string;level:number|null};
export type RevisionPage={profile_id:string;current_revision:number;entries:RevisionEntry[];next_before:number|null};
export type RevisionPreview={profile_id:string;current_revision:number;target:number;current:Character;prior:Character;source:string;observed_at:string};
const show=(v:unknown)=>v===null?'Unknown':typeof v==='string'?v||'(empty)':JSON.stringify(v,null,2);
const fields=['name','league','class_name','level','reference','rewards','inventory','notes','planner'] as const;
export function changedFields(v:RevisionPreview):string[]{return fields.filter(k=>JSON.stringify(v.current[k])!==JSON.stringify(v.prior[k]))}
export function previewText(v:RevisionPreview,p:Profile,target:number):string{
 if(v.profile_id!==p.id||v.current_revision!==p.revision||v.target!==target)throw Error('Stale or different-profile restoration preview');
 const changes=changedFields(v);
 const lines=[`Revision ${v.current_revision} → ${v.target} (restored as a new revision)`,`Historical source: ${v.source} · ${v.observed_at}`];
 for(const k of fields){
  if(!changes.includes(k))continue;
  const a=v.current[k],b=v.prior[k];
  if(k==='planner'){
   const describe=(p:Character['planner'])=>p===null?'None':`Source digest ${p.digest}; level ${p.level??'unknown'}; ${p.nodes.length} nodes, ${p.groups.length} skill groups, ${p.items.length} items`;
   const keys=new Set([...Object.keys(v.current.planner??{}),...Object.keys(v.prior.planner??{})]);
   const changed=[...keys].filter(k=>JSON.stringify((v.current.planner as unknown as Record<string,unknown>|null)?.[k])!==JSON.stringify((v.prior.planner as unknown as Record<string,unknown>|null)?.[k]));
   lines.push(`planner: ${describe(v.current.planner)} → ${describe(v.prior.planner)}\nChanged planner properties: ${changed.join(', ')}`);
  }else lines.push(`${k}:\n  Current: ${show(a)}\n  Historical: ${show(b)}`);
 }
 if(!changes.length)lines.push('No field differences. Restoration still records an explicit new revision.');
 lines.push('Pending and processed observations are not rewound. Unsaved form edits are not part of this comparison.');
 return lines.join('\n\n');
}
export function summaryText(s:HistorySummary):string{return `Character: ${s.name} (${s.origin_profile.slice(0,8)})\nLeague: ${s.league??'Unknown'}\nLevel: ${s.level??'Unknown'}\nRevisions: ${s.revisions} (current ${s.current_revision})\nUnique planners: ${s.planners}\nObservations: ${s.pending} pending, ${s.applied} applied, ${s.dismissed} dismissed\nChecksum: ${s.checksum}\nCreates an independent profile; no existing profile is overwritten or monitoring started.`;}
