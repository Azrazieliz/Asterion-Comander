// Local module Worker, no host filesystem, network or ambient service request.
import {createRevisionWorkspace,studyObservedRevisions,openObservedRevisionWorkspace} from './revision-program.mjs';
let session=null;
self.onmessage=({data})=>{try{
 let result;if(data.type==='open'){if(session!==null)throw Error('E_CONFLICT: already opened');const candidate=createRevisionWorkspace(data.input,data.options);session=candidate;result={...session.read(),receipt:session.initialReceipt};}
 else if(data.type==='study'){result=studyObservedRevisions(data.observations,data.options);}
 else if(data.type==='open-observed'){if(session!==null)throw Error('E_CONFLICT: already opened');const c=openObservedRevisionWorkspace(data.input,data.observations,data.options);session=c.workspace;result={...session.read(),receipt:session.initialReceipt,study:c.study};}
 else if(data.type==='revise'){if(!session)throw Error('E_STATE: not opened');result=session.change(data.baseRevision,data.edits);}
 else if(data.type==='read'){if(!session)throw Error('E_STATE: not opened');result=session.read();}else throw Error('E_INPUT: unknown local revision request');
 self.postMessage({id:data.id,ok:true,result});
}catch(error){self.postMessage({id:data.id,ok:false,error:String(error.message)});}};
