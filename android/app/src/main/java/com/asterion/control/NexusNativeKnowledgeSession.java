package com.asterion.control;

import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;

/** A transient exact Native Knowledge record browser. The already-approved
 * Nexus lease grants only reading this immutable original, never executing
 * the contents. A single native handle retains the real opaque scan cursor. */
final class NexusNativeKnowledgeSession implements AutoCloseable {
    static final List<String> KINDS=List.of("objects","assertions","relations","mechanisms");
    record Selection(String kind,String id,String type,String digest){}
    record Page(String kind,List<Selection> records,JSONObject next,boolean complete){}
    record Expansion(List<Selection> records,boolean complete,int unresolvedReferences,int limitedRoots){}
    record Match(Selection selected,String actualMatchedFieldPreview){}
    record SearchPage(NexusKnowledgePredicate predicate,List<Match> matches,JSONObject next,boolean complete){}

    private final NexusOperationalLibraryClient.ReadLease scope;
    private final NexusOperationalLibraryClient.VerifiedSource source;
    private final ControlNativeCognition.Kernel kernel;
    private final CancellationSignal stop;
    private final long handle;
    private final String namespace,revision,profile;
    private final AtomicBoolean closed=new AtomicBoolean();
    private NexusNativeKnowledgeSession(NexusOperationalLibraryClient.ReadLease scope,NexusOperationalLibraryClient.VerifiedSource source,ControlNativeCognition.Kernel kernel,CancellationSignal stop,long handle,JSONObject identity)throws Exception{
        this.scope=scope;this.source=source;this.kernel=kernel;this.stop=stop;this.handle=handle;
        namespace=identity.getString("namespace");revision=identity.getString("revision");profile=identity.getString("profile");
    }
    static NexusNativeKnowledgeSession open(NexusOperationalLibraryClient.ReadLease scope,String item,String revision,CancellationSignal stop,ControlNativeCognition.Kernel kernel)throws Exception{
        var source=scope.read(item,revision,stop);long handle=0;boolean success=false;
        try{
            NexusLibraryProtocol.require("application/x-asterion".equals(source.item.mime),"Original native Asterion package required");
            // Exact staged bytes were verified by the active provider lease.
            // No host trust, callbacks, edit, compute, task or external authority.
            JSONObject opened=kernel.call(new JSONObject().put("operation","foundation.package.open").put("path",source.exactFile().getCanonicalPath()).put("options",new JSONObject().put("inspectUntrusted",true).put("compute",false).put("edit",false)));
            handle=opened.optLong("handle",0);
            NexusLibraryProtocol.require(handle>0&&Boolean.TRUE.equals(opened.opt("opened"))&&Boolean.FALSE.equals(opened.opt("computeGranted"))&&Boolean.FALSE.equals(opened.opt("editGranted")),"Read-only package handle required");
            JSONObject identity=kernel.call(new JSONObject().put("operation","foundation.package.request").put("handle",handle).put("request",new JSONObject().put("method","capabilities")));
            NexusLibraryProtocol.require("asterion.native/1".equals(identity.opt("protocol"))&&revision.equals(identity.opt("revision"))&&NexusLibraryProtocol.sha(revision)&&!identity.optString("namespace").isBlank()&&(!NexusOperationalLibraryProtocol.nativeRevision(source.item.type)||source.item.type.substring("native.".length()).equals(identity.opt("profile")))&&Boolean.FALSE.equals(identity.opt("compute"))&&Boolean.FALSE.equals(identity.opt("edit"))&&Boolean.FALSE.equals(identity.opt("tasks")),"Exact immutable native package identity required");
            scope.requireCurrent(stop);NexusNativeKnowledgeSession session=new NexusNativeKnowledgeSession(scope,source,kernel,stop,handle,identity);success=true;return session;
        }finally{if(!success){try{if(handle>0)kernel.call(new JSONObject().put("operation","foundation.package.close").put("handle",handle));}finally{source.close();}}}
    }
    String identity(){return profile+" · "+namespace+" · "+revision.substring(0,12);}
    boolean current(){return !closed.get()&&scope.current(stop);}
    private void check()throws Exception{if(closed.get())throw new SecurityException("Native Knowledge review ended");scope.requireCurrent(stop);source.exactFile();}
    private JSONObject query(String kind,JSONObject request)throws Exception{
        check();NexusLibraryProtocol.require(KINDS.contains(kind),"Reviewed native semantic record category required");
        long heap=ProjectSourceText.availableHeap(),output=Math.min(16L<<20,ProjectSourceText.readBudget(heap));
        if(output<4096)throw new IllegalStateException("E_RESOURCE: native record query output grant unavailable");
        JSONObject budget=new JSONObject().put("work",100_000_000L).put("read_bytes",64L<<20).put("output_bytes",output).put("memory_bytes",Math.min(256L<<20,heap/2)).put("depth",128).put("branches",100_000);
        JSONObject out=kernel.call(new JSONObject().put("operation","foundation.package.request").put("handle",handle).put("request",request.put("method","nativeQuery").put("namespace",namespace).put("revision",revision).put("kind",kind).put("budget",budget)));
        check();boolean partialTraversal="traverse".equals(request.opt("operation"))&&Boolean.FALSE.equals(out.opt("complete"))&&"traversal_limit".equals(out.opt("reason"))&&!out.has("namespace");NexusLibraryProtocol.require(revision.equals(out.opt("revision"))&&(namespace.equals(out.opt("namespace"))||partialTraversal)&&out.optJSONArray("records")!=null,"Native query receiver changed");return out;
    }
    private static Selection pin(String kind,JSONObject row)throws Exception{
        String id=row.getString("id");NexusLibraryProtocol.require(!id.isBlank(),"Actual native record ID required");
        return new Selection(kind,id,row.optString("type",""),ControlCognitiveTasks.requestSha256(row));
    }
    Page page(String kind,JSONObject cursor,int limit)throws Exception{
        if(limit<1||limit>16)throw new IllegalArgumentException("native record page extent");
        JSONObject request=new JSONObject().put("operation","scan").put("limit",limit);if(cursor!=null)request.put("cursor",new JSONObject(cursor.toString()));
        JSONObject out=query(kind,request);JSONArray rows=out.getJSONArray("records");List<Selection> pins=new ArrayList<>();Set<String> seen=new HashSet<>();
        NexusLibraryProtocol.require(rows.length()<=limit&&out.opt("complete") instanceof Boolean,"Exact native record page required");
        for(int i=0;i<rows.length();i++){Selection p=pin(kind,rows.getJSONObject(i));NexusLibraryProtocol.require(seen.add(p.id()),"Duplicate native record ID");pins.add(p);}
        boolean complete=out.getBoolean("complete");JSONObject next=out.optJSONObject("next");
        NexusLibraryProtocol.require(out.has("next")&&complete==out.isNull("next")&&(complete||next!=null&&kind.equals(next.opt("kind"))&&revision.equals(next.opt("revision"))&&(cursor==null||!next.toString().equals(cursor.toString()))),"Exact advancing native page cursor required");
        return new Page(kind,List.copyOf(pins),next==null?null:new JSONObject(next.toString()),complete);
    }
    /** The native index scans and evaluates the actual typed predicate.
     * Its opaque next cursor remains bound to the exact filter and lease.
     * An empty matched page is not proof of absence before completion. */
    SearchPage search(NexusKnowledgePredicate predicate,JSONObject cursor,int limit)throws Exception{
        if(predicate==null||limit<1||limit>64)throw new IllegalArgumentException("Native typed search page extent");
        String kind=predicate.kind();JSONObject request=new JSONObject().put("operation","scan").put("limit",limit).put("filter",predicate.filter());
        if(cursor!=null){NexusLibraryProtocol.require(kind.equals(cursor.opt("kind"))&&revision.equals(cursor.opt("revision"))&&NexusLibraryProtocol.sha(cursor.optString("query")),"Typed search cursor scope changed");request.put("cursor",new JSONObject(cursor.toString()));}
        JSONObject out=query(kind,request);JSONArray rows=out.getJSONArray("records");List<Match> matches=new ArrayList<>();Set<String> seen=new HashSet<>();
        NexusLibraryProtocol.require(rows.length()<=limit&&out.opt("complete") instanceof Boolean,"Exact native filtered page required");
        for(int i=0;i<rows.length();i++){JSONObject record=rows.getJSONObject(i);Selection selected=pin(kind,record);NexusLibraryProtocol.require(seen.add(selected.id()),"Duplicate exact native filtered record");
            Object value=predicate.field(record);String shown=value instanceof String?(String)value:value.toString();int end=Math.min(shown.length(),200);if(end>0&&end<shown.length()&&Character.isHighSurrogate(shown.charAt(end-1)))end--;
            matches.add(new Match(selected,shown.substring(0,end)+(end<shown.length()?"…":"")));
        }
        boolean complete=out.getBoolean("complete");JSONObject next=out.optJSONObject("next");
        NexusLibraryProtocol.require(out.has("next")&&complete==out.isNull("next")&&(complete||next!=null&&kind.equals(next.opt("kind"))&&revision.equals(next.opt("revision"))&&NexusLibraryProtocol.sha(next.optString("query"))&&(cursor==null||next.optString("query").equals(cursor.optString("query"))&&!next.toString().equals(cursor.toString()))),"Exact advancing filter-bound native cursor required");
        return new SearchPage(predicate,List.copyOf(matches),next==null?null:new JSONObject(next.toString()),complete);
    }
    JSONObject exact(Selection selected)throws Exception{
        JSONObject response=query(selected.kind(),new JSONObject().put("operation","get").put("id",selected.id()));JSONArray rows=response.getJSONArray("records");
        NexusLibraryProtocol.require(Boolean.TRUE.equals(response.opt("complete"))&&rows.length()==1,"Selected native record no longer available");
        JSONObject row=rows.getJSONObject(0);NexusLibraryProtocol.require(selected.equals(pin(selected.kind(),row)),"Selected native record identity or digest changed");return row;
    }
    /** One-hop graph discovery comes from the actual native immutable
     * relation index. A traversal projection is not itself the canonical
     * complete relation; reread and match it before exposing any endpoint. */
    private static String key(Selection s){return s.kind()+"\n"+s.id();}
    private JSONObject getExact(String kind,String id)throws Exception{
        JSONObject response=query(kind,new JSONObject().put("operation","get").put("id",id));JSONArray rows=response.getJSONArray("records");NexusLibraryProtocol.require(Boolean.TRUE.equals(response.opt("complete"))&&rows.length()<=1,"Exact native endpoint record response required");
        if(rows.length()==0)return null;JSONObject row=rows.getJSONObject(0);NexusLibraryProtocol.require(id.equals(row.opt("id")),"Native endpoint record identity changed");return row;
    }
    private static JSONObject relationBody(JSONObject row)throws Exception{
        JSONObject body=row.optJSONObject("payload");if(body==null)body=row;JSONObject projection=new JSONObject(body.toString()).put("id",row.getString("id"));NexusLibraryProtocol.require(projection.optJSONObject("ports")!=null,"Actual native relation named ports required");return projection;
    }
    private static void endpoints(Object value,Set<String> ids,int[] unresolved){
        if(value instanceof String id){if(id.isBlank())unresolved[0]++;else ids.add(id);}
        else if(value instanceof JSONObject obj){Object id=obj.opt("object");if(id instanceof String text&&!text.isBlank())ids.add(text);else unresolved[0]++;}
        else if(value instanceof JSONArray rows){for(int i=0;i<rows.length();i++){Object direct=rows.opt(i);if(direct instanceof JSONArray)unresolved[0]++;else endpoints(direct,ids,unresolved);}}
        else unresolved[0]++;
    }
    private static Set<String> endpointIds(JSONObject projection,int[] unresolved)throws Exception{
        Set<String> ids=new java.util.LinkedHashSet<>();JSONObject ports=projection.getJSONObject("ports");for(var keys=ports.keys();keys.hasNext();)endpoints(ports.get(keys.next()),ids,unresolved);return ids;
    }
    private boolean localId(String id){return id.startsWith(namespace+":")&&id.substring(namespace.length()+1).matches("[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}");}
    private static void remember(java.util.Map<String,Selection> selections,Selection s)throws Exception{Selection old=selections.putIfAbsent(key(s),s);NexusLibraryProtocol.require(old==null||old.equals(s),"Original related record changed");}
    Expansion linked(List<Selection> selected)throws Exception{
        check();if(selected.isEmpty())throw new IllegalArgumentException("Select actual graph records first");
        java.util.Map<String,Selection> found=new java.util.LinkedHashMap<>();Set<String> original=new HashSet<>();Set<String> endpointIds=new java.util.LinkedHashSet<>();Set<String> inspectedRelations=new HashSet<>();int[] unresolved={0};int limited=0,roots=0;
        for(Selection chosen:selected){JSONObject row=exact(chosen);original.add(key(chosen));if("relations".equals(chosen.kind())){roots++;if(inspectedRelations.add(chosen.id()))endpointIds.addAll(endpointIds(relationBody(row),unresolved));continue;}
            if(!"objects".equals(chosen.kind()))continue;roots++;
            JSONObject traversal=query("relations",new JSONObject().put("operation","traverse").put("id",chosen.id()).put("depth",1).put("limit",32));JSONArray rows=traversal.getJSONArray("records");NexusLibraryProtocol.require(rows.length()<=32&&traversal.opt("complete") instanceof Boolean,"Actual native graph traversal result required");if(!traversal.getBoolean("complete"))limited++;
            for(int i=0;i<rows.length();i++){JSONObject projection=rows.getJSONObject(i);String id=projection.getString("id");if(!localId(id))throw new SecurityException("Foreign relation in immutable graph response");JSONObject full=getExact("relations",id);NexusLibraryProtocol.require(full!=null&&ControlCognitiveTasks.requestSha256(relationBody(full)).equals(ControlCognitiveTasks.requestSha256(projection)),"Native traversal relation projection differs from original");
                int[] unknown={0};Set<String> ports=endpointIds(projection,unknown);NexusLibraryProtocol.require(ports.contains(chosen.id()),"Native traversal relation does not bind to selected original object");remember(found,pin("relations",full));if(inspectedRelations.add(id)){unresolved[0]+=unknown[0];endpointIds.addAll(ports);}
            }
        }
        if(roots==0)throw new IllegalArgumentException("Select an original object or relation to discover actual linked records");
        for(String id:endpointIds){check();if(!localId(id)){unresolved[0]++;continue;}JSONObject object=getExact("objects",id);if(object==null){unresolved[0]++;continue;}remember(found,pin("objects",object));}
        for(String k:original)found.remove(k);check();return new Expansion(List.copyOf(found.values()),unresolved[0]==0&&limited==0,unresolved[0],limited);
    }
    JSONObject ask(List<Selection> selected,String question,NexusOperationalAcquisition.Reasoner reasoner)throws Exception{
        check();if(selected.isEmpty()||question==null||question.isBlank())throw new IllegalArgumentException("selected record and original question required");
        JSONArray admitted=new JSONArray(),recordReceipts=new JSONArray();Set<String> roots=new HashSet<>();long bytes=0;
        for(Selection chosen:selected){JSONObject record=exact(chosen);
            // Keep one exact typed original-record source, not a prose
            // prefix joined to JSON (which is invisible to native structured
            // source reasoning). The provenance wrapper is not itself a
            // package assertion, independent measurement or execution grant.
            String text=new JSONObject().put("schema","asterion.control.reviewed-nexus-native-record/1").put("actualPackageItemId",source.item.id).put("actualOriginalPackageSha256",source.item.sha)
                .put("actualOriginalNamespace",namespace).put("actualOriginalPackageRevision",revision).put("actualOriginalProfile",profile).put("actualOriginalRecordCategory",chosen.kind())
                .put("actualOriginalRecordId",chosen.id()).put("actualOriginalRecordDigest",chosen.digest()).put("actualOriginalNativeRecord",record)
                .put("contentExecutionAuthorized",false).put("separateRetentionAuthorized",false).put("wholePackageUnderstood",false).put("externalEffectsAuthorized",false).toString(2);
            byte[] data=text.getBytes(StandardCharsets.UTF_8);bytes=Math.addExact(bytes,data.length);ProjectSourceText.admitWholeSource(bytes);
            String hash=NexusLibraryProtocol.hash(data),root="reviewed-nexus-record:"+NexusLibraryProtocol.hash((source.item.id+"\n"+revision+"\n"+chosen.kind()+"\n"+chosen.digest()).getBytes(StandardCharsets.UTF_8));java.util.Arrays.fill(data,(byte)0);
            NexusLibraryProtocol.require(roots.add(root),"Duplicate reviewed native record selection");
            admitted.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",hash).put("kind","document").put("text",text).put("label","Nexus immutable "+chosen.kind()+" record "+chosen.id()));
            recordReceipts.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",hash).put("recordKind",chosen.kind()).put("recordId",chosen.id()).put("recordDigest",chosen.digest()).put("exactPackageSha256",source.item.sha));
        }
        String id="nexus-records-"+UUID.randomUUID();JSONObject request=new JSONObject().put("operation","cognition.interact").put("text",question).put("language","auto").put("objectiveId",id).put("requestId",id).put("conversation_id",id).put("project","Control").put("reviewedSources",admitted);
        JSONObject result=reasoner.ask(request,()->!current());check();
        JSONObject reviewed=result.optJSONObject("reviewedEvidence"),grounding=result.optJSONObject("grounding");JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");
        NexusLibraryProtocol.require("volatile-history-disabled".equals(result.opt("retention"))&&reviewed!=null&&reviewed.optInt("sourcesIntegrated")==admitted.length()&&receipts!=null&&receipts.length()==admitted.length()&&grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")),"Actual transient native selected record reasoning required");
        Set<String> seen=new HashSet<>();for(int i=0;i<receipts.length();i++){JSONObject actual=receipts.getJSONObject(i);boolean matched=false;for(int j=0;j<recordReceipts.length();j++){JSONObject expected=recordReceipts.getJSONObject(j);if(expected.getString("sourceRoot").equals(actual.opt("sourceRoot"))&&revision.equals(actual.opt("sourceRevision"))&&expected.getString("sourceSha256").equals(actual.opt("sourceSha256"))){matched=seen.add(expected.getString("sourceRoot"));break;}}NexusLibraryProtocol.require(matched,"Exact selected native record receipt changed");}
        return new JSONObject().put("schema","asterion.control.nexus-native-record-understanding/1").put("sourceReceipt",source.evidence()).put("actualSelectedRecordReceipts",recordReceipts).put("nativeResult",result).put("wholePackageUnderstood",false).put("contentExecutionAuthorized",false).put("separateRetentionAuthorized",false).put("externalEffectsAuthorized",false);
    }
    void cancelNative(){if(closed.get())return;try{kernel.call(new JSONObject().put("operation","foundation.package.cancel").put("handle",handle));}catch(Exception ignored){}}
    @Override public void close(){if(!closed.compareAndSet(false,true))return;try{kernel.call(new JSONObject().put("operation","foundation.package.close").put("handle",handle));}catch(Exception ignored){}finally{source.close();}}
}
