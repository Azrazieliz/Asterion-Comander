package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import javax.crypto.Cipher;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;
import java.io.File;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.channels.FileLock;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.LinkOption;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.security.MessageDigest;
import java.text.Normalizer;
import java.util.ArrayList;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.PriorityQueue;
import java.util.Set;
import java.util.TreeSet;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/** Control-owned cognition. Nexus remains authoritative for Library originals.
 *
 * Sources are immutable. Each record has alternative evidence paths: a path is
 * a conjunction of source_ids and record_ids; paths are alternatives. Deletion
 * removes invalid paths to a fixed point, then rebuilds all derived indexes,
 * conflict/supersession state and experiential affect. No plaintext index,
 * journal, backup or duplicate source corpus is written.
 *
 * Commits are authenticated encrypted snapshots replaced atomically after
 * fsync. A rejected or truncated snapshot fails closed and is never silently
 * replaced by an empty store. File and JVM locks prevent lost updates across
 * surface instances. Host supplies an AndroidKeyStore-backed key in production.
 * Large source text is separately authenticated and paged. The incremental
 * backend retains immutable encrypted extents under an atomic authenticated
 * manifest, so ordinary metadata updates do not copy all source material.
 * Record metadata remains an in-memory working set, not a semantic index.
 */
public final class ControlCognitiveStore {
    private static final byte[] MAGIC={'A','C','O','G','V','1',0,0};
    private static final byte[] AAD="Asterion.Control.Cognition.v1".getBytes(StandardCharsets.UTF_8);
    private static final ConcurrentHashMap<String,Object> JVM_LOCKS=new ConcurrentHashMap<>();
    private static final Set<String> EPISTEMIC=Set.of("fact","observation","inference","hypothesis","unknown");
    private static final Set<String> SOURCE_KINDS=Set.of("conversation","project","task","device","knowledge","owner_decision");
    private final Path directory,snapshotFile,lockFile;
    private final SecretKey key;
    private final Object processLock;
    private final boolean incrementalPages;

    public ControlCognitiveStore(File directory,SecretKey key) throws Exception {
        this(directory,key,false);
    }

    /** Enable incremental source-page persistence. Existing V1/V2 state is read
     * unchanged and migrates only during the next successful transaction. Once
     * a store is V3, every constructor preserves that storage transaction. */
    public ControlCognitiveStore(File directory,SecretKey key,boolean incrementalPages) throws Exception {
        this.incrementalPages=incrementalPages;
        if(directory==null||key==null||!"AES".equalsIgnoreCase(key.getAlgorithm()))
            throw new IllegalArgumentException("cognition_requires_directory_and_AES_key");
        this.directory=directory.getCanonicalFile().toPath();this.key=key;
        Files.createDirectories(this.directory);
        this.snapshotFile=this.directory.resolve("cognition.v1.sealed");
        this.lockFile=this.directory.resolve("cognition.lock");
        this.processLock=JVM_LOCKS.computeIfAbsent(this.directory.toString(),unused->new Object());
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                removeAbandonedStages();
                // Never delete an extent until a valid authenticated root has
                // proved that no committed source refers to it.
                Image image=load();
                // Establish a rollback root before the first incremental
                // transaction can name an external source extent. A power loss
                // during that first transaction then has an authenticated
                // empty root, rather than an ambiguous missing manifest.
                if(incrementalPages&&Files.notExists(snapshotFile,LinkOption.NOFOLLOW_LINKS)){
                    persist(image,copy(image.data));image=load();
                }
                if(Files.exists(snapshotFile,LinkOption.NOFOLLOW_LINKS))collectUnreferencedPages(image.pages.values());
            }
        }
    }

    /** Trusted host boundary. Facts/authorization are never inferred from affect. */
    public JSONObject apply(String kind,JSONObject payload,String scope) throws Exception {
        if(kind==null||payload==null||scope==null)throw new IllegalArgumentException("invalid_cognitive_event");
        if("conversation.delete".equals(kind))return deleteConversation(payload.getString("id"));
        if("source.delete".equals(kind))return deleteSource(payload.getString("id"));
        if("memory.forget".equals(kind))return forgetMemory(payload.getString("id"));
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                Image image=load();JSONObject before=image.data,next=copy(before);
                long now=System.currentTimeMillis();
                assertLiveScope(next,scope);
                JSONArray affected=new JSONArray();
                switch(kind) {
                    case "source.put": affected.put(putSource(next,payload,scope,now));break;
                    case "memory.put": affected.put(putRecord(image,next,payload,scope,now,"memory"));break;
                    case "world.observe": affected.put(putRecord(image,next,payload,scope,now,"world"));break;
                    case "experience": affected.put(putRecord(image,next,payload,scope,now,"experience"));break;
                    case "preferences": {
                        JSONObject p=next.getJSONObject("preferences");
                        for(Iterator<String> it=payload.keys();it.hasNext();) {
                            String name=it.next();
                            if(!Set.of("quiet","visible","initiative","voice","sensors").contains(name))
                                throw new IllegalArgumentException("unsupported_presence_preference");
                            // Preferences are host-authorized controls, not personality inference.
                            p.put(name,payload.get(name));
                        }
                        break;
                    }
                    case "time.advance": break;
                    default:throw new IllegalArgumentException("unsupported_cognitive_event:"+kind);
                }
                pruneUnsupported(next,now);
                reconcile(next);
                return commit(image,next,kind,scope,affected,now);
            }
        }
    }

    /** A full owner snapshot explicitly requests all originals, unlike recall. */
    public JSONObject snapshot() throws Exception {return snapshot(true);}

    /** Same revision, retention, record ordering and raw sourceSpan references
     * as a full snapshot, without decrypting paged source text or hydrating
     * spans. For host checks, not a redacted export: records can contain text. */
    public JSONObject metadataSnapshot() throws Exception {return snapshot(false);}

    /** Read one immutable source for a host-side revision or equality check. */
    JSONObject sourceSnapshot(String id)throws Exception{
        if(id==null||id.isBlank())throw new IllegalArgumentException("source_id_required");
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                Image image=liveImage();JSONObject source=image.data.getJSONObject("sources").optJSONObject(id);
                if(source!=null)image.materialize(source);
                return source;
            }
        }
    }

    private JSONObject snapshot(boolean full) throws Exception {
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                Image image=liveImage();JSONObject out=image.data;
                JSONObject sources=out.getJSONObject("sources");
                if(full){
                    for(String id:image.pages.keySet())image.materialize(sources.getJSONObject(id));
                }else{
                    out.put("metadata_only",true);
                    for(String id:keys(sources)){
                        JSONObject source=sources.getJSONObject(id);
                        if(source.has("text")||image.pages.containsKey(id)){
                            source.put("text_length_utf16",image.length(source));source.remove("text");
                        }
                    }
                }
                // The accepted registry contains signed evidence identities and
                // executable bodies. Ordinary memory snapshots do not export it.
                out.remove("acceptedMechanisms");
                JSONObject affect=ControlAffect.derive(values(out.getJSONObject("records")),System.currentTimeMillis());
                out.put("affect",affect).put("personality",affect.getJSONObject("personality"));
                out.put("memory",filtered(image,"memory",full));
                out.put("world",filtered(image,"world",full));
                out.put("storage_backend",image.incremental?"encrypted_incremental_source_pages":image.pages.isEmpty()?"encrypted_atomic_working_set":"encrypted_atomic_source_pages");
                return out;
            }
        }
    }

    /** Exact lexical retrieval. Restrict the scope before resolving any source
     * passages, rank detached metadata, and expand provenance only for winners.
     * No plaintext index is retained in another instance after deletion. */
    public JSONArray recall(String query,String project,int limit) throws Exception {
        if(query==null||project==null||limit<1)throw new IllegalArgumentException("invalid_recall_request");
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                Image image=liveImage();JSONObject records=image.data.getJSONObject("records");
                Set<String> terms=tokens(query);
                LiteralQuery literal=terms.isEmpty()&&!Normalizer.normalize(query,Normalizer.Form.NFKC).isBlank()
                    ?new LiteralQuery(query.strip()):null;
                Comparator<JSONObject> order=Comparator.comparingDouble((JSONObject r)->r.optDouble("relevance")).reversed()
                    .thenComparing(Comparator.comparingLong((JSONObject r)->r.optLong("created_ms")).reversed())
                    .thenComparing(r->r.optString("id"));
                PriorityQueue<JSONObject> best=new PriorityQueue<>(order.reversed());
                for(String id:keys(records)){
                    JSONObject row=records.getJSONObject(id);
                    if(!row.optBoolean("active",true)||"experience".equals(row.optString("category")))continue;
                    String p=row.optString("project","General");
                    if(!"*".equals(project)&&!p.equals(project)&&!p.equals("General"))continue;
                    double lexical=0;
                    if(literal!=null){
                        if(!literal.matches(image,row))continue;
                        lexical=1;
                    }else if(!terms.isEmpty()){
                        int shared=overlap(image,row,terms);if(shared==0)continue;
                        lexical=(double)shared/terms.size();
                    }
                    double relevance=lexical+(p.equals(project)?0.2:0)+0.1*row.optDouble("importance",0.5);
                    best.add(new JSONObject().put("id",id).put("created_ms",row.optLong("created_ms")).put("relevance",relevance));
                    if(best.size()>limit)best.remove();
                }
                List<JSONObject> selected=new ArrayList<>(best);selected.sort(order);
                JSONArray result=new JSONArray();
                for(JSONObject score:selected){
                    JSONObject row=copy(records.getJSONObject(score.getString("id"))).put("relevance",score.getDouble("relevance"));
                    row.put("evidence",evidence(image,row));result.put(hydrate(image,row));
                }
                return result;
            }
        }
    }

    // A symbol-only query such as ≤ is not a request to browse every record.
    // Match its exact UTF-16 sequence, carrying only the matched prefix across
    // authenticated pages (including a surrogate pair split across a page).
    private static final class LiteralQuery {
        private final String needle;
        private final int[] prefix;
        LiteralQuery(String needle){
            this.needle=needle;prefix=new int[needle.length()];
            for(int i=1;i<needle.length();i++)prefix[i]=advance(prefix[i-1],needle.charAt(i));
        }
        private int advance(int matched,char unit){
            while(matched>0&&needle.charAt(matched)!=unit)matched=prefix[matched-1];
            return needle.charAt(matched)==unit?matched+1:0;
        }
        boolean matches(Image image,JSONObject row)throws Exception{
            JSONObject span=row.optJSONObject("sourceSpan");
            String text=row.optString("text"),subject=row.optString("subject");
            if(text.contains(needle)||row.optString("predicate").contains(needle)||row.optString("project").contains(needle)
                ||(!passageValue(row,span)&&row.optString("value").contains(needle)))return true;
            if(subject.contains(needle)&&!subject.equals(defaultSubject(text,span)))return true;
            if(span==null)return false;
            int start=span.getInt("start"),end=span.getInt("end"),matched=0;
            if(needle.length()>end-start)return false;
            JSONObject source=spanSource(image,span);
            while(start<end){
                int stop=start+Math.min(PAGE_UNITS-start%PAGE_UNITS,end-start);
                String block=image.text(source,start,stop);
                for(int i=0;i<block.length();i++){
                    matched=advance(matched,block.charAt(i));
                    if(matched==needle.length())return true;
                }
                start=stop;
            }
            return false;
        }
    }

    private static int overlap(Image image,JSONObject row,Set<String> terms)throws Exception{
        Set<String> missing=new HashSet<>(terms);
        JSONObject span=row.optJSONObject("sourceSpan");
        // A lazy passage value is a locator, not prose. Score the actual
        // passage below, never the serialized offsets, digest or field names.
        String value=passageValue(row,span)?"":row.optString("value");
        missing.removeAll(tokens(row.optString("text")+" "+row.optString("subject")+" "+row.optString("predicate")+
            " "+value+" "+row.optString("project")));
        if(span!=null&&!missing.isEmpty()){
            JSONObject source=spanSource(image,span);
            int end=span.getInt("end");StringBuilder carry=new StringBuilder();
            // Split at stable separators, never inside a Unicode token. Include
            // nonbreaking spaces so typographic text stays page-local too.
            for(int start=span.getInt("start");start<end&&!missing.isEmpty();){
                int stop=start+Math.min(PAGE_UNITS-start%PAGE_UNITS,end-start);
                String block=image.text(source,start,stop);int split=block.length();
                if(stop<end)while(split>0){
                    char c=block.charAt(split-1);
                    if(Character.isWhitespace(c)||Character.isSpaceChar(c)||",;:()[]{}".indexOf(c)>=0)break;
                    split--;
                }
                if(split>0){
                    carry.append(block,0,split);missing.removeAll(tokens(carry.toString()));carry.setLength(0);
                }
                carry.append(block,split,block.length());start=stop;
            }
        }
        return terms.size()-missing.size();
    }

    /** Removes content, dependent paths, retrieval, events and experiential state.
     * Independent task/Knowledge sources survive only explicit retention authority.
     * Tombstones prevent stale writers from resurrecting a deleted conversation. */
    public JSONObject deleteConversation(String conversationId) throws Exception {return deleteConversation(conversationId,null);}

    JSONObject deleteConversation(String conversationId,EvidenceRemoval observer) throws Exception {
        if(conversationId==null||conversationId.isBlank())throw new IllegalArgumentException("invalid_conversation_id");
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                Image image=load();JSONObject before=image.data,next=copy(before),sources=next.getJSONObject("sources");
                String digest=sha256(conversationId);
                next.getJSONObject("tombstones").put(digest,System.currentTimeMillis());
                Set<String> removed=new HashSet<>();
                for(String id:new ArrayList<>(keys(sources))){
                    JSONObject source=sources.getJSONObject(id);
                    if(conversationId.equals(source.optString("conversation_id"))&&
                        !source.optBoolean("independently_retained",false)) {
                        sources.remove(id);removed.add(id);
                    }
                }
                JSONObject records=next.getJSONObject("records");
                Set<String> prior=new HashSet<>(keys(records));
                pruneUnsupported(next,System.currentTimeMillis());
                prior.removeAll(keys(records));removed.addAll(prior);
                reconcile(next);
                for(String id:keys(records)){
                    JSONObject row=records.getJSONObject(id);
                    if(("conversation:"+conversationId).equals(row.optString("scope")))
                        row.put("scope","independent-evidence");
                }
                Set<String> removedSources=new TreeSet<>(keys(before.getJSONObject("sources")));removedSources.removeAll(keys(sources));
                if(observer!=null)observer.beforeCommit(new JSONArray(removedSources),new JSONArray(new TreeSet<>(prior)));
                JSONArray retainedEvents=new JSONArray(),events=next.getJSONArray("events");
                for(int i=0;i<events.length();i++){
                    JSONObject event=events.getJSONObject(i);
                    if(event.optString("scope").equals("conversation:"+conversationId))continue;
                    JSONArray targets=event.optJSONArray("affected");boolean relates=false;
                    if(targets!=null)for(int j=0;j<targets.length();j++)if(removed.contains(targets.getString(j)))relates=true;
                    if(!relates)retainedEvents.put(event);
                }
                next.put("events",retainedEvents);
                // Audit contains a one-way lifecycle token, never erased source text.
                JSONObject receipt=commit(image,next,"conversation.delete","tombstone:"+digest,new JSONArray(),System.currentTimeMillis());
                return receipt.put("removed_sources",before.getJSONObject("sources").length()-sources.length())
                    .put("removed_records",prior.size()).put("tombstone",digest)
                    .put("retained_independent_records",records.length());
            }
        }
    }

    /** Explicit owner cleanup of an acquired source and all exclusive derivatives. */
    interface EvidenceRemoval {void beforeCommit(JSONArray removedSourceIds,JSONArray removedRecordIds)throws Exception;}

    public JSONObject deleteSource(String sourceId) throws Exception {return removeEvidence(sourceId,null,null);}

    /** Host deletion coordination uses the exact least-grounded removal set,
     * before its ancestry disappears. The callback must not re-enter this store. */
    JSONObject deleteSource(String sourceId,EvidenceRemoval observer)throws Exception{return removeEvidence(sourceId,null,observer);}

    /** Forget a derived memory and its exclusive dependants. Original independently
     * governed source material is retained, and this distinction is in the receipt. */
    public JSONObject forgetMemory(String recordId) throws Exception {return removeEvidence(null,recordId,null);}

    JSONObject forgetMemory(String recordId,EvidenceRemoval observer)throws Exception{return removeEvidence(null,recordId,observer);}

    private JSONObject removeEvidence(String sourceId,String recordId,EvidenceRemoval observer) throws Exception {
        String target=sourceId==null?recordId:sourceId;
        if(target==null||target.isBlank())throw new IllegalArgumentException("deletion_requires_exact_id");
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                Image image=load();JSONObject before=image.data,next=copy(before),sources=next.getJSONObject("sources"),records=next.getJSONObject("records");
                Set<String> previous=new HashSet<>(keys(records));boolean existed;
                if(sourceId!=null)existed=sources.remove(sourceId)!=null;
                else existed=records.remove(recordId)!=null;
                String token=(sourceId==null?"record:":"source:")+sha256(target);
                next.getJSONObject("tombstones").put(token,System.currentTimeMillis());
                pruneUnsupported(next,System.currentTimeMillis());reconcile(next);
                previous.removeAll(keys(records));
                Set<String> removedSources=new TreeSet<>(keys(before.getJSONObject("sources")));removedSources.removeAll(keys(sources));
                if(observer!=null)observer.beforeCommit(new JSONArray(removedSources),new JSONArray(new TreeSet<>(previous)));
                Set<String> removed=new HashSet<>(previous);if(sourceId!=null)removed.add(sourceId);
                JSONArray events=next.getJSONArray("events"),retained=new JSONArray();
                for(int i=0;i<events.length();i++){
                    JSONObject event=events.getJSONObject(i);JSONArray affected=event.optJSONArray("affected");boolean discarded=false;
                    if(affected!=null)for(int j=0;j<affected.length();j++)if(removed.contains(affected.getString(j)))discarded=true;
                    if(!discarded)retained.put(event);
                }
                next.put("events",retained);
                return commit(image,next,sourceId==null?"memory.forget":"source.delete","tombstone:"+token,new JSONArray(),System.currentTimeMillis())
                    .put("existed",existed).put("removed_records",previous.size()).put("removed_sources",sourceId!=null&&existed?1:0)
                    .put("original_sources_retained",sourceId==null).put("tombstone",token);
            }
        }
    }

    private String putSource(JSONObject next,JSONObject request,String scope,long now) throws Exception {
        String id=required(request,"id"),kind=request.optString("kind","conversation");
        if(next.getJSONObject("tombstones").has("source:"+sha256(id)))throw new IllegalStateException("source_deleted");
        if(!SOURCE_KINDS.contains(kind))throw new IllegalArgumentException("invalid_source_kind");
        JSONObject source=copy(request);
        source.put("kind",kind).put("project",request.optString("project","General"));
        if("conversation".equals(kind)&&source.optString("conversation_id").isBlank()) {
            if(!scope.startsWith("conversation:"))throw new IllegalArgumentException("conversation_source_requires_id");
            source.put("conversation_id",scope.substring("conversation:".length()));
        }
        String conversation=source.optString("conversation_id","");
        if(scope.startsWith("conversation:")&&(conversation.isBlank()||!scope.equals("conversation:"+conversation)))
            throw new IllegalArgumentException("conversation_provenance_mismatch");
        if(!conversation.isEmpty()&&next.getJSONObject("tombstones").has(sha256(conversation)))
            throw new IllegalStateException("conversation_deleted");
        boolean independent=source.optBoolean("independently_retained",false);
        if(independent&&(!"knowledge".equals(kind)||source.optString("retention_authority").isBlank()))
            throw new SecurityException("separate_Knowledge_retention_authority_required");
        if("knowledge".equals(kind)&&!independent)
            throw new SecurityException("Knowledge_requires_explicit_independent_retention_authority");
        if(!conversation.isEmpty()&&!"conversation".equals(kind)&&!independent)
            throw new IllegalArgumentException("conversation_material_requires_conversation_source_or_explicit_Knowledge");
        String text=source.optString("text","");
        if(source.has("text")) {
            String actual=sha256(text);
            if(source.has("sha256")&&!actual.equals(source.getString("sha256")))throw new IllegalArgumentException("source_digest_mismatch");
            source.put("sha256",actual);
        }
        source.remove("created_ms");source.remove("content_identity");
        String identity=sha256(canonical(source));
        JSONObject sources=next.getJSONObject("sources"),existing=sources.optJSONObject(id);
        if(existing!=null) {
            if(!identity.equals(existing.getString("content_identity")))throw new IllegalStateException("immutable_source_revision_conflict");
            return id;
        }
        source.put("content_identity",identity).put("created_ms",now);
        sources.put(id,source);return id;
    }

    private static String defaultSubject(String text,JSONObject span)throws Exception{
        return span==null?"note:"+sha256(text):"source:"+span.getString("source_id")+":"+span.getInt("start")+":"+span.getInt("end");
    }

    private String putRecord(Image image,JSONObject next,JSONObject input,String scope,long now,String category) throws Exception {
        JSONObject row=copy(input);
        JSONObject span=row.optJSONObject("sourceSpan");
        if(span==null)span=row.optJSONObject("source_span");
        if(span!=null){
            span=validatedSpan(image,span);row.put("sourceSpan",span);row.remove("source_span");
            if(row.has("text")||row.opt("value") instanceof String){
                String passage=spanText(image,span);
                if(passage.equals(row.optString("text")))row.remove("text");
                if(row.opt("value") instanceof String&&passage.equals(row.getString("value")))row.remove("value");
            }
        }
        // Presentation provenance is derived here, not accepted from a caller.
        // An exact source passage or explicitly supplied JSON/prose is not a
        // synthesized display summary, even when its bytes match canonical JSON.
        Object rawValue=row.opt("value");
        boolean generatedDisplay=span==null&&!row.has("text")&&(rawValue instanceof JSONObject||rawValue instanceof JSONArray);
        row.remove("textGeneratedFromValue");
        if(generatedDisplay)row.put("textGeneratedFromValue",true);
        String text=row.optString("text",rawValue==null?"":canonical(rawValue));
        String epistemic=row.optString("epistemic","world".equals(category)?"observation":"inference");
        if(!EPISTEMIC.contains(epistemic))throw new IllegalArgumentException("invalid_epistemic_status");
        row.put("category",category).put("text",text).put("epistemic",epistemic)
            .put("project",row.optString("project","General"));
        if(!row.has("subject"))row.put("subject",defaultSubject(text,span));
        if(!row.has("predicate"))row.put("predicate","content");
        if(!row.has("value"))row.put("value",span==null?text:copy(span));
        if("world".equals(category)&&(row.optString("subject").isBlank()||row.optString("predicate").isBlank()))
            throw new IllegalArgumentException("world_requires_subject_and_predicate");
        double importance=row.optDouble("importance",0.5);
        if(!Double.isFinite(importance)||importance<0||importance>1)throw new IllegalArgumentException("invalid_memory_importance");
        row.put("importance",importance);
        JSONArray support=row.optJSONArray("supports");
        if(support==null) {
            JSONArray sourceIds=row.optJSONArray("source_ids"),recordIds=row.optJSONArray("record_ids");
            if(span!=null&&(sourceIds==null||sourceIds.length()==0))sourceIds=new JSONArray().put(span.getString("source_id"));
            if((sourceIds==null||sourceIds.length()==0)&&(recordIds==null||recordIds.length()==0)&&scope.startsWith("conversation:")){
                String source="conversation:"+scope.substring("conversation:".length());
                if(!next.getJSONObject("sources").has(source))
                    putSource(next,new JSONObject().put("id",source).put("kind","conversation")
                        .put("conversation_id",scope.substring("conversation:".length())).put("project",row.getString("project")),scope,now);
                sourceIds=new JSONArray().put(source);
            }
            support=new JSONArray().put(new JSONObject().put("source_ids",sourceIds==null?new JSONArray():sourceIds)
                .put("record_ids",recordIds==null?new JSONArray():recordIds));
        }
        if(span!=null)for(int i=0;i<support.length();i++){
            JSONObject path=support.getJSONObject(i);JSONArray direct=path.optJSONArray("source_ids");
            if(direct==null)path.put("source_ids",direct=new JSONArray());
            boolean present=false;for(int j=0;j<direct.length();j++)if(span.getString("source_id").equals(direct.getString(j)))present=true;
            if(!present)direct.put(span.getString("source_id"));
        }
        validateSupports(next,support);
        row.put("supports",support);row.remove("source_ids");row.remove("record_ids");
        JSONArray supersedes=row.optJSONArray("supersedes");if(supersedes==null)supersedes=new JSONArray();
        for(int i=0;i<supersedes.length();i++){
            JSONObject prior=next.getJSONObject("records").optJSONObject(supersedes.getString(i));
            if(prior==null||!slot(prior).equals(slot(row)))throw new IllegalArgumentException("supersession_requires_same_existing_property");
        }
        row.put("supersedes",supersedes);
        if("experience".equals(category)){
            JSONObject appraisal=row.optJSONObject("appraisal");
            if(appraisal==null)throw new IllegalArgumentException("experience_requires_quantitative_appraisal");
            validateAppraisal(appraisal);
        }
        // Supersession is an independently evidenced decision, not a side
        // effect that may hitchhike on a corroborating fact during deduplication.
        String fingerprint=fingerprint(row);
        // All supports on a record share its deadline. Matching content alone
        // must not extend a temporary observation or shorten independent memory.
        // Compare separately so existing content fingerprints stay compatible.
        long deadline=expiry(row);
        JSONObject records=next.getJSONObject("records");
        // A queued retry must not donate its evidence to a matching record
        // after its own identity was forgotten or bound to a different fact.
        String id=row.optString("id",null);
        if(id==null)id=UUID.randomUUID().toString();
        if(id.isBlank())throw new IllegalArgumentException("memory_requires_nonempty_id");
        JSONObject tombstones=next.getJSONObject("tombstones");
        if(tombstones.length()>0&&tombstones.has("record:"+sha256(id)))throw new IllegalStateException("memory_forgotten");
        for(String candidate:records.has(id)?Set.of(id):keys(records)){
            JSONObject old=records.getJSONObject(candidate);
            if(fingerprint.equals(old.optString("fingerprint"))&&deadline==expiry(old)){
                JSONArray merged=old.getJSONArray("supports");
                Set<String> known=new HashSet<>();for(int i=0;i<merged.length();i++)known.add(canonical(merged.getJSONObject(i)));
                for(int i=0;i<support.length();i++)if(known.add(canonical(support.getJSONObject(i))))merged.put(support.getJSONObject(i));
                // Identical explicit text takes precedence. Do not retroactively
                // infer provenance for a legacy row whose marker is absent.
                if(!generatedDisplay)old.remove("textGeneratedFromValue");
                old.put("updated_ms",now);return candidate;
            }
        }
        if(records.has(id))throw new IllegalArgumentException("immutable_record_id_conflict");
        row.put("id",id).put("fingerprint",fingerprint).put("created_ms",now).put("updated_ms",now)
            .put("active",true).put("scope",scope);
        records.put(id,row);return id;
    }

    private static String fingerprint(JSONObject row)throws Exception{
        JSONObject span=row.optJSONObject("sourceSpan");String category=row.getString("category");
        return sha256(category+"\n"+slot(row)+"\n"+canonical(row.get("value"))+"\n"+row.getString("epistemic")+"\n"+
            row.getString("text")+"\n"+canonical(row.getJSONArray("supersedes"))+"\n"+(span==null?"":canonical(span))+
            ("experience".equals(category)?"\n"+canonical(row.getJSONObject("appraisal"))+"\n"+row.optString("id",UUID.randomUUID().toString()):""));
    }

    private static void validateSupports(JSONObject state,JSONArray supports) throws Exception {
        if(supports.length()==0)throw new IllegalArgumentException("evidence_required");
        JSONObject sources=state.getJSONObject("sources"),records=state.getJSONObject("records");
        for(int i=0;i<supports.length();i++) {
            JSONObject path=supports.getJSONObject(i);
            JSONArray s=path.optJSONArray("source_ids"),r=path.optJSONArray("record_ids");
            if((s==null||s.length()==0)&&(r==null||r.length()==0))throw new IllegalArgumentException("empty_evidence_path");
            if(s==null)path.put("source_ids",s=new JSONArray());if(r==null)path.put("record_ids",r=new JSONArray());
            for(int j=0;j<s.length();j++)if(!sources.has(s.getString(j)))throw new IllegalArgumentException("missing_source:"+s.getString(j));
            for(int j=0;j<r.length();j++)if(!records.has(r.getString(j)))throw new IllegalArgumentException("missing_record_evidence:"+r.getString(j));
        }
    }
    private static void validateAppraisal(JSONObject appraisal) throws Exception {
        for(String key:keys(appraisal)) {
            if("dimensions".equals(key)){
                JSONObject extra=appraisal.getJSONObject(key);
                for(String dimension:keys(extra)){
                    if(!dimension.matches("[A-Za-z][A-Za-z0-9_.-]{0,63}"))throw new IllegalArgumentException("invalid_affect_dimension");
                    double v=extra.getDouble(dimension);if(!Double.isFinite(v)||v< -1||v>1)throw new IllegalArgumentException("invalid_affect_value");
                }
            }else{
                if(!Set.of("progress","feedback","novelty","uncertainty","effort","agency","surprise").contains(key))
                    throw new IllegalArgumentException("use_dimensions_for_extended_appraisal");
                double v=appraisal.getDouble(key),min=Set.of("progress","feedback").contains(key)?-1:0;
                if(!Double.isFinite(v)||v<min||v>1)throw new IllegalArgumentException("invalid_appraisal_value");
            }
        }
    }

    private static final class SupportPath {
        final String record;int missing;
        SupportPath(String record,int missing){this.record=record;this.missing=missing;}
    }
    /** Least fixed point over alternative conjunctive proof paths. A reverse
     * dependency agenda touches each evidence edge once; unsupported cycles
     * cannot bootstrap their own truth or survive deletion. */
    private static Set<String> groundedRecords(JSONObject sources,JSONObject records,long now,boolean current)throws Exception{
        Map<String,List<SupportPath>> dependants=new HashMap<>();
        Set<String> grounded=new HashSet<>();ArrayDeque<String> ready=new ArrayDeque<>();
        for(String id:keys(records)){
            JSONObject row=records.getJSONObject(id);
            if(expired(row,now)||current&&row.has("superseded_by"))continue;
            JSONArray alternatives=row.getJSONArray("supports");
            for(int i=0;i<alternatives.length();i++){
                JSONObject evidence=alternatives.getJSONObject(i);boolean available=true;
                JSONArray roots=evidence.getJSONArray("source_ids"),parents=evidence.getJSONArray("record_ids");
                for(int j=0;j<roots.length();j++)if(!sources.has(roots.getString(j)))available=false;
                Set<String> prerequisites=new HashSet<>();
                for(int j=0;j<parents.length();j++){
                    String parent=parents.getString(j);JSONObject source=records.optJSONObject(parent);
                    if(source==null||expired(source,now)||current&&source.has("superseded_by"))available=false;
                    prerequisites.add(parent);
                }
                if(!available)continue;
                SupportPath path=new SupportPath(id,prerequisites.size());
                if(path.missing==0){if(grounded.add(id))ready.addLast(id);}
                else for(String parent:prerequisites)dependants.computeIfAbsent(parent,unused->new ArrayList<>()).add(path);
            }
        }
        while(!ready.isEmpty()){
            String evidence=ready.removeFirst();
            for(SupportPath path:dependants.getOrDefault(evidence,List.of())){
                if(--path.missing==0&&grounded.add(path.record))ready.addLast(path.record);
            }
        }
        return grounded;
    }
    private static void pruneUnsupported(JSONObject next,long now) throws Exception {
        JSONObject sources=next.getJSONObject("sources"),records=next.getJSONObject("records");
        for(String id:new ArrayList<>(keys(sources)))if(expired(sources.getJSONObject(id),now))sources.remove(id);
        Set<String> grounded=groundedRecords(sources,records,now,false);
        for(String id:new ArrayList<>(keys(records))){
            if(!grounded.contains(id)){records.remove(id);continue;}
            JSONObject row=records.getJSONObject(id);JSONArray old=row.getJSONArray("supports"),valid=new JSONArray();
            for(int i=0;i<old.length();i++){
                JSONObject path=old.getJSONObject(i);boolean exists=true;
                JSONArray s=path.getJSONArray("source_ids"),r=path.getJSONArray("record_ids");
                for(int j=0;j<s.length();j++)if(!sources.has(s.getString(j)))exists=false;
                for(int j=0;j<r.length();j++)if(!grounded.contains(r.getString(j)))exists=false;
                if(exists)valid.put(path);
            }
            row.put("supports",valid);
        }
    }

    // Supersession is authority over a specific historical decision, not a
    // support dependency. Keep the independent correction but discard its
    // links to erased records before those identities can be reused.
    private static boolean pruneSupersessions(JSONObject records,JSONObject row)throws Exception{
        JSONArray links=row.getJSONArray("supersedes");int before=links.length();
        for(int i=before-1;i>=0;i--){
            JSONObject prior=records.optJSONObject(links.getString(i));
            if(prior==null||!slot(row).equals(slot(prior)))links.remove(i);
        }
        if(links.length()==before)return false;
        row.put("fingerprint",fingerprint(row));return true;
    }

    private static void reconcile(JSONObject next) throws Exception {
        JSONObject records=next.getJSONObject("records");
        for(String id:keys(records)){
            JSONObject row=records.getJSONObject(id);pruneSupersessions(records,row);
            row.put("active",true);row.remove("superseded_by");row.remove("inactive_reason");
        }
        for(String id:keys(records)){
            JSONArray supersedes=records.getJSONObject(id).getJSONArray("supersedes");
            for(int i=0;i<supersedes.length();i++){
                JSONObject prior=records.optJSONObject(supersedes.getString(i));
                if(prior!=null)prior.put("active",false).put("superseded_by",id);
            }
        }
        // Historical premises remain inspectable but cannot silently retain
        // current authority in their derived conclusions after supersession.
        Set<String> current=groundedRecords(next.getJSONObject("sources"),records,System.currentTimeMillis(),true);
        for(String id:keys(records))if(!current.contains(id)){
            JSONObject row=records.getJSONObject(id);row.put("active",false)
                .put("inactive_reason",row.has("superseded_by")?"superseded":"superseded_evidence");
        }
        rebuildConflicts(records);
        pruneAccepted(next);
    }

    // An imported passage's value is the exact span itself. Its title is a
    // display label, not a claim that only one source can have that name.
    private static boolean importReference(JSONObject row)throws Exception{
        if(!"memory".equals(row.opt("category"))||!"source_passage".equals(row.opt("predicate"))
            ||!"observation".equals(row.opt("epistemic"))||!row.optString("text","").isEmpty())return false;
        return passageValue(row,row.optJSONObject("sourceSpan"));
    }
    private static boolean passageValue(JSONObject row,JSONObject span)throws Exception{
        return span!=null&&row.optJSONObject("value")!=null&&canonical(span).equals(canonical(row.get("value")));
    }
    private static void rebuildConflicts(JSONObject records)throws Exception{
        Map<String,List<String>> slots=new HashMap<>();
        for(String id:keys(records)){
            JSONObject row=records.getJSONObject(id);row.put("conflicts",new JSONArray());
            if(row.optBoolean("active")&&!"experience".equals(row.optString("category"))&&!importReference(row))
                slots.computeIfAbsent(slot(row),unused->new ArrayList<>()).add(id);
        }
        for(List<String> group:slots.values())for(String id:group){
            JSONObject row=records.getJSONObject(id);JSONArray conflicts=row.getJSONArray("conflicts");
            for(String other:group)if(!other.equals(id)&&!canonical(row.get("value")).equals(canonical(records.getJSONObject(other).get("value"))))conflicts.put(other);
        }
    }

    // The following entry points are host-only. Public apply() has no
    // activation event; its source/memory payload cannot write this registry.
    static Object acceptedValue(Object value)throws Exception{
        if(value==null||value==JSONObject.NULL)return null;
        if(value instanceof JSONObject){
            JSONObject row=(JSONObject)value;Map<String,Object> out=new java.util.LinkedHashMap<>();
            for(String key:keys(row))out.put(key,acceptedValue(row.get(key)));return out;
        }
        if(value instanceof JSONArray){
            JSONArray row=(JSONArray)value;List<Object> out=new ArrayList<>();
            for(int i=0;i<row.length();i++)out.add(acceptedValue(row.get(i)));return out;
        }
        if(value instanceof String||value instanceof Boolean||value instanceof Number)return value;
        throw new IllegalArgumentException("unsupported_accepted_statement_value");
    }
    // Map constructors in some JSON implementations silently drop explicit
    // nulls. Absence and null have different signatures and native semantics.
    private static Object acceptedJson(Object value)throws Exception{
        if(value==null)return JSONObject.NULL;
        if(value instanceof Map)return acceptedObject(ControlAcceptedMechanisms.object(value));
        if(value instanceof List){
            JSONArray out=new JSONArray();
            for(Object item:(List<?>)value)out.put(acceptedJson(item));
            return out;
        }
        return value;
    }
    static JSONObject acceptedObject(Map<String,Object> values)throws Exception{
        JSONObject out=new JSONObject();
        for(Map.Entry<String,Object> field:values.entrySet())out.put(field.getKey(),acceptedJson(field.getValue()));
        return out;
    }
    private static Map<String,Object> acceptedRegistry(JSONObject state)throws Exception{
        if(!state.has("acceptedMechanisms"))return ControlAcceptedMechanisms.empty();
        return ControlAcceptedMechanisms.object(acceptedValue(state.getJSONObject("acceptedMechanisms")));
    }
    private static ControlAcceptedMechanisms.Sources acceptedSources(JSONObject state)throws Exception{
        JSONObject sources=state.getJSONObject("sources");
        return (project,id,identity,now)->{
            JSONObject row=sources.optJSONObject(id);
            return row!=null&&project.equals(row.optString("project"))&&identity.equals(row.optString("content_identity"))
                &&!expired(row,now)&&(row.optString("conversation_id","").isEmpty()||row.optBoolean("independently_retained",false));
        };
    }
    private static void pruneAccepted(JSONObject next)throws Exception{
        if(!next.has("acceptedMechanisms"))return;
        Map<String,Object> registry=acceptedRegistry(next);
        if(ControlAcceptedMechanisms.pruneSources(registry,acceptedSources(next),System.currentTimeMillis())>0)
            next.put("acceptedMechanisms",acceptedObject(registry));
    }
    JSONObject acceptedResolve(String project,String capability,String consumer,String runtime,String pinned,Object input,JSONObject grant)throws Exception{
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);FileLock ignored=channel.lock()){
                Image image=liveImage();
                return acceptedObject(ControlAcceptedMechanisms.resolve(acceptedRegistry(image.data),project,capability,consumer,
                    runtime,pinned,acceptedValue(input),ControlAcceptedMechanisms.object(acceptedValue(grant)),acceptedSources(image.data),System.currentTimeMillis()));
            }
        }
    }
    JSONObject acceptedActivate(ControlAcceptedMechanisms.Authority authority,JSONObject qualification,byte[] qualificationSignature,
            JSONObject decision,byte[] decisionSignature,ControlAcceptedMechanisms.NativeValidation validation)throws Exception{
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);FileLock ignored=channel.lock()){
                Image image=liveImage();JSONObject next=copy(image.data);long now=System.currentTimeMillis();
                Map<String,Object> registry=acceptedRegistry(next);
                String id=ControlAcceptedMechanisms.activate(registry,authority,ControlAcceptedMechanisms.object(acceptedValue(qualification)),
                    qualificationSignature,ControlAcceptedMechanisms.object(acceptedValue(decision)),decisionSignature,acceptedSources(next),validation,now);
                next.put("acceptedMechanisms",acceptedObject(registry));
                return commit(image,next,"mechanism.accept","protected-mechanism-authority",new JSONArray().put(id),now).put("acceptedRevision",id);
            }
        }
    }
    JSONObject acceptedDecision(ControlAcceptedMechanisms.Authority authority,JSONObject decision,byte[] signature)throws Exception{
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);FileLock ignored=channel.lock()){
                Image image=liveImage();JSONObject next=copy(image.data);long now=System.currentTimeMillis();
                Map<String,Object> registry=acceptedRegistry(next),body=ControlAcceptedMechanisms.object(acceptedValue(decision));
                String action=decision.getString("action"),id;
                if("rollback".equals(action))id=ControlAcceptedMechanisms.rollback(registry,authority,body,signature,acceptedSources(next),now);
                else if("revoke".equals(action)){ControlAcceptedMechanisms.revoke(registry,authority,body,signature,now);id=decision.getString("target");}
                else if("withdraw-authority".equals(action)){ControlAcceptedMechanisms.withdraw(registry,authority,body,signature,now);id=authority.id;}
                else throw new SecurityException("unsupported_protected_mechanism_decision");
                next.put("acceptedMechanisms",acceptedObject(registry));
                return commit(image,next,"mechanism."+action,"protected-mechanism-authority",new JSONArray().put(id),now).put("acceptedRevision",id);
            }
        }
    }

    private JSONObject commit(Image before,JSONObject next,String kind,String scope,JSONArray affected,long now) throws Exception {
        long revision=before.data.getLong("revision")+1;String eventId=UUID.randomUUID().toString();
        JSONObject event=new JSONObject().put("id",eventId).put("revision",revision).put("kind",kind)
            .put("scope",scope).put("at_ms",now).put("affected",affected);
        next.getJSONArray("events").put(event);next.put("revision",revision).put("updated_ms",now);
        boolean storageClean=persist(before,next);
        return new JSONObject().put("ok",true).put("committed",true).put("revision",revision)
            .put("event_id",eventId).put("kind",kind).put("affected",new JSONArray(affected.toString()))
            .put("retained_storage_cleanup_complete",storageClean);
    }

    // V2 keeps the original filename and atomic commit protocol. Layout:
    // magic | authenticated source pages | encrypted manifest | manifest length.
    // The manifest owns the exact ordered extents and their ciphertext hashes.
    // No source IDs, offsets, plaintext index or additional retained corpus live
    // outside that authenticated transaction. Small stores still use V1.
    private static final byte[] INCREMENTAL={'A','C','O','G','V','3',0,0};
    private static final byte[] INCREMENTAL_AAD="Asterion.Control.Cognition.v3.directory".getBytes(StandardCharsets.UTF_8);
    private static final String PAGE_PREFIX="cognition-page-";
    private static final byte[] PAGED={'A','C','O','G','V','2',0,0};
    private static final byte[] DIRECTORY_AAD="Asterion.Control.Cognition.v2.directory".getBytes(StandardCharsets.UTF_8);
    private static final int PAGE_UNITS=16*1024, SEAL_OVERHEAD=12+16;
    private static final int PAGE_BYTES=2*PAGE_UNITS+SEAL_OVERHEAD;

    private static final class Extent {
        final long offset;
        final int units;
        final String digest,blob;
        Extent(long offset,int units,String digest){this(offset,units,digest,null);}
        Extent(long offset,int units,String digest,String blob){
            this.offset=offset;this.units=units;this.digest=digest;this.blob=blob;
        }
        long bytes(){return 2L*units+SEAL_OVERHEAD*((units+PAGE_UNITS-1L)/PAGE_UNITS);}
    }

    /** Transaction-local, never retained in a store instance across deletion. */
    private final class Image {
        final JSONObject data;
        final Map<String,Extent> pages=new HashMap<>();
        boolean incremental;
        Image(JSONObject data)throws Exception {
            this.data=data;
            if(data.getInt("schema")!=1||data.getLong("revision")<0)throw new IOException("unsupported_cognition_schema");
            data.getJSONObject("sources");data.getJSONArray("events");
            data.getJSONObject("tombstones");data.getJSONObject("preferences");
            // Older snapshots can contain orphaned links. Repair the detached
            // view before recall or deduplication; persist only on a real write.
            JSONObject records=data.getJSONObject("records");
            for(Iterator<String> it=records.keys();it.hasNext();){
                if(pruneSupersessions(records,records.getJSONObject(it.next()))){reconcile(data);break;}
            }
        }
        int length(JSONObject source)throws Exception {
            if(source.has("text"))return source.getString("text").length();
            Extent extent=pages.get(source.getString("id"));
            if(extent==null)throw new IllegalArgumentException("source_span_requires_exact_original");
            return extent.units;
        }
        String text(JSONObject source,int start,int end)throws Exception {
            if(start<0||start>end||end>length(source))throw new IllegalArgumentException("invalid_source_span");
            if(source.has("text"))return source.getString("text").substring(start,end);
            Extent extent=pages.get(source.getString("id"));
            StringBuilder result=new StringBuilder(end-start);
            try(FileChannel input=FileChannel.open(extentPath(extent),StandardOpenOption.READ,LinkOption.NOFOLLOW_LINKS)){
                for(int page=start/PAGE_UNITS;page<=(end-1)/PAGE_UNITS&&start<end;page++){
                    int base=page*PAGE_UNITS,units=Math.min(PAGE_UNITS,extent.units-base);
                    byte[] sealed=read(input,extent.offset+(long)page*PAGE_BYTES,2*units+SEAL_OVERHEAD);
                    byte[] plain=unseal(sealed,pageAAD(source,extent.units,page));
                    try{
                        // Raw UTF-16 code units preserve pairs even across page boundaries.
                        result.append(ByteBuffer.wrap(plain).asCharBuffer(),Math.max(start-base,0),Math.min(end-base,units));
                    }finally{Arrays.fill(plain,(byte)0);}
                }
            }
            return result.toString();
        }
        boolean splitsPair(JSONObject source,int at)throws Exception {
            if(at<=0||at>=length(source))return false;
            String pair=text(source,at-1,at+1);
            return Character.isSurrogatePair(pair.charAt(0),pair.charAt(1));
        }
        void materialize(JSONObject source)throws Exception {
            if(!source.has("text")&&pages.containsKey(source.getString("id")))
                source.put("text",text(source,0,length(source)));
        }
    }

    private static byte[] pageAAD(JSONObject source,int units,int page)throws Exception {
        // content_identity binds id, project, revision, digest and retention scope.
        return ("Asterion.Control.Cognition.v2.page:"+source.getString("content_identity")+":"+units+":"+page)
            .getBytes(StandardCharsets.UTF_8);
    }
    private byte[] seal(byte[] plain,byte[] aad)throws Exception {
        try{
            Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);cipher.updateAAD(aad);
            byte[] nonce=cipher.getIV();if(nonce.length!=12)throw new IOException("unexpected_cognition_nonce");
            byte[] body=cipher.doFinal(plain);
            return ByteBuffer.allocate(12+body.length).put(nonce).put(body).array();
        }finally{Arrays.fill(plain,(byte)0);}
    }
    private byte[] unseal(byte[] sealed,byte[] aad)throws Exception {
        if(sealed.length<SEAL_OVERHEAD)throw new IOException("short_cognition_envelope");
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,sealed,0,12));cipher.updateAAD(aad);
        return cipher.doFinal(sealed,12,sealed.length-12);
    }
    private JSONObject decode(byte[] sealed,byte[] aad)throws Exception {
        byte[] plain=unseal(sealed,aad);
        try{return new JSONObject(new String(plain,StandardCharsets.UTF_8));}
        finally{Arrays.fill(plain,(byte)0);}
    }
    private static byte[] read(FileChannel input,long offset,int count)throws IOException {
        if(offset<0||count<0||count>input.size()-offset)throw new IOException("invalid_cognition_extent");
        ByteBuffer buffer=ByteBuffer.allocate(count);
        while(buffer.hasRemaining())if(input.read(buffer,offset+buffer.position())<0)throw new IOException("truncated_cognition_snapshot");
        return buffer.array();
    }
    private static void write(FileChannel output,byte[] bytes)throws IOException {
        ByteBuffer buffer=ByteBuffer.wrap(bytes);while(buffer.hasRemaining())output.write(buffer);
    }
    private Image load() throws Exception {
        if(Files.notExists(snapshotFile,LinkOption.NOFOLLOW_LINKS)){
            // Existing sealed extents may belong to a lost committed root.
            // Their absence from an invented empty state is no deletion proof.
            try(java.nio.file.DirectoryStream<Path> files=Files.newDirectoryStream(directory,PAGE_PREFIX+"*.sealed")){
                for(Path retained:files)if(retained.getFileName().toString().matches("cognition-page-[0-9a-f]{64}\\.sealed"))
                    throw new IOException("missing_cognition_manifest_with_retained_pages");
            }
            return new Image(initial());
        }
        if(!Files.isRegularFile(snapshotFile,LinkOption.NOFOLLOW_LINKS))throw new IOException("invalid_cognition_snapshot_file");
        try(FileChannel input=FileChannel.open(snapshotFile,StandardOpenOption.READ,LinkOption.NOFOLLOW_LINKS)){
            long size=input.size();byte[] magic=read(input,0,8);
            if(Arrays.equals(magic,MAGIC))return new Image(decode(read(input,8,Math.toIntExact(size-8)),AAD));
            if(Arrays.equals(magic,INCREMENTAL)){
                JSONObject manifest=decode(read(input,8,Math.toIntExact(size-8)),INCREMENTAL_AAD);
                Image image=new Image(manifest.getJSONObject("state"));image.incremental=true;
                JSONObject sources=image.data.getJSONObject("sources");JSONArray entries=manifest.getJSONArray("pages");
                for(int i=0;i<entries.length();i++){
                    JSONObject entry=entries.getJSONObject(i);String id=entry.getString("id"),hash=entry.getString("sha256");
                    JSONObject source=sources.getJSONObject(id);
                    Extent extent=new Extent(0,entry.getInt("units"),hash,entry.getString("blob"));
                    if(extent.units<=PAGE_UNITS||source.has("text")||!id.equals(source.getString("id"))||
                        !source.has("sha256")||!source.has("content_identity")||image.pages.put(id,extent)!=null||
                        !hash.matches("[0-9a-f]{64}")||!extent.blob.equals(PAGE_PREFIX+hash+".sealed"))
                        throw new IOException("invalid_incremental_cognition_directory");
                    Path blob=extentPath(extent);
                    if(!Files.isRegularFile(blob,LinkOption.NOFOLLOW_LINKS)||Files.size(blob)!=extent.bytes())
                        throw new IOException("missing_or_truncated_cognition_page");
                }
                return image;
            }
            if(!Arrays.equals(magic,PAGED))throw new IOException("invalid_cognition_snapshot_header");
            long count=ByteBuffer.wrap(read(input,size-8,8)).getLong();
            if(count<SEAL_OVERHEAD||count>size-16||count>Integer.MAX_VALUE)throw new IOException("invalid_cognition_manifest_length");
            long manifestStart=size-8-count;
            JSONObject manifest=decode(read(input,manifestStart,(int)count),DIRECTORY_AAD);
            Image image=new Image(manifest.getJSONObject("state"));JSONArray entries=manifest.getJSONArray("pages");
            JSONObject sources=image.data.getJSONObject("sources");long offset=8;
            for(int i=0;i<entries.length();i++){
                JSONObject entry=entries.getJSONObject(i);String id=entry.getString("id");
                JSONObject source=sources.getJSONObject(id);
                Extent extent=new Extent(offset,entry.getInt("units"),entry.getString("sha256"));
                if(extent.units<=PAGE_UNITS||source.has("text")||!id.equals(source.getString("id"))||
                    !source.has("sha256")||!source.has("content_identity")||image.pages.put(id,extent)!=null||
                    extent.bytes()>manifestStart-offset)throw new IOException("invalid_cognition_page_directory");
                offset+=extent.bytes();
            }
            if(offset!=manifestStart)throw new IOException("unaccounted_cognition_extents");
            return image;
        }
    }

    private String writePages(FileChannel output,JSONObject source,Extent retained)throws Exception {
        MessageDigest hash=MessageDigest.getInstance("SHA-256");
        if(retained!=null){
            // Preserve only still-authorized sources. Verify the encrypted copy
            // against its authenticated manifest without materializing its text.
            try(FileChannel input=FileChannel.open(extentPath(retained),StandardOpenOption.READ,LinkOption.NOFOLLOW_LINKS)){
                long length=retained.bytes();
                for(long i=0;i<length;i+=PAGE_BYTES){
                    byte[] sealed=read(input,retained.offset+i,(int)Math.min(PAGE_BYTES,length-i));
                    hash.update(sealed);write(output,sealed);
                }
            }
            if(!retained.digest.equals(hex(hash.digest())))throw new IOException("cognition_source_ciphertext_changed");
            return retained.digest;
        }
        String text=source.getString("text");
        for(int start=0;start<text.length();){
            int units=Math.min(PAGE_UNITS,text.length()-start);
            ByteBuffer plain=ByteBuffer.allocate(2*units);
            plain.asCharBuffer().put(text,start,start+units);
            byte[] sealed=seal(plain.array(),pageAAD(source,text.length(),start/PAGE_UNITS));
            hash.update(sealed);write(output,sealed);start+=units;
        }
        return hex(hash.digest());
    }

    private void writeImage(FileChannel output,Image before,JSONObject next)throws Exception {
        JSONObject sources=next.getJSONObject("sources");
        JSONArray pages=new JSONArray();
        for(String id:new TreeSet<>(keys(sources))){
            JSONObject source=sources.getJSONObject(id);Extent old=before.pages.get(id);
            if(old==null&&source.optString("text","").length()<=PAGE_UNITS)continue;
            if(pages.length()==0)write(output,PAGED);
            int units=old==null?source.getString("text").length():old.units;
            String digest=writePages(output,source,old);
            source.remove("text");
            pages.put(new JSONObject().put("id",id).put("units",units).put("sha256",digest));
        }
        if(pages.length()==0){
            write(output,MAGIC);write(output,seal(next.toString().getBytes(StandardCharsets.UTF_8),AAD));
        }else{
            JSONObject manifest=new JSONObject().put("state",next).put("pages",pages);
            byte[] sealed=seal(manifest.toString().getBytes(StandardCharsets.UTF_8),DIRECTORY_AAD);
            write(output,sealed);write(output,ByteBuffer.allocate(8).putLong(sealed.length).array());
        }
    }
    private Path extentPath(Extent extent)throws IOException{
        if(extent.blob==null)return snapshotFile;
        if(!extent.blob.matches("cognition-page-[0-9a-f]{64}\\.sealed"))throw new IOException("invalid_cognition_page_name");
        Path path=directory.resolve(extent.blob);
        if(Files.isSymbolicLink(path))throw new IOException("symbolic_cognition_page_refused");
        return path;
    }
    private static void syncDirectory(Path directory){
        try(FileChannel dir=FileChannel.open(directory,StandardOpenOption.READ)){dir.force(true);}
        catch(IOException unsupportedDirectorySync){/* Actual filesystem durability remains a host qualification. */}
    }
    private String ciphertextDigest(Path path)throws Exception{
        MessageDigest hash=MessageDigest.getInstance("SHA-256");
        try(FileChannel input=FileChannel.open(path,StandardOpenOption.READ,LinkOption.NOFOLLOW_LINKS)){
            long length=input.size();for(long i=0;i<length;i+=PAGE_BYTES)hash.update(read(input,i,(int)Math.min(PAGE_BYTES,length-i)));
        }return hex(hash.digest());
    }
    private Extent incrementalExtent(JSONObject source,Extent old)throws Exception{
        if(old!=null&&old.blob!=null){
            // Authentication is page-local on every read. Do not rescan or copy
            // immutable multi-gigabyte ciphertext for an unrelated metadata edit.
            Path path=extentPath(old);
            if(!Files.isRegularFile(path,LinkOption.NOFOLLOW_LINKS)||Files.size(path)!=old.bytes())throw new IOException("missing_cognition_page");
            source.remove("text");return old;
        }
        Path staged=Files.createTempFile(directory,PAGE_PREFIX,".stage");
        try{
            int units=old==null?source.getString("text").length():old.units;String hash;
            try(FileChannel output=FileChannel.open(staged,StandardOpenOption.WRITE,StandardOpenOption.TRUNCATE_EXISTING)){
                hash=writePages(output,source,old);output.force(true);
            }
            String name=PAGE_PREFIX+hash+".sealed";Extent extent=new Extent(0,units,hash,name);Path target=extentPath(extent);
            if(Files.exists(target,LinkOption.NOFOLLOW_LINKS)){
                if(!Files.isRegularFile(target,LinkOption.NOFOLLOW_LINKS)||Files.size(target)!=extent.bytes()||!ciphertextDigest(target).equals(hash))
                    throw new IOException("conflicting_cognition_page");
            }else Files.move(staged,target,StandardCopyOption.ATOMIC_MOVE);
            source.remove("text");return extent;
        }finally{Files.deleteIfExists(staged);}
    }
    private java.util.Collection<Extent> writeIncrementalImage(FileChannel output,Image before,JSONObject next)throws Exception{
        JSONObject sources=next.getJSONObject("sources");JSONArray pages=new JSONArray();List<Extent> retained=new ArrayList<>();
        for(String id:new TreeSet<>(keys(sources))){
            JSONObject source=sources.getJSONObject(id);Extent old=before.pages.get(id);
            if(old==null&&source.optString("text","").length()<=PAGE_UNITS)continue;
            Extent extent=incrementalExtent(source,old);retained.add(extent);
            pages.put(new JSONObject().put("id",id).put("units",extent.units).put("sha256",extent.digest).put("blob",extent.blob));
        }
        // Ensure newly named pages survive before publishing a root that refers
        // to them. Power loss may leave only unreachable encrypted orphan pages.
        syncDirectory(directory);
        JSONObject manifest=new JSONObject().put("state",next).put("pages",pages);
        write(output,INCREMENTAL);write(output,seal(manifest.toString().getBytes(StandardCharsets.UTF_8),INCREMENTAL_AAD));
        return retained;
    }
    private void collectUnreferencedPages(java.util.Collection<Extent> extents)throws IOException{
        Set<String> live=new HashSet<>();for(Extent extent:extents)if(extent.blob!=null)live.add(extent.blob);
        try(java.nio.file.DirectoryStream<Path> files=Files.newDirectoryStream(directory,PAGE_PREFIX+"*.sealed")){
            for(Path path:files){
                String name=path.getFileName().toString();
                if(name.matches("cognition-page-[0-9a-f]{64}\\.sealed")&&!live.contains(name))Files.delete(path);
            }
        }
        syncDirectory(directory);
    }
    private boolean persist(Image before,JSONObject next) throws Exception {
        removeAbandonedStages();
        Path staged=Files.createTempFile(directory,"cognition-commit-",".stage");
        java.util.Collection<Extent> retained=List.of();
        try{
            try(FileChannel output=FileChannel.open(staged,StandardOpenOption.WRITE,StandardOpenOption.TRUNCATE_EXISTING)){
                if(incrementalPages||before.incremental)retained=writeIncrementalImage(output,before,next);
                else writeImage(output,before,next);
                output.force(true);
            }
            Files.move(staged,snapshotFile,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
            syncDirectory(directory);
            // Only the newly committed authenticated manifest authorizes this
            // sweep. A failed cleanup is explicit; it does not roll back a
            // committed tombstone or silently advertise physical deletion.
            try{collectUnreferencedPages(retained);return true;}
            catch(IOException cleanupPending){return false;}
        }finally{Files.deleteIfExists(staged);}
    }
    private void removeAbandonedStages() throws IOException {
        for(String pattern:new String[]{"cognition-commit-*.stage",PAGE_PREFIX+"*.stage"}){
            try(java.nio.file.DirectoryStream<Path> files=Files.newDirectoryStream(directory,pattern)){
                for(Path file:files)Files.deleteIfExists(file);
            }
        }
    }
    private static JSONObject initial() throws Exception {
        return new JSONObject().put("schema",1).put("revision",0).put("identity","Elysium")
            .put("sources",new JSONObject()).put("records",new JSONObject()).put("events",new JSONArray())
            .put("tombstones",new JSONObject()).put("preferences",new JSONObject().put("quiet",false).put("visible",true));
    }
    /** Called under both locks. Expiry is itself one durable transition before
     * exposing even a single page; never reacquire the OS lock recursively. */
    private Image liveImage()throws Exception{
        Image image=load();long now=System.currentTimeMillis();
        for(String collection:new String[]{"sources","records"}){
            JSONObject rows=image.data.getJSONObject(collection);boolean staleLinks=false;
            for(String id:keys(rows)){
                JSONObject row=rows.getJSONObject(id);
                if(expired(row,now)){
                    JSONObject next=copy(image.data);
                    pruneUnsupported(next,now);reconcile(next);
                    commit(image,next,"time.advance","clock",new JSONArray(),now);
                    return load();
                }
                JSONArray links=row.optJSONArray("conflicts");
                if(!staleLinks&&"records".equals(collection)&&links!=null&&links.length()>0&&importReference(row))staleLinks=true;
            }
            // Correct legacy derived links on this detached read. The next
            // authorized write rebuilds the persisted index as usual.
            if(staleLinks)rebuildConflicts(rows);
        }
        return image;
    }
    private static JSONObject evidence(Image image,JSONObject row)throws Exception{
        JSONObject out=new JSONObject();Map<String,JSONObject> whole=new HashMap<>();
        expandEvidence(image,row,new HashSet<>(),out,whole);
        // A later support path can narrow a source to one or more exact spans.
        // Read a paged original only if its own entry survived that resolution.
        for(Map.Entry<String,JSONObject> item:whole.entrySet())
            if(out.optJSONObject(item.getKey())==item.getValue())image.materialize(item.getValue());
        return out;
    }
    private static void expandEvidence(Image image,JSONObject row,Set<String> seen,JSONObject out,Map<String,JSONObject> whole) throws Exception {
        if(!seen.add(row.getString("id")))return;
        JSONObject state=image.data;
        JSONArray supports=row.getJSONArray("supports");
        for(int i=0;i<supports.length();i++){
            JSONObject path=supports.getJSONObject(i);JSONArray sources=path.getJSONArray("source_ids"),records=path.getJSONArray("record_ids");
            for(int j=0;j<sources.length();j++){
                String id=sources.getString(j);JSONObject source=state.getJSONObject("sources").optJSONObject(id);
                if(source!=null){
                    JSONObject evidence=copy(source),span=row.optJSONObject("sourceSpan");
                    if(span!=null&&id.equals(span.getString("source_id"))){
                        String passage=spanText(image,span);
                        evidence.put("text",passage).put("text_is_passage",true).put("sourceSpan",copy(span))
                            .put("original_length",image.length(source));
                        JSONObject previous=out.optJSONObject(id);
                        if(previous!=null&&previous.optBoolean("text_is_passage",false)){
                            JSONArray passages=previous.optJSONArray("passages");
                            if(passages==null)previous.put("passages",passages=new JSONArray().put(new JSONObject()
                                .put("sourceSpan",previous.getJSONObject("sourceSpan")).put("text",previous.getString("text"))));
                            boolean duplicate=false;for(int k=0;k<passages.length();k++)
                                if(canonical(passages.getJSONObject(k).getJSONObject("sourceSpan")).equals(canonical(span)))duplicate=true;
                            if(!duplicate)passages.put(new JSONObject().put("sourceSpan",copy(span)).put("text",passage));
                            evidence=previous;
                        }
                    }else if(!out.has(id)&&image.pages.containsKey(id))whole.put(id,evidence);
                    if(!out.has(id)||evidence.optBoolean("text_is_passage",false))out.put(id,evidence);
                }
            }
            for(int j=0;j<records.length();j++){
                String id=records.getString(j);JSONObject record=state.getJSONObject("records").optJSONObject(id);
                if(record!=null){out.put(id,copy(record));expandEvidence(image,record,seen,out,whole);}
            }
        }
    }
    private static void assertLiveScope(JSONObject state,String scope) throws Exception {
        if(scope.startsWith("conversation:")&&state.getJSONObject("tombstones").has(sha256(scope.substring("conversation:".length()))))
            throw new IllegalStateException("conversation_deleted");
    }
    private static String slot(JSONObject row){return row.optString("project","General")+"\n"+row.optString("subject")+"\n"+row.optString("predicate");}
    private static long expiry(JSONObject row){return Math.max(0L,row.optLong("expires_at_ms",0L));}
    private static boolean expired(JSONObject row,long now){long until=expiry(row);return until>0&&until<=now;}
    private static Set<String> tokens(String text){
        Set<String> terms=new LinkedHashSet<>();
        String normalized=Normalizer.normalize(text,Normalizer.Form.NFKC).toLowerCase(Locale.ROOT);
        for(String token:normalized.split("[^\\p{L}\\p{N}_.-]+"))if(!token.isBlank())terms.add(token);
        return terms;
    }
    private static JSONArray filtered(Image image,String category,boolean full) throws Exception {
        JSONObject records=image.data.getJSONObject("records");
        JSONArray out=new JSONArray();for(String id:new TreeSet<>(keys(records))){
            JSONObject row=records.getJSONObject(id);
            if(category.equals(row.optString("category"))&&row.optBoolean("active",true))out.put(full?hydrate(image,copy(row)):copy(row));
        }return out;
    }
    private static JSONObject hydrate(Image image,JSONObject row) throws Exception {
        JSONObject span=row.optJSONObject("sourceSpan");
        if(span!=null){String passage=spanText(image,span);row.put("text",passage);if(passageValue(row,span))row.put("value",passage);}
        return row;
    }
    private static JSONObject validatedSpan(Image image,JSONObject requested) throws Exception {
        String id=requested.getString("source_id");JSONObject source=image.data.getJSONObject("sources").optJSONObject(id);
        if(source==null)throw new IllegalArgumentException("source_span_requires_exact_original");
        int length=image.length(source);String digest=source.getString("sha256");
        int start=requested.getInt("start"),end=requested.getInt("end");
        if(requested.getDouble("start")!=start||requested.getDouble("end")!=end)
            throw new IllegalArgumentException("source_span_requires_integer_offsets");
        if(start<0||end<=start||end>length||image.splitsPair(source,start)||image.splitsPair(source,end))
            throw new IllegalArgumentException("invalid_source_span");
        String expected=requested.optString("source_sha256",requested.optString("sha256",digest));
        if(!digest.equals(expected))throw new IllegalArgumentException("source_span_revision_changed");
        return new JSONObject().put("source_id",id).put("start",start).put("end",end).put("source_sha256",digest).put("offset_unit","UTF-16");
    }
    private static JSONObject spanSource(Image image,JSONObject span)throws Exception{
        JSONObject source=image.data.getJSONObject("sources").getJSONObject(span.getString("source_id"));
        if(!source.getString("sha256").equals(span.getString("source_sha256")))throw new IllegalStateException("source_span_revision_changed");
        return source;
    }
    private static String spanText(Image image,JSONObject span) throws Exception {
        return image.text(spanSource(image,span),span.getInt("start"),span.getInt("end"));
    }
    private static Set<String> keys(JSONObject object) {Set<String> out=new LinkedHashSet<>();for(Iterator<String> it=object.keys();it.hasNext();)out.add(it.next());return out;}
    private static JSONArray values(JSONObject object) throws Exception {JSONArray out=new JSONArray();for(String id:keys(object))out.put(object.getJSONObject(id));return out;}
    private static JSONObject copy(JSONObject object) throws Exception {return new JSONObject(object.toString());}
    private static String required(JSONObject object,String key) throws Exception {String value=object.getString(key);if(value.isBlank())throw new IllegalArgumentException("missing_"+key);return value;}
    private static String sha256(String text) throws Exception {return hex(MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8)));}
    private static String hex(byte[] digest){StringBuilder out=new StringBuilder();for(byte b:digest)out.append(String.format(Locale.ROOT,"%02x",b&255));return out.toString();}
    private static String canonical(Object value) throws Exception {
        if(value==null||value==JSONObject.NULL)return "null";
        if(value instanceof JSONObject){JSONObject o=(JSONObject)value;StringBuilder b=new StringBuilder("{");boolean first=true;for(String k:new TreeSet<>(keys(o))){if(!first)b.append(',');first=false;b.append(JSONObject.quote(k)).append(':').append(canonical(o.get(k)));}return b.append('}').toString();}
        if(value instanceof JSONArray){JSONArray a=(JSONArray)value;StringBuilder b=new StringBuilder("[");for(int i=0;i<a.length();i++){if(i>0)b.append(',');b.append(canonical(a.get(i)));}return b.append(']').toString();}
        if(value instanceof String)return JSONObject.quote((String)value);
        return value.toString();
    }
}
