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
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;
import java.security.MessageDigest;
import java.text.Normalizer;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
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
 * This first storage backend materializes the active working set; it does not
 * claim million-token lazy Library retrieval or semantic language competence.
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
    private JSONObject state;
    private Map<String,Set<String>> postings=new HashMap<>();
    private long indexRevision=-1;

    public ControlCognitiveStore(File directory,SecretKey key) throws Exception {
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
                removeAbandonedStages();state=load();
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
                JSONObject before=load(),next=copy(before);
                long now=System.currentTimeMillis();
                assertLiveScope(next,scope);
                JSONArray affected=new JSONArray();
                switch(kind) {
                    case "source.put": affected.put(putSource(next,payload,scope,now));break;
                    case "memory.put": affected.put(putRecord(next,payload,scope,now,"memory"));break;
                    case "world.observe": affected.put(putRecord(next,payload,scope,now,"world"));break;
                    case "experience": affected.put(putRecord(next,payload,scope,now,"experience"));break;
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
                return commit(before,next,kind,scope,affected,now);
            }
        }
    }

    /** Returns detached values. Callers cannot mutate persisted state by alias. */
    public JSONObject snapshot() throws Exception {
        synchronized(processLock){
            state=load();expireDue();
            JSONObject out=copy(state);
            JSONObject affect=ControlAffect.derive(values(state.getJSONObject("records")),System.currentTimeMillis());
            out.put("affect",affect).put("personality",affect.getJSONObject("personality"));
            out.put("memory",filtered(state.getJSONObject("records"),"memory",false));
            out.put("world",filtered(state.getJSONObject("records"),"world",false));
            out.put("storage_backend","encrypted_atomic_working_set");
            return out;
        }
    }

    /** Exact lexical retrieval with project scoping and evidence expansion.
     * Query matching is a retrieval primitive, not claimed language intelligence.
     * Full original text and provenance are returned, never summary substitutes. */
    public JSONArray recall(String query,String project,int limit) throws Exception {
        if(query==null||project==null||limit<1)throw new IllegalArgumentException("invalid_recall_request");
        synchronized(processLock){
            state=load();expireDue();rebuildIndex();
            Set<String> terms=tokens(query),candidates=new HashSet<>();
            if(terms.isEmpty())candidates.addAll(keys(state.getJSONObject("records")));
            else for(String term:terms)candidates.addAll(postings.getOrDefault(term,Set.of()));
            List<JSONObject> selected=new ArrayList<>();
            JSONObject records=state.getJSONObject("records");long now=System.currentTimeMillis();
            for(String id:candidates){
                JSONObject row=records.getJSONObject(id);
                if(!row.optBoolean("active",true)||"experience".equals(row.optString("category"))||expired(row,now))continue;
                String p=row.optString("project","General");
                // '*' is an explicit owner-selected search across projects.
                // Named scopes retain the same project + General boundary.
                if(!"*".equals(project)&&!p.equals(project)&&!p.equals("General"))continue;
                Set<String> words=tokens(searchable(state,row));
                int overlap=0;for(String t:terms)if(words.contains(t))overlap++;
                if(!terms.isEmpty()&&overlap==0)continue;
                double relevance=(terms.isEmpty()?0:(double)overlap/terms.size())+
                    (p.equals(project)?0.2:0)+0.1*row.optDouble("importance",0.5);
                selected.add(copy(row).put("relevance",relevance));
            }
            selected.sort(Comparator.comparingDouble((JSONObject r)->r.optDouble("relevance")).reversed()
                .thenComparing(Comparator.comparingLong((JSONObject r)->r.optLong("created_ms")).reversed())
                .thenComparing(r->r.optString("id")));
            JSONArray result=new JSONArray();
            for(JSONObject row:selected){
                if(result.length()>=limit)break;
                JSONObject evidence=new JSONObject();
                expandEvidence(state,row,new HashSet<>(),evidence);
                row.put("evidence",evidence);result.put(hydrate(state,row));
            }
            return result;
        }
    }

    /** Removes content, dependent paths, retrieval, events and experiential state.
     * Independent task/Knowledge sources survive only explicit retention authority.
     * Tombstones prevent stale writers from resurrecting a deleted conversation. */
    public JSONObject deleteConversation(String conversationId) throws Exception {
        if(conversationId==null||conversationId.isBlank())throw new IllegalArgumentException("invalid_conversation_id");
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                JSONObject before=load(),next=copy(before),sources=next.getJSONObject("sources");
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
                JSONObject receipt=commit(before,next,"conversation.delete","tombstone:"+digest,new JSONArray(),System.currentTimeMillis());
                return receipt.put("removed_sources",before.getJSONObject("sources").length()-sources.length())
                    .put("removed_records",prior.size()).put("tombstone",digest)
                    .put("retained_independent_records",records.length());
            }
        }
    }

    /** Explicit owner cleanup of an acquired source and all exclusive derivatives. */
    public JSONObject deleteSource(String sourceId) throws Exception {return removeEvidence(sourceId,null);}

    /** Forget a derived memory and its exclusive dependants. Original independently
     * governed source material is retained, and this distinction is in the receipt. */
    public JSONObject forgetMemory(String recordId) throws Exception {return removeEvidence(null,recordId);}

    private JSONObject removeEvidence(String sourceId,String recordId) throws Exception {
        String target=sourceId==null?recordId:sourceId;
        if(target==null||target.isBlank())throw new IllegalArgumentException("deletion_requires_exact_id");
        synchronized(processLock){
            try(FileChannel channel=FileChannel.open(lockFile,StandardOpenOption.CREATE,StandardOpenOption.WRITE);
                FileLock ignored=channel.lock()) {
                JSONObject before=load(),next=copy(before),sources=next.getJSONObject("sources"),records=next.getJSONObject("records");
                Set<String> previous=new HashSet<>(keys(records));boolean existed;
                if(sourceId!=null)existed=sources.remove(sourceId)!=null;
                else existed=records.remove(recordId)!=null;
                String token=(sourceId==null?"record:":"source:")+sha256(target);
                next.getJSONObject("tombstones").put(token,System.currentTimeMillis());
                pruneUnsupported(next,System.currentTimeMillis());reconcile(next);
                previous.removeAll(keys(records));
                Set<String> removed=new HashSet<>(previous);if(sourceId!=null)removed.add(sourceId);
                JSONArray events=next.getJSONArray("events"),retained=new JSONArray();
                for(int i=0;i<events.length();i++){
                    JSONObject event=events.getJSONObject(i);JSONArray affected=event.optJSONArray("affected");boolean discarded=false;
                    if(affected!=null)for(int j=0;j<affected.length();j++)if(removed.contains(affected.getString(j)))discarded=true;
                    if(!discarded)retained.put(event);
                }
                next.put("events",retained);
                return commit(before,next,sourceId==null?"memory.forget":"source.delete","tombstone:"+token,new JSONArray(),System.currentTimeMillis())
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

    private String putRecord(JSONObject next,JSONObject input,String scope,long now,String category) throws Exception {
        JSONObject row=copy(input);
        JSONObject span=row.optJSONObject("sourceSpan");
        if(span==null)span=row.optJSONObject("source_span");
        if(span!=null){
            span=validatedSpan(next,span);row.put("sourceSpan",span);row.remove("source_span");
            String passage=spanText(next,span);
            if(passage.equals(row.optString("text")))row.remove("text");
            if(row.opt("value") instanceof String&&passage.equals(row.getString("value")))row.remove("value");
        }
        String text=row.optString("text",row.opt("value")==null?"":canonical(row.opt("value")));
        String epistemic=row.optString("epistemic","world".equals(category)?"observation":"inference");
        if(!EPISTEMIC.contains(epistemic))throw new IllegalArgumentException("invalid_epistemic_status");
        row.put("category",category).put("text",text).put("epistemic",epistemic)
            .put("project",row.optString("project","General"));
        if(!row.has("subject"))row.put("subject",span==null?"note:"+sha256(text):"source:"+span.getString("source_id")+":"+span.getInt("start")+":"+span.getInt("end"));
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
        String fingerprint=sha256(category+"\n"+slot(row)+"\n"+canonical(row.get("value"))+"\n"+epistemic+"\n"+text+"\n"+canonical(supersedes)+"\n"+(span==null?"":canonical(span))+
            ("experience".equals(category)?"\n"+canonical(row.getJSONObject("appraisal"))+"\n"+row.optString("id",UUID.randomUUID().toString()):""));
        JSONObject records=next.getJSONObject("records");
        for(String id:keys(records)){
            JSONObject old=records.getJSONObject(id);
            if(fingerprint.equals(old.optString("fingerprint"))){
                JSONArray merged=old.getJSONArray("supports");
                Set<String> known=new HashSet<>();for(int i=0;i<merged.length();i++)known.add(canonical(merged.getJSONObject(i)));
                for(int i=0;i<support.length();i++)if(known.add(canonical(support.getJSONObject(i))))merged.put(support.getJSONObject(i));
                old.put("updated_ms",now);return id;
            }
        }
        String id=row.optString("id",UUID.randomUUID().toString());
        if(id.isBlank())throw new IllegalArgumentException("memory_requires_nonempty_id");
        if(next.getJSONObject("tombstones").has("record:"+sha256(id)))throw new IllegalStateException("memory_forgotten");
        if(records.has(id))throw new IllegalArgumentException("immutable_record_id_conflict");
        row.put("id",id).put("fingerprint",fingerprint).put("created_ms",now).put("updated_ms",now)
            .put("active",true).put("scope",scope);
        records.put(id,row);return id;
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

    private static void pruneUnsupported(JSONObject next,long now) throws Exception {
        JSONObject sources=next.getJSONObject("sources"),records=next.getJSONObject("records");
        for(String id:new ArrayList<>(keys(sources)))if(expired(sources.getJSONObject(id),now))sources.remove(id);
        // Least grounded fixed point, not just pointer existence: mutually
        // dependent records cannot preserve deleted information in a cycle.
        Set<String> grounded=new HashSet<>();boolean changed;
        do{
            changed=false;
            for(String id:keys(records)){
                if(grounded.contains(id))continue;
                JSONObject row=records.getJSONObject(id);if(expired(row,now))continue;
                JSONArray old=row.getJSONArray("supports");
                for(int i=0;i<old.length();i++){
                    JSONObject path=old.getJSONObject(i);boolean exists=true;
                    JSONArray s=path.getJSONArray("source_ids"),r=path.getJSONArray("record_ids");
                    for(int j=0;j<s.length();j++)if(!sources.has(s.getString(j)))exists=false;
                    for(int j=0;j<r.length();j++)if(!grounded.contains(r.getString(j)))exists=false;
                    if(exists){grounded.add(id);changed=true;break;}
                }
            }
        }while(changed);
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

    private static void reconcile(JSONObject next) throws Exception {
        JSONObject records=next.getJSONObject("records");
        Map<String,List<String>> slots=new HashMap<>();
        for(String id:keys(records)){
            JSONObject row=records.getJSONObject(id);row.put("active",true).put("conflicts",new JSONArray());row.remove("superseded_by");row.remove("inactive_reason");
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
        Set<String> current=new HashSet<>();boolean changed;
        do{
            changed=false;
            for(String id:keys(records)){
                JSONObject row=records.getJSONObject(id);
                if(current.contains(id)||row.has("superseded_by"))continue;
                JSONArray supports=row.getJSONArray("supports");
                for(int i=0;i<supports.length();i++){
                    JSONArray dependencies=supports.getJSONObject(i).getJSONArray("record_ids");boolean allCurrent=true;
                    for(int j=0;j<dependencies.length();j++)if(!current.contains(dependencies.getString(j)))allCurrent=false;
                    if(allCurrent){current.add(id);changed=true;break;}
                }
            }
        }while(changed);
        for(String id:keys(records))if(!current.contains(id)){
            JSONObject row=records.getJSONObject(id);row.put("active",false)
                .put("inactive_reason",row.has("superseded_by")?"superseded":"superseded_evidence");
        }
        for(String id:keys(records)){
            JSONObject row=records.getJSONObject(id);
            if(row.optBoolean("active")&&!"experience".equals(row.optString("category")))slots.computeIfAbsent(slot(row),unused->new ArrayList<>()).add(id);
        }
        for(List<String> group:slots.values())for(String id:group){
            JSONObject row=records.getJSONObject(id);JSONArray conflicts=row.getJSONArray("conflicts");
            for(String other:group)if(!other.equals(id)&&!canonical(row.get("value")).equals(canonical(records.getJSONObject(other).get("value"))))conflicts.put(other);
        }
    }

    private JSONObject commit(JSONObject before,JSONObject next,String kind,String scope,JSONArray affected,long now) throws Exception {
        long revision=before.getLong("revision")+1;String eventId=UUID.randomUUID().toString();
        JSONObject event=new JSONObject().put("id",eventId).put("revision",revision).put("kind",kind)
            .put("scope",scope).put("at_ms",now).put("affected",affected);
        next.getJSONArray("events").put(event);next.put("revision",revision).put("updated_ms",now);
        persist(next);state=next;indexRevision=-1;
        return new JSONObject().put("ok",true).put("committed",true).put("revision",revision)
            .put("event_id",eventId).put("kind",kind).put("affected",new JSONArray(affected.toString()));
    }

    private JSONObject load() throws Exception {
        if(!Files.exists(snapshotFile))return initial();
        byte[] sealed=Files.readAllBytes(snapshotFile);
        if(sealed.length<36||!Arrays.equals(MAGIC,Arrays.copyOf(sealed,8)))throw new IOException("invalid_cognition_snapshot_header");
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,Arrays.copyOfRange(sealed,8,20)));cipher.updateAAD(AAD);
        byte[] plain=cipher.doFinal(sealed,20,sealed.length-20);
        try{
            JSONObject decoded=new JSONObject(new String(plain,StandardCharsets.UTF_8));
            if(decoded.getInt("schema")!=1||decoded.getLong("revision")<0)throw new IOException("unsupported_cognition_schema");
            decoded.getJSONObject("sources");decoded.getJSONObject("records");decoded.getJSONArray("events");decoded.getJSONObject("tombstones");decoded.getJSONObject("preferences");
            return decoded;
        }finally{Arrays.fill(plain,(byte)0);}
    }
    private void persist(JSONObject next) throws Exception {
        removeAbandonedStages();
        byte[] plain=next.toString().getBytes(StandardCharsets.UTF_8),sealed;
        try{
            Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);cipher.updateAAD(AAD);
            byte[] nonce=cipher.getIV();if(nonce.length!=12)throw new IOException("unexpected_cognition_nonce");
            byte[] body=cipher.doFinal(plain);sealed=ByteBuffer.allocate(20+body.length).put(MAGIC).put(nonce).put(body).array();
        }finally{Arrays.fill(plain,(byte)0);}
        Path staged=Files.createTempFile(directory,"cognition-commit-",".stage");
        try{
            try(FileChannel output=FileChannel.open(staged,StandardOpenOption.WRITE,StandardOpenOption.TRUNCATE_EXISTING)){
                ByteBuffer buffer=ByteBuffer.wrap(sealed);while(buffer.hasRemaining())output.write(buffer);output.force(true);
            }
            Files.move(staged,snapshotFile,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
            // Directory sync is available on Android/Linux. If a host rejects
            // directory channels, the atomic authenticated snapshot still holds.
            try(FileChannel dir=FileChannel.open(directory,StandardOpenOption.READ)){dir.force(true);}
            catch(IOException unsupportedDirectorySync){/* Native filesystem durability differs; no runtime qualification inferred. */}
        }finally{Files.deleteIfExists(staged);Arrays.fill(sealed,(byte)0);}
    }
    private void removeAbandonedStages() throws IOException {
        try(java.nio.file.DirectoryStream<Path> files=Files.newDirectoryStream(directory,"cognition-commit-*.stage")){
            for(Path file:files)Files.deleteIfExists(file);
        }
    }
    private static JSONObject initial() throws Exception {
        return new JSONObject().put("schema",1).put("revision",0).put("identity","Elysium")
            .put("sources",new JSONObject()).put("records",new JSONObject()).put("events",new JSONArray())
            .put("tombstones",new JSONObject()).put("preferences",new JSONObject().put("quiet",false).put("visible",true));
    }
    private void rebuildIndex() throws Exception {
        if(indexRevision==state.getLong("revision"))return;
        postings=new HashMap<>();JSONObject rows=state.getJSONObject("records");
        for(String id:keys(rows)){
            JSONObject row=rows.getJSONObject(id);if(!row.optBoolean("active",true))continue;
            for(String term:tokens(searchable(state,row)))postings.computeIfAbsent(term,unused->new HashSet<>()).add(id);
        }
        indexRevision=state.getLong("revision");
    }
    private void expireDue() throws Exception {
        long now=System.currentTimeMillis();
        for(String collection:new String[]{"sources","records"}){
            JSONObject rows=state.getJSONObject(collection);
            for(String id:keys(rows))if(expired(rows.getJSONObject(id),now)){
                apply("time.advance",new JSONObject(),"clock");return;
            }
        }
    }
    private static void expandEvidence(JSONObject state,JSONObject row,Set<String> seen,JSONObject out) throws Exception {
        if(!seen.add(row.getString("id")))return;
        JSONArray supports=row.getJSONArray("supports");
        for(int i=0;i<supports.length();i++){
            JSONObject path=supports.getJSONObject(i);JSONArray sources=path.getJSONArray("source_ids"),records=path.getJSONArray("record_ids");
            for(int j=0;j<sources.length();j++){
                String id=sources.getString(j);JSONObject source=state.getJSONObject("sources").optJSONObject(id);
                if(source!=null){
                    JSONObject evidence=copy(source),span=row.optJSONObject("sourceSpan");
                    if(span!=null&&id.equals(span.getString("source_id"))){
                        String passage=spanText(state,span);
                        evidence.put("text",passage).put("text_is_passage",true).put("sourceSpan",copy(span))
                            .put("original_length",source.optString("text").length());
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
                    }
                    if(!out.has(id)||evidence.optBoolean("text_is_passage",false))out.put(id,evidence);
                }
            }
            for(int j=0;j<records.length();j++){
                String id=records.getString(j);JSONObject record=state.getJSONObject("records").optJSONObject(id);
                if(record!=null){out.put(id,copy(record));expandEvidence(state,record,seen,out);}
            }
        }
    }
    private static void assertLiveScope(JSONObject state,String scope) throws Exception {
        if(scope.startsWith("conversation:")&&state.getJSONObject("tombstones").has(sha256(scope.substring("conversation:".length()))))
            throw new IllegalStateException("conversation_deleted");
    }
    private static String slot(JSONObject row){return row.optString("project","General")+"\n"+row.optString("subject")+"\n"+row.optString("predicate");}
    private static boolean expired(JSONObject row,long now){long until=row.optLong("expires_at_ms",0);return until>0&&until<=now;}
    private static String searchable(JSONObject state,JSONObject row) throws Exception {
        JSONObject span=row.optJSONObject("sourceSpan");
        return row.optString("text")+" "+row.optString("subject")+" "+row.optString("predicate")+" "+row.optString("value")+" "+row.optString("project")+
            (span==null?"":" "+spanText(state,span));
    }
    private static Set<String> tokens(String text){
        Set<String> terms=new LinkedHashSet<>();
        String normalized=Normalizer.normalize(text,Normalizer.Form.NFKC).toLowerCase(Locale.ROOT);
        for(String token:normalized.split("[^\\p{L}\\p{N}_.-]+"))if(!token.isBlank())terms.add(token);
        return terms;
    }
    private JSONArray filtered(JSONObject records,String category,boolean includeHistory) throws Exception {
        JSONArray out=new JSONArray();for(String id:new TreeSet<>(keys(records))){
            JSONObject row=records.getJSONObject(id);
            if(category.equals(row.optString("category"))&&(includeHistory||row.optBoolean("active",true)))out.put(hydrate(state,copy(row)));
        }return out;
    }
    private static JSONObject hydrate(JSONObject state,JSONObject row) throws Exception {
        JSONObject span=row.optJSONObject("sourceSpan");
        if(span!=null){String passage=spanText(state,span);row.put("text",passage);if(canonical(row.opt("value")).equals(canonical(span)))row.put("value",passage);}
        return row;
    }
    private static JSONObject validatedSpan(JSONObject state,JSONObject requested) throws Exception {
        String id=requested.getString("source_id");JSONObject source=state.getJSONObject("sources").optJSONObject(id);
        if(source==null||!source.has("text"))throw new IllegalArgumentException("source_span_requires_exact_original");
        String text=source.getString("text"),digest=source.optString("sha256",sha256(text));
        int start=requested.getInt("start"),end=requested.getInt("end");
        if(requested.getDouble("start")!=start||requested.getDouble("end")!=end)
            throw new IllegalArgumentException("source_span_requires_integer_offsets");
        if(start<0||end<=start||end>text.length()||splitsSurrogate(text,start)||splitsSurrogate(text,end))
            throw new IllegalArgumentException("invalid_source_span");
        String expected=requested.optString("source_sha256",requested.optString("sha256",digest));
        if(!digest.equals(expected))throw new IllegalArgumentException("source_span_revision_changed");
        return new JSONObject().put("source_id",id).put("start",start).put("end",end).put("source_sha256",digest).put("offset_unit","UTF-16");
    }
    private static String spanText(JSONObject state,JSONObject span) throws Exception {
        JSONObject source=state.getJSONObject("sources").getJSONObject(span.getString("source_id"));
        String text=source.getString("text");
        if(!source.getString("sha256").equals(span.getString("source_sha256")))throw new IllegalStateException("source_span_revision_changed");
        return text.substring(span.getInt("start"),span.getInt("end"));
    }
    private static boolean splitsSurrogate(String text,int at){return at>0&&at<text.length()&&Character.isHighSurrogate(text.charAt(at-1))&&Character.isLowSurrogate(text.charAt(at));}
    private static Set<String> keys(JSONObject object) {Set<String> out=new LinkedHashSet<>();for(Iterator<String> it=object.keys();it.hasNext();)out.add(it.next());return out;}
    private static JSONArray values(JSONObject object) throws Exception {JSONArray out=new JSONArray();for(String id:keys(object))out.put(object.getJSONObject(id));return out;}
    private static JSONObject copy(JSONObject object) throws Exception {return new JSONObject(object.toString());}
    private static String required(JSONObject object,String key) throws Exception {String value=object.getString(key);if(value.isBlank())throw new IllegalArgumentException("missing_"+key);return value;}
    private static String sha256(String text) throws Exception {byte[] digest=MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8));StringBuilder out=new StringBuilder();for(byte b:digest)out.append(String.format(Locale.ROOT,"%02x",b&255));return out.toString();}
    private static String canonical(Object value) throws Exception {
        if(value==null||value==JSONObject.NULL)return "null";
        if(value instanceof JSONObject){JSONObject o=(JSONObject)value;StringBuilder b=new StringBuilder("{");boolean first=true;for(String k:new TreeSet<>(keys(o))){if(!first)b.append(',');first=false;b.append(JSONObject.quote(k)).append(':').append(canonical(o.get(k)));}return b.append('}').toString();}
        if(value instanceof JSONArray){JSONArray a=(JSONArray)value;StringBuilder b=new StringBuilder("[");for(int i=0;i<a.length();i++){if(i>0)b.append(',');b.append(canonical(a.get(i)));}return b.append(']').toString();}
        if(value instanceof String)return JSONObject.quote((String)value);
        return value.toString();
    }
}
