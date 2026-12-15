import type {Profile,Monitor} from '../contract.ts';

export type Invoke = <T>(command:string,args?:Record<string,unknown>)=>Promise<T>;
export type CharacterCard = {
  id:string; revision:number; name:string; league:string|null; className:string|null;
  level:number|null; updatedAt:string; buildReference:string|null;
  planner:{digest:string;level:number|null;className:string|null;nodeCount:number;skillGroups:number;items:number}|null;
};
export type LibraryState =
  | {kind:'unavailable';reason:string}
  | {kind:'error';reason:string}
  | {kind:'ready';characters:CharacterCard[]};
export type ConnectionState =
  | {kind:'unavailable';reason:string}
  | {kind:'error';reason:string}
  | {kind:'ready';monitor:Monitor;ownsSelectedProfile:boolean};

// Native SQLite is authoritative. This adapter deliberately never reads the
// Stage 2F sample library, infers a build assignment, or substitutes level 1.
export function projectProfile(p:Profile):CharacterCard {
  const s=p.state, planner=s.planner;
  return {
    id:p.id,revision:p.revision,name:s.name,league:s.league,className:s.class_name,
    level:s.level,updatedAt:p.updated_at,buildReference:s.reference,
    planner:planner?{digest:planner.digest,level:planner.level,className:planner.class_name,
      nodeCount:planner.nodes.length,skillGroups:planner.groups.length,items:planner.items.length}:null
  };
}
export function desktopBridge(invoke:Invoke|undefined) {
  return {
    async library():Promise<LibraryState> {
      if(!invoke)return {kind:'unavailable',reason:'Native character service unavailable'};
      try {
        const profiles=await invoke<Profile[]>('list_profiles');
        return {kind:'ready',characters:profiles.map(projectProfile)};
      } catch(error) {
        return {kind:'error',reason:String(error)};
      }
    },
    async connection(selectedProfileId:string|null):Promise<ConnectionState> {
      if(!invoke)return {kind:'unavailable',reason:'Native monitoring service unavailable'};
      try {
        const monitor=await invoke<Monitor>('monitor_status');
        return {kind:'ready',monitor,ownsSelectedProfile:selectedProfileId!==null&&monitor.profile===selectedProfileId};
      } catch(error) {
        return {kind:'error',reason:String(error)};
      }
    }
  };
}
