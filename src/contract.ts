export type Planner={digest:string;level:number|null;class_name:string|null;ascendancy:string|null;tree_version:string|null;spec_index:number|null;skill_set:string|null;item_set:string|null;tree_count:number;skill_set_count:number;item_set_count:number;nodes:number[];weapon_nodes:Record<string,number[]>;groups:unknown[];items:unknown[];slots:unknown[]};
export type Character={name:string;league:string|null;class_name:string|null;level:number|null;reference:string|null;rewards:Record<string,string>;inventory:Record<string,number>;notes:string;planner:Planner|null};
export type Profile={id:string;revision:number;updated_at:string;state:Character};
export type Review={profile_id:string;revision:number;planner:Planner;reference_only?:boolean};
export type Observation={id:string;timestamp:string;kind:{kind:'level';character:string;class_name:string|null;level:number}|{kind:'area';area:string}};
export type Monitor={state:string;profile:string|null;resets:number;inserted:number;error:string|null};
export function blank(name:string):Character{return {name,league:null,class_name:null,level:null,reference:null,rewards:{},inventory:{},notes:'',planner:null}}
export function comparison(p:Profile,r:Review){if(p.id!==r.profile_id||p.revision!==r.revision)throw Error('Stale or different-profile review');return [
 {key:'level',before:p.state.level,after:r.planner.level,eligible:r.planner.level!==null,changed:p.state.level!==r.planner.level},
 {key:'class_name',before:p.state.class_name,after:r.planner.class_name,eligible:r.planner.class_name!==null,changed:p.state.class_name!==r.planner.class_name},
 {key:'planner',before:p.state.planner?.digest??null,after:r.planner.digest,eligible:true,changed:p.state.planner?.digest!==r.planner.digest}];}
export function eventEligibility(p:Profile,e:Observation):'review_only'|'manual_confirm'|'older'|'other_character'{if(e.kind.kind==='area')return 'review_only';if(e.kind.character!==p.state.name)return 'other_character';if(p.state.level!==null&&e.kind.level<p.state.level)return 'older';return 'manual_confirm'}
export function validLevel(input:string):number|null{if(input.trim()==='')return null;if(!/^\d{1,3}$/.test(input)||Number(input)<1||Number(input)>100)throw Error('Level must be 1–100 or blank');return Number(input)}
