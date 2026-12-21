package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicReference;

/** Executes actual encryption, evidence transitions and restart/concurrency. */
public final class ControlCognitiveStoreTest {
    private static int assertions;
    private static void check(boolean value,String why){assertions++;if(!value)throw new AssertionError(why);}
    private interface Checked {void run() throws Exception;}
    private static void rejects(Checked operation,String why) throws Exception {
        assertions++;try{operation.run();}catch(Exception expected){return;}throw new AssertionError(why);
    }
    private static JSONObject obj(String json) throws Exception{return new JSONObject(json);}
    private static JSONObject source(String id,String text) throws Exception {
        return new JSONObject().put("id",id).put("kind","project").put("project","Engineering").put("text",text).put("revision","source-r1");
    }
    private static JSONObject row(String id,String subject,String predicate,Object value,String source) throws Exception {
        return new JSONObject().put("id",id).put("project","Engineering").put("subject",subject)
            .put("predicate",predicate).put("value",value).put("epistemic","observation")
            .put("source_ids",new JSONArray().put(source));
    }
    private static void scalarRecall(SecretKey key)throws Exception{
        ControlCognitiveStore store=new ControlCognitiveStore(Files.createTempDirectory("control-scalar-").toFile(),key);
        String scope="project:Engineering";
        store.apply("source.put",source("schedule","Synthetic workshop state and durations"),scope);
        store.apply("world.observe",row("booked","Workshop","booking_confirmed",true,"schedule"),scope);
        store.apply("world.observe",row("due","Workshop","payment_due",false,"schedule"),scope);
        store.apply("world.observe",row("early","Morning","duration",20,"schedule"),scope);
        store.apply("world.observe",row("late","Evening","duration",45,"schedule"),scope);
        JSONObject unnamed=row("anonymous","placeholder","pinned",true,"schedule");unnamed.remove("subject");
        store.apply("world.observe",unnamed,scope);
        store.apply("world.observe",row("prose","Workshop","notes",true,"schedule").put("text","Bring a notebook."),scope);
        store.apply("world.observe",row("seats","Hall · A","capacity: seats",15,"schedule"),scope);
        JSONObject receipt=new JSONObject().put("records",store.recall("","Engineering",7));
        String original=receipt.toString(),shown=ControlCognitiveResult.render("memory.recall",receipt);
        check(shown.contains("Workshop · booking_confirmed: true\n")&&shown.contains("Workshop · payment_due: false\n"),
            "boolean values lost their properties");
        check(shown.contains("Morning · duration: 20\n")&&shown.contains("Evening · duration: 45\n"),
            "numeric values lost their subjects");
        check(shown.contains("\"Hall · A\" · \"capacity: seats\": 15\n"),"label punctuation blurred field boundaries");
        check(shown.contains("Bring a notebook.\nobservation · Engineering")&&!shown.contains("Workshop · notes")
            &&!shown.contains("note:")&&!shown.contains("schedule")&&original.equals(receipt.toString()),
            "scalar labels changed explicit prose, revealed internal labels or mutated the receipt");
    }
    private static void evidenceLifetimes(SecretKey key)throws Exception{
        File dir=Files.createTempDirectory("control-cognition-lifetime-").toFile();
        ControlCognitiveStore store=new ControlCognitiveStore(dir,key);
        String project="project:Engineering";
        store.apply("source.put",source("independent","Independent project reference"),project);
        store.apply("source.put",source("chat","Synthetic original").put("kind","conversation")
            .put("conversation_id","removed"),"conversation:removed");
        store.apply("memory.put",row("decision","workspace","mode","privatefixture","chat"),"conversation:removed");
        store.apply("memory.put",new JSONObject().put("id","dependent").put("text","privatefixture consequence")
            .put("project","Engineering").put("record_ids",new JSONArray().put("decision")),project);
        // An expired observation must not inherit the lifetime of an identical
        // live value and keep that value (or its dependants) after chat erasure.
        store.apply("memory.put",row("expired","workspace","mode","privatefixture","independent")
            .put("expires_at_ms",1),project);
        store.deleteConversation("removed");
        check(new ControlCognitiveStore(dir,key).recall("privatefixture","Engineering",5).length()==0,
            "expired corroboration kept deleted conversation memory and dependent records alive");

        long until=4_102_444_800_000L;
        for(String id:new String[]{"a","b"})store.apply("source.put",source(id,"Preview "+id)
            .put("kind","conversation").put("conversation_id","preview"),"conversation:preview");
        store.apply("world.observe",row("temporary","guide","colour","indigo","a").put("expires_at_ms",until),"conversation:preview");
        store.apply("world.observe",row("durable","guide","colour","indigo","independent"),project);
        store.apply("world.observe",row("no-expiry","guide","colour","indigo","b").put("expires_at_ms",0),"conversation:preview");
        store.apply("world.observe",row("implicit-no-expiry","guide","colour","indigo","a"),"conversation:preview");
        store.apply("world.observe",row("same-window","guide","colour","indigo","b").put("expires_at_ms",until),"conversation:preview");
        store.apply("world.observe",row("other-window","guide","colour","indigo","b").put("expires_at_ms",until+1),"conversation:preview");
        JSONObject rows=store.metadataSnapshot().getJSONObject("records");
        check(rows.has("durable")&&!rows.getJSONObject("durable").has("expires_at_ms"),
            "independent observation inherited a temporary deadline");
        check(rows.getJSONObject("durable").getJSONArray("supports").length()==1,
            "project evidence unexpectedly absorbed a private Chat's observation");
        check(rows.getJSONObject("no-expiry").getJSONArray("supports").length()==2&&!rows.has("implicit-no-expiry"),
            "explicit zero and omitted expiry no longer deduplicate within the same private Chat");
        check(rows.getJSONObject("temporary").getJSONArray("supports").length()==2&&!rows.has("same-window"),
            "equal lifetimes no longer deduplicate independent supports");
        check(rows.getJSONObject("other-window").getLong("expires_at_ms")==until+1
            &&rows.getJSONObject("durable").getJSONArray("conflicts").length()==0,
            "different deadlines merged or invented a value disagreement");
        long revision=store.metadataSnapshot().getLong("revision");
        rejects(()->store.apply("world.observe",row("durable","guide","colour","indigo","independent")
            .put("expires_at_ms",until+2),project),"immutable identity accepted a changed deadline");
        check(store.metadataSnapshot().getLong("revision")==revision,"rejected deadline rewrite mutated the store");
        store.deleteConversation("preview");
        JSONArray found=new ControlCognitiveStore(dir,key).recall("indigo","Engineering",5);
        check(found.length()==1&&found.getJSONObject(0).getString("id").equals("durable")
            &&!found.getJSONObject(0).has("expires_at_ms")&&!found.toString().contains("Preview"),
            "removing temporary evidence changed independent lifetime or attribution");
    }
    private static void conversationEvidenceIsolation(SecretKey key)throws Exception{
        File dir=Files.createTempDirectory("control-scoped-reopen-").toFile();
        ControlCognitiveStore store=new ControlCognitiveStore(dir,key);
        String project="Engineering";
        for(String chat:new String[]{"first-chat","second-chat"}){
            String scope="conversation:"+chat;
            store.apply("source.put",source(chat+"-evidence","original excerpt from "+chat)
                .put("kind","conversation").put("conversation_id",chat),scope);
            store.apply("world.observe",row(chat+"-note","workspace","finish","copper-tone",chat+"-evidence"),scope);
        }
        store.apply("source.put",source("project-evidence","ordinary project observation"),"project:Engineering");
        store.apply("world.observe",row("project-note","workspace","shelving","steel-surface","project-evidence"),"project:Engineering");
        store.apply("source.put",source("private-evidence","exclusive shelving detail from one Chat")
            .put("kind","conversation").put("conversation_id","first-chat"),"conversation:first-chat");
        store.apply("world.observe",row("private-note","workspace","shelving","steel-surface","private-evidence"),"conversation:first-chat");

        ControlCognitiveStore reopened=new ControlCognitiveStore(dir,key);
        JSONArray projectOnly=reopened.recall("steel-surface",project,5,"unrelated-chat");
        check(projectOnly.length()==1&&"project-note".equals(projectOnly.getJSONObject(0).getString("id"))&&
            !projectOnly.toString().contains("exclusive shelving detail"),"private observation's exact evidence merged into project-visible memory");
        JSONArray scopedAndProject=reopened.recall("steel-surface",project,5,"first-chat");
        check(scopedAndProject.length()==2,"first Chat lost its distinct evidence record when a project fact matched it");
        for(String chat:new String[]{"first-chat","second-chat"}){
            JSONArray found=reopened.recall("copper-tone",project,5,chat);
            check(found.length()==1,"reopened Chat lost its own matching observation: "+chat);
            JSONObject observation=found.getJSONObject(0),evidence=observation.getJSONObject("evidence");
            check((chat+"-note").equals(observation.getString("id"))&&evidence.length()==1&&
                ("original excerpt from "+chat).equals(evidence.getJSONObject(chat+"-evidence").getString("text")),
                "reopened Chat observed another conversation's original evidence: "+chat);
        }
        long revision=reopened.metadataSnapshot().getLong("revision");
        rejects(()->reopened.apply("world.observe",row("first-chat-note","workspace","finish","copper-tone","second-chat-evidence"),
            "conversation:second-chat"),"explicit record ID accepted a different Chat's evidence");
        check(reopened.metadataSnapshot().getLong("revision")==revision,"cross-Chat collision mutated sealed records");
        reopened.deleteConversation("first-chat");
        ControlCognitiveStore afterDelete=new ControlCognitiveStore(dir,key);
        check(afterDelete.recall("copper-tone",project,5,"first-chat").length()==0&&
            afterDelete.recall("copper-tone",project,5,"unrelated-chat").length()==0,
            "erasure promoted another Chat's exclusively conversational observation");
        JSONArray kept=afterDelete.recall("copper-tone",project,5,"second-chat");
        check(kept.length()==1&&"second-chat-note".equals(kept.getJSONObject(0).getString("id"))&&
            !kept.toString().contains("first-chat"),"removing one Chat changed another Chat's evidence");
    }
    private static void removeSupersededEvidence(SecretKey key)throws Exception{
        for(String removal:new String[]{"conversation","source","memory"}){
            File dir=Files.createTempDirectory("control-cognition-supersession-").toFile();
            ControlCognitiveStore store=new ControlCognitiveStore(dir,key);
            String independent="project:Engineering",chat="conversation:revisions",erased="reviewed-old-"+removal;
            store.apply("source.put",source("project","Project specification"),independent);
            store.apply("source.put",source("chat","Draft opinion").put("kind","conversation")
                .put("conversation_id","revisions"),chat);
            store.apply("world.observe",row(erased,"export","format","draft","chat"),chat);
            store.apply("world.observe",row("earlier","export","format","first","project"),independent);
            store.apply("world.observe",row("current","export","format","final","project")
                .put("supersedes",new JSONArray().put(erased).put("earlier")),independent);
            JSONObject before=store.metadataSnapshot().getJSONObject("records").getJSONObject("current");
            check(before.getJSONArray("supersedes").length()==2,"live historical decisions lost");
            java.util.concurrent.atomic.AtomicInteger notifications=new java.util.concurrent.atomic.AtomicInteger();
            ControlCognitiveStore.EvidenceRemoval rejected=(sources,records)->{
                notifications.incrementAndGet();
                throw new java.io.IOException("synthetic host acknowledgement failure");
            };
            rejects(()->removeReviewed(store,removal,erased,rejected),"failed host acknowledgement committed a deletion");
            JSONObject retry=new ControlCognitiveStore(dir,key).metadataSnapshot().getJSONObject("records");
            check(retry.has(erased)&&before.getString("fingerprint").equals(retry.getJSONObject("current").getString("fingerprint")),
                "failed deletion leaked a partial supersession change");
            ControlCognitiveStore.EvidenceRemoval observer=(sources,records)->{
                notifications.incrementAndGet();
                check(records.length()==1&&erased.equals(records.getString(0)),removal+" discarded an independent correction");
                check("memory".equals(removal)?sources.length()==0:sources.length()==1&&"chat".equals(sources.getString(0)),
                    removal+" reported the wrong source closure");
            };
            removeReviewed(store,removal,erased,observer);
            check(notifications.get()==2,removal+" did not report both the aborted and retried evidence closure");
            ControlCognitiveStore reopened=new ControlCognitiveStore(dir,key);
            JSONObject state=reopened.metadataSnapshot(),records=state.getJSONObject("records"),current=records.getJSONObject("current");
            check(!state.toString().contains(erased)&&!reopened.recall("final","Engineering",5).toString().contains(erased),
                removal+" left a deleted predecessor identity in the surviving correction");
            JSONArray retained=current.getJSONArray("supersedes");
            check(retained.length()==1&&"earlier".equals(retained.getString(0))&&current.getBoolean("active")
                &&!records.getJSONObject("earlier").getBoolean("active"),removal+" changed an independent supersession");
            check(!current.getString("fingerprint").equals(before.getString("fingerprint")),
                removal+" kept a fingerprint for revoked authority");
            JSONObject duplicate=reopened.apply("world.observe",row("repeated","export","format","final","project")
                .put("supersedes",new JSONArray().put("earlier")),independent);
            check("current".equals(duplicate.getJSONArray("affected").getString(0)),
                removal+" broke deduplication against the surviving decision");
            reopened.forgetMemory("earlier");
            JSONObject single=reopened.metadataSnapshot().getJSONObject("records").getJSONObject("current");
            check(single.getJSONArray("supersedes").length()==0&&single.getBoolean("active"),
                removal+" removed the surviving correction or kept the final revoked link");
        }
    }
    private static void removeReviewed(ControlCognitiveStore store,String removal,String id,
                                       ControlCognitiveStore.EvidenceRemoval observer)throws Exception{
        if("conversation".equals(removal))store.deleteConversation("revisions",observer);
        else if("source".equals(removal))store.deleteSource("chat",observer);
        else store.forgetMemory(id,observer);
    }
    private static void queuedRecordIdentity(SecretKey key)throws Exception{
        File dir=Files.createTempDirectory("control-cognition-queued-updates-").toFile();
        ControlCognitiveStore store=new ControlCognitiveStore(dir,key),queued=new ControlCognitiveStore(dir,key);
        String scope="project:Engineering";
        for(String source:new String[]{"initial","retained","other"})store.apply("source.put",source(source,"Spec "+source),scope);
        JSONObject original=row("first-review","page","margin","small","initial");
        store.apply("memory.put",original,scope);
        store.forgetMemory("first-review");
        store.apply("memory.put",row("new-review","page","margin","small","retained"),scope);
        long revision=store.metadataSnapshot().getLong("revision");
        try{
            queued.apply("memory.put",original,scope);
            throw new AssertionError("late retry merged forgotten support into a matching independent record");
        }catch(IllegalStateException expected){check("memory_forgotten".equals(expected.getMessage()),"wrong late retry reason");}
        check(store.metadataSnapshot().getLong("revision")==revision,"forgotten retry changed the revision");
        store.apply("memory.put",row("other-review","page","margin","large","other"),scope);
        revision=store.metadataSnapshot().getLong("revision");
        try{
            queued.apply("memory.put",row("other-review","page","margin","small","other"),scope);
            throw new AssertionError("known identity was silently redirected to a different matching record");
        }catch(IllegalArgumentException expected){check("immutable_record_id_conflict".equals(expected.getMessage()),"wrong identity conflict reason");}
        check(store.metadataSnapshot().getLong("revision")==revision,"identity conflict changed the revision");
        JSONObject valid=queued.apply("memory.put",row("other-review","page","margin","large","initial"),scope);
        check("other-review".equals(valid.getJSONArray("affected").getString(0)),"valid same-identity corroboration was not accepted");
        store.deleteSource("retained");
        JSONObject after=new ControlCognitiveStore(dir,key).metadataSnapshot().getJSONObject("records");
        check(!after.has("new-review")&&after.getJSONObject("other-review").getJSONArray("supports").length()==2,
            "stale corroboration changed which independent facts survived source deletion");
    }
    public static void main(String[] args) throws Exception {
        KeyGenerator generator=KeyGenerator.getInstance("AES");generator.init(256);SecretKey key=generator.generateKey();
        scalarRecall(key);
        evidenceLifetimes(key);
        conversationEvidenceIsolation(key);
        removeSupersededEvidence(key);
        queuedRecordIdentity(key);
        Path directory=Files.createTempDirectory("control-cognition-test-");
        ControlCognitiveStore store=new ControlCognitiveStore(directory.toFile(),key);
        check(store.snapshot().getLong("revision")==0,"empty revision");
        check(store.snapshot().getJSONObject("affect").getInt("evidence_count")==0,"no invented experience");
        store.apply("source.put",source("spec-r1","Exact original numerical and architectural requirements"),"project:Engineering");
        store.apply("world.observe",row("cpu","phone","cpu","ARM64","spec-r1"),"project:Engineering");
        JSONObject detached=store.snapshot();detached.getJSONObject("records").getJSONObject("cpu").put("value","invented");
        check("ARM64".equals(store.snapshot().getJSONObject("records").getJSONObject("cpu").getString("value")),"snapshot copy");
        JSONObject value=new JSONObject().put("schema","fixture.structured/1").put("x","123456789/2");
        store.apply("memory.put",row("structured-result","test-solver","assignment",value,"spec-r1"),"project:Engineering");
        JSONObject structured=store.snapshot().getJSONObject("records").getJSONObject("structured-result");
        check(Boolean.TRUE.equals(structured.opt("textGeneratedFromValue")),"generated fallback has no provenance");
        String originalText=structured.getString("text");
        check(new ControlCognitiveStore(directory.toFile(),key).snapshot().getJSONObject("records").getJSONObject("structured-result")
                .getBoolean("textGeneratedFromValue"),"synthesized text identity does not reopen");
        check(store.recall("test-solver","Engineering",5).getJSONObject(0).getBoolean("textGeneratedFromValue"),"typed recall lost provenance");
        store.apply("memory.put",row("exact-explicit-json","explicit-json","assignment",value,"spec-r1")
                .put("text",originalText).put("textGeneratedFromValue",true),"project:Engineering");
        JSONObject explicit=store.snapshot().getJSONObject("records").getJSONObject("exact-explicit-json");
        check(!explicit.optBoolean("textGeneratedFromValue",false)&&explicit.getString("text").equals(originalText),
                "Explicit exact text incorrectly labeled synthesized or changed");
        store.apply("memory.put",row("corroborating-json","test-solver","assignment",value,"spec-r1").put("text",originalText),"project:Engineering");
        JSONObject deduplicated=store.snapshot().getJSONObject("records").getJSONObject("structured-result");
        check(!deduplicated.optBoolean("textGeneratedFromValue",false)&&deduplicated.getString("text").equals(originalText),
                "Dedup synthesized-text attribution overwrote exact supplied text");
        store.apply("memory.put",row("corroborating-generated","explicit-json","assignment",value,"spec-r1"),"project:Engineering");
        check(!store.snapshot().getJSONObject("records").getJSONObject("exact-explicit-json").optBoolean("textGeneratedFromValue",false),
                "Generated duplicate relabeled an explicit original");
        check(store.recall("ARM64","Engineering",5).length()==1,"exact retrieval");
        check(store.recall("ARM64","Other",5).length()==0,"project separation");
        store.apply("source.put",source("control-source","Control-specific native architecture evidence").put("project","Control"),"project:Control");
        store.apply("memory.put",row("control-architecture","Control","architecture","native architecture","control-source").put("project","Control"),"project:Control");
        store.apply("memory.put",row("engineering-architecture","Engineering","architecture","native architecture","spec-r1"),"project:Engineering");
        store.apply("source.put",source("general-source","General cross-project architectural principle").put("project","General"),"project:General");
        store.apply("memory.put",row("general-architecture","General","architecture","native architecture","general-source").put("project","General"),"project:General");
        JSONArray across=store.recall("native architecture","*",10);
        check(across.length()==3,"explicit all-project search spans independent owner projects and General");
        check(store.recall("native architecture","Engineering",10).length()==2,"named project remains isolated and includes General after all-project search");
        check(store.recall("native architecture","General",10).length()==1,"General scope never implicitly searches all projects");
        check(store.recall("native architecture","Control",10).getJSONObject(0).getString("id").equals("control-architecture"),"Control project scope explicit");
        check(store.recall("native architecture","*",10).toString().equals(across.toString()),"all-project ordering deterministic");
        check(store.recall("ARM64","Engineering",5).getJSONObject(0).getJSONObject("evidence").getJSONObject("spec-r1").getString("text").contains("Exact original"),"original evidence recovered");
        long revision=store.snapshot().getLong("revision");
        rejects(()->store.apply("source.put",source("spec-r1","changed original"),"project:Engineering"),"immutable sources");
        check(store.snapshot().getLong("revision")==revision,"rejection atomic");
        rejects(()->store.apply("source.put",source("wrong-sha","actual text").put("sha256","00"),"project:Engineering"),"digest checked");
        check(!store.snapshot().getJSONObject("sources").has("wrong-sha"),"no rejected source");
        rejects(()->store.apply("memory.put",obj("{\"text\":\"ungrounded\"}"),"project:Engineering"),"provenance required");
        rejects(()->store.apply("memory.put",row("bad-kind","x","y","z","spec-r1").put("epistemic","certain"),"project:Engineering"),"epistemic status checked");
        rejects(()->store.apply("source.put",source("fake-independent","erased material").put("independently_retained",true).put("retention_authority","self"),"project:Engineering"),"no silent retention bypass");
        store.apply("memory.put",obj("{\"id\":\"conversation-note\",\"project\":\"Engineering\",\"text\":\"Unique private conversation secret zeta319\"}"),"conversation:chat-one");
        store.apply("memory.put",obj("{\"id\":\"derived-note\",\"project\":\"Engineering\",\"text\":\"Dependent conclusion zeta319\",\"record_ids\":[\"conversation-note\"]}"),"project:Engineering");
        store.apply("memory.put",obj("{\"id\":\"joint-note\",\"project\":\"Engineering\",\"text\":\"Conjunction requires both sources\",\"source_ids\":[\"conversation:chat-one\",\"spec-r1\"]}"),"project:Engineering");
        store.apply("memory.put",obj("{\"id\":\"independent-note\",\"project\":\"Engineering\",\"text\":\"Independently supported value\",\"supports\":[{\"source_ids\":[\"conversation:chat-one\"]},{\"source_ids\":[\"spec-r1\"]}]}"),"conversation:chat-one");
        JSONObject experience=obj("{\"id\":\"experience-one\",\"project\":\"Engineering\",\"topic\":\"native mathematics\",\"appraisal\":{\"progress\":0.9,\"novelty\":0.8,\"uncertainty\":0.4,\"effort\":0.7,\"feedback\":0.6,\"agency\":0.8,\"dimensions\":{\"discovery\":0.7}}}");
        store.apply("experience",experience,"conversation:chat-one");
        JSONObject affect=store.snapshot().getJSONObject("affect");
        check(affect.getInt("evidence_count")==1,"experience appraised");
        check(affect.getJSONObject("dimensions").getDouble("valence")>0,"progress connected to affect");
        check(affect.getJSONObject("dimensions").has("extension.discovery"),"extensible dimensions");
        check(affect.getJSONObject("personality").getDouble("curiosity")>0.5,"experience develops temperament");
        check(!affect.getBoolean("subjective_consciousness_claimed"),"no sentience assertion");
        JSONObject persisted=new ControlCognitiveStore(directory.toFile(),key).snapshot();
        check(persisted.getJSONObject("records").length()==store.snapshot().getJSONObject("records").length(),"restart continuity");
        check(persisted.getJSONObject("personality").getDouble("curiosity")==affect.getJSONObject("personality").getDouble("curiosity"),"personality continuity");
        byte[] ciphertext=Files.readAllBytes(directory.resolve("cognition.v1.sealed"));
        check(!new String(ciphertext,StandardCharsets.ISO_8859_1).contains("Unique private conversation secret"),"encrypted source and index");
        rejects(()->new ControlCognitiveStore(directory.toFile(),generator.generateKey()),"wrong key fails closed");
        JSONObject deletion=store.deleteConversation("chat-one");
        check(deletion.getBoolean("committed"),"deletion committed");
        JSONObject after=store.snapshot(),records=after.getJSONObject("records");
        check(!records.has("conversation-note")&&!records.has("derived-note")&&!records.has("joint-note"),"transitive and conjunctive deletion");
        check(records.has("independent-note")&&records.has("cpu"),"independent sources survive");
        check(!after.getJSONObject("sources").has("conversation:chat-one"),"source erased");
        check(!after.toString().contains("zeta319"),"deleted content absent from events and state");
        check(store.recall("zeta319","Engineering",20).length()==0,"retrieval index rebuilt after deletion");
        check(after.getJSONObject("affect").getInt("evidence_count")==0,"dependent affect erased");
        check(after.getJSONObject("personality").getDouble("curiosity")==0.5,"dependent personality recomputed");
        check(records.getJSONObject("independent-note").getJSONArray("supports").length()==1,"invalid alternate path removed");
        rejects(()->store.apply("memory.put",obj("{\"text\":\"resurrection\"}"),"conversation:chat-one"),"stale writer blocked");
        check(new ControlCognitiveStore(directory.toFile(),key).recall("zeta319","Engineering",20).length()==0,"deletion survives restart");

        // Deduplication preserves independent support instead of duplicating facts.
        JSONObject duplicate=row("dedup-a","runtime","architecture","native computational","spec-r1");
        store.apply("memory.put",duplicate,"project:Engineering");
        store.apply("source.put",source("spec-r2","Independent original confirms native computational architecture"),"project:Engineering");
        JSONObject dedupResult=store.apply("memory.put",row("dedup-b","runtime","architecture","native computational","spec-r2"),"project:Engineering");
        check("dedup-a".equals(dedupResult.getJSONArray("affected").getString(0)),"same fact deduplicated");
        check(store.snapshot().getJSONObject("records").getJSONObject("dedup-a").getJSONArray("supports").length()==2,"independent supports merged");
        store.apply("world.observe",row("new-cpu","phone","cpu","different processor","spec-r2"),"project:Engineering");
        check(store.snapshot().getJSONObject("records").getJSONObject("cpu").getJSONArray("conflicts").length()==1,"contradiction explicit");
        JSONObject disputed=new JSONObject().put("records",store.recall("ARM64","Engineering",1));
        JSONObject only=disputed.getJSONArray("records").getJSONObject(0);
        String beforeDisplay=disputed.toString(),shown=ControlCognitiveResult.render("memory.recall",disputed);
        check(only.getJSONArray("conflicts").length()==1&&shown.startsWith("Conflicting evidence: ")
            &&shown.endsWith(only.getString("text")+"\nobservation · Engineering\n\n"),"limited recall hid the disagreement");
        check(!shown.contains("new-cpu")&&!shown.contains("different processor")&&beforeDisplay.equals(disputed.toString()),
            "conflict display exposed the unselected record or changed the receipt");
        store.apply("world.observe",row("correct-cpu","phone","cpu","corrected ARM64","spec-r2").put("supersedes",new JSONArray().put("cpu").put("new-cpu")),"project:Engineering");
        check(!store.snapshot().getJSONObject("records").getJSONObject("cpu").getBoolean("active"),"explicit supersession");
        check(store.recall("corrected ARM64","Engineering",30).getJSONObject(0).getString("id").equals("correct-cpu"),"active correction retrieved");
        JSONObject corrected=new JSONObject().put("records",store.recall("ARM64","Engineering",1));
        check(ControlCognitiveResult.render("memory.recall",corrected).equals(
            corrected.getJSONArray("records").getJSONObject(0).getString("text")+"\nobservation · Engineering\n\n"),
            "resolved disagreement left a stale warning");

        store.apply("world.observe",row("decision-old","runtime","strategy","exact first","spec-r1"),"project:Engineering");
        store.apply("memory.put",obj("{\"id\":\"decision-derived\",\"project\":\"Engineering\",\"text\":\"old strategy derived implementation\",\"record_ids\":[\"decision-old\"]}"),"project:Engineering");
        store.apply("world.observe",obj("{\"id\":\"decision-new\",\"project\":\"Engineering\",\"subject\":\"runtime\",\"predicate\":\"strategy\",\"value\":\"temporary revision\",\"supersedes\":[\"decision-old\"]}"),"conversation:correction-chat");
        check(!store.snapshot().getJSONObject("records").getJSONObject("decision-old").getBoolean("active"),"new decision supersedes old");
        check(!store.snapshot().getJSONObject("records").getJSONObject("decision-derived").getBoolean("active"),"superseded evidence invalidates dependent current authority");
        store.deleteConversation("correction-chat");
        check(store.snapshot().getJSONObject("records").getJSONObject("decision-old").getBoolean("active"),"erasing exclusive correction restores independent decision");
        check(store.snapshot().getJSONObject("records").getJSONObject("decision-derived").getBoolean("active"),"dependent authority restored with independent premise");
        store.apply("world.observe",row("authority-old","runtime","authority-test","prior choice","spec-r1"),"project:Engineering");
        store.apply("world.observe",obj("{\"id\":\"authority-new\",\"project\":\"Engineering\",\"subject\":\"runtime\",\"predicate\":\"authority-test\",\"value\":\"new choice\",\"epistemic\":\"observation\",\"supersedes\":[\"authority-old\"]}"),"conversation:authority-chat");
        JSONObject corroboration=store.apply("world.observe",row("authority-corroboration","runtime","authority-test","new choice","spec-r2"),"project:Engineering");
        check("authority-corroboration".equals(corroboration.getJSONArray("affected").getString(0)),"corroborating value does not inherit exclusive supersession authority");
        store.deleteConversation("authority-chat");
        check(store.snapshot().getJSONObject("records").getJSONObject("authority-old").getBoolean("active"),"erased correction authority removed despite corroborating value");
        check(store.snapshot().getJSONObject("records").getJSONObject("authority-corroboration").getJSONArray("conflicts").length()==1,"remaining independent disagreement explicit");
        store.apply("source.put",new JSONObject().put("id","knowledge-r1").put("kind","knowledge").put("text","Explicitly retained operational theorem")
            .put("conversation_id","retained-chat").put("independently_retained",true).put("retention_authority","owner:explicit-knowledge-grant-1"),"conversation:retained-chat");
        store.apply("memory.put",row("retained-theorem","theorem","proof","retained under separate authority","knowledge-r1"),"project:Engineering");
        store.deleteConversation("retained-chat");
        check(store.snapshot().getJSONObject("records").has("retained-theorem"),"separately governed Knowledge remains transparent");
        check(store.snapshot().getJSONObject("sources").getJSONObject("knowledge-r1").getString("retention_authority").startsWith("owner:"),"retention authority visible");

        // Cyclic references never substitute for independent grounding.
        store.apply("memory.put",obj("{\"id\":\"cycle-a\",\"project\":\"Engineering\",\"text\":\"cycle proof alpha\"}"),"conversation:cycle-chat");
        store.apply("memory.put",obj("{\"id\":\"cycle-b\",\"project\":\"Engineering\",\"text\":\"cycle proof beta\",\"record_ids\":[\"cycle-a\"]}"),"project:Engineering");
        store.apply("memory.put",obj("{\"id\":\"cycle-a-again\",\"project\":\"Engineering\",\"text\":\"cycle proof alpha\",\"record_ids\":[\"cycle-b\"]}"),"project:Engineering");
        store.deleteConversation("cycle-chat");
        check(!store.snapshot().getJSONObject("records").has("cycle-a")&&!store.snapshot().getJSONObject("records").has("cycle-b"),"unsupported provenance cycle erased");

        store.apply("memory.put",row("unicode","owner","language","français français déjà","spec-r1"),"project:Engineering");
        check(store.recall("FRANÇAIS","Engineering",5).length()==1,"Unicode lexical retrieval");
        store.apply("memory.put",row("expired","device","reading","ephemeral", "spec-r1").put("expires_at_ms",System.currentTimeMillis()-1),"project:Engineering");
        check(!store.snapshot().getJSONObject("records").has("expired"),"expired observations removed");
        long beforeRejected=store.snapshot().getLong("revision");
        rejects(()->store.apply("experience",obj("{\"appraisal\":{\"progress\":4}}"),"conversation:invalid-appraisal"),"invalid appraisal rejected");
        check(store.snapshot().getLong("revision")==beforeRejected&&!store.snapshot().getJSONObject("sources").has("conversation:invalid-appraisal"),"whole event atomic on validation failure");

        store.apply("source.put",source("ephemeral-source","Delete this exact independent source"),"project:Engineering");
        store.apply("memory.put",row("source-dependent","artifact","dependency","exclusive artifact","ephemeral-source"),"project:Engineering");
        store.apply("memory.put",obj("{\"id\":\"source-dependent-child\",\"project\":\"Engineering\",\"text\":\"exclusive child artifact\",\"record_ids\":[\"source-dependent\"]}"),"project:Engineering");
        JSONObject sourceDeletion=store.deleteSource("ephemeral-source");
        check(sourceDeletion.getInt("removed_sources")==1&&sourceDeletion.getInt("removed_records")==2,"explicit source deletion cascades");
        check(!store.snapshot().getJSONObject("sources").has("ephemeral-source"),"deleted original erased");
        rejects(()->store.apply("source.put",source("ephemeral-source","Delete this exact independent source"),"project:Engineering"),"deleted source tombstone blocks stale writer");
        store.apply("memory.put",row("forget-me","owner","temporary-note","erase derived note","spec-r1"),"project:Engineering");
        store.apply("memory.put",obj("{\"id\":\"forget-child\",\"project\":\"Engineering\",\"text\":\"dependent derived note\",\"record_ids\":[\"forget-me\"]}"),"project:Engineering");
        JSONObject forgotten=store.forgetMemory("forget-me");
        check(forgotten.getInt("removed_records")==2&&forgotten.getBoolean("original_sources_retained"),"forget receipt distinguishes original retention");
        check(store.snapshot().getJSONObject("sources").has("spec-r1"),"memory forgetting preserves independent original");
        rejects(()->store.apply("memory.put",row("forget-me","owner","temporary-note","erase derived note","spec-r1"),"project:Engineering"),"forgotten record exact id cannot resurrect");

        String original="prefix α🙂 exact bound passage café suffix",passage="exact bound passage café";
        store.apply("source.put",source("span-source",original),"project:Engineering");
        int from=original.indexOf(passage),until=from+passage.length();
        store.apply("memory.put",new JSONObject().put("id","span-note").put("project","Engineering")
            .put("sourceSpan",new JSONObject().put("source_id","span-source").put("start",from).put("end",until)),"project:Engineering");
        JSONObject rawSpan=store.snapshot().getJSONObject("records").getJSONObject("span-note");
        check(rawSpan.getString("text").isEmpty()&&rawSpan.getJSONObject("value").has("source_id"),"source passage not duplicated in persisted record");
        JSONObject foundSpan=store.recall("café","Engineering",5).getJSONObject(0);
        check(passage.equals(foundSpan.getString("text"))&&passage.equals(foundSpan.getString("value")),"exact passage lazily materialized");
        JSONObject citedSpan=foundSpan.getJSONObject("evidence").getJSONObject("span-source");
        check(citedSpan.getBoolean("text_is_passage")&&citedSpan.getInt("original_length")==original.length(),"citation distinguishes passage from complete source");
        check(passage.equals(citedSpan.getString("text"))&&citedSpan.getJSONObject("sourceSpan").getInt("start")==from,"exact original span provenance");
        check(store.recall("prefix","Engineering",30).length()==0,"unreferenced original text excluded from passage retrieval");
        rejects(()->store.apply("memory.put",new JSONObject().put("sourceSpan",new JSONObject().put("source_id","span-source").put("start",from).put("end",until).put("source_sha256","00")),"project:Engineering"),"source span hash bound");
        int lowSurrogate=original.indexOf("🙂")+1;
        rejects(()->store.apply("memory.put",new JSONObject().put("sourceSpan",new JSONObject().put("source_id","span-source").put("start",lowSurrogate).put("end",until)),"project:Engineering"),"source span cannot split Unicode surrogate");
        store.deleteSource("span-source");
        check(!store.snapshot().getJSONObject("records").has("span-note"),"source span is a real deletion dependency");
        store.apply("source.put",source("expiring-source","Temporarily observed frame content").put("expires_at_ms",System.currentTimeMillis()+250),"device:screen");
        store.apply("memory.put",row("expiring-observation","screen","frame","temporary frame","expiring-source"),"device:screen");
        long preExpiry=store.snapshot().getLong("revision");Thread.sleep(300);
        JSONObject expiredState=store.snapshot();
        check(!expiredState.getJSONObject("sources").has("expiring-source")&&!expiredState.getJSONObject("records").has("expiring-observation"),"temporary source and exclusive representations expire automatically");
        check(expiredState.getLong("revision")==preExpiry+1,"time expiry is an actual committed cognitive transition");

        documentCitations(key);

        // Two independent surfaces contend on the same durable state.
        ControlCognitiveStore surfaceTwo=new ControlCognitiveStore(directory.toFile(),key);
        int n=24;CountDownLatch start=new CountDownLatch(1);AtomicReference<Throwable> failed=new AtomicReference<>();List<Thread> threads=new ArrayList<>();
        for(int i=0;i<n;i++){
            final int ordinal=i;Thread worker=new Thread(()->{
                try{start.await();(ordinal%2==0?store:surfaceTwo).apply("memory.put",row("concurrent-"+ordinal,"worker-"+ordinal,"result","verified "+ordinal,"spec-r1"),"project:Engineering");}
                catch(Throwable error){failed.compareAndSet(null,error);}
            });threads.add(worker);worker.start();
        }
        start.countDown();for(Thread worker:threads)worker.join();
        check(failed.get()==null,"concurrent writes successful: "+failed.get());
        JSONObject shared=store.snapshot().getJSONObject("records");for(int i=0;i<n;i++)check(shared.has("concurrent-"+i),"no lost surface update "+i);

        Files.write(directory.resolve("cognition-commit-abandoned.stage"),new byte[]{1,2,3});
        new ControlCognitiveStore(directory.toFile(),key);
        check(!Files.exists(directory.resolve("cognition-commit-abandoned.stage")),"abandoned encrypted stage removed");
        Path corrupt=Files.createTempDirectory("control-cognition-corrupt-");
        byte[] valid=Files.readAllBytes(directory.resolve("cognition.v1.sealed"));
        Files.write(corrupt.resolve("cognition.v1.sealed"),java.util.Arrays.copyOf(valid,valid.length-11));
        rejects(()->new ControlCognitiveStore(corrupt.toFile(),key),"truncation fails closed");
        check(Files.size(corrupt.resolve("cognition.v1.sealed"))==valid.length-11,"corruption never replaced with empty store");
        JSONObject decay=ControlAffect.derive(new JSONArray().put(new JSONObject().put("id","event").put("category","experience")
            .put("created_ms",1000).put("appraisal",new JSONObject().put("progress",1))),1000);
        JSONObject later=ControlAffect.derive(new JSONArray().put(new JSONObject().put("id","event").put("category","experience")
            .put("created_ms",1000).put("appraisal",new JSONObject().put("progress",1))),1000+18000000);
        check(later.getJSONObject("dimensions").getDouble("valence")<decay.getJSONObject("dimensions").getDouble("valence")/100,"time-linked affect decay");
        check(later.getJSONObject("personality").getDouble("curiosity")==decay.getJSONObject("personality").getDouble("curiosity"),"temperament outlives transient affect");
        System.out.println(assertions+" cognitive memory/world/affect behavior assertions passed; no intelligence or device qualification claimed");
    }
    private static void documentCitations(SecretKey key)throws Exception{
        File dir=Files.createTempDirectory("control-cognition-citations-").toFile();
        ControlCognitiveStore store=new ControlCognitiveStore(dir,key);
        String scope="project:Engineering";
        for(String id:new String[]{"first","second","third"}){
            String text=id.equals("third")?"Guide annexe":"Guide principal";
            store.apply("source.put",source(id,text).put("uri","fixture://"+id+"/README.md"),scope);
            // The import writes an exact citation as its value, not a claim
            // that a filename can only have one source or revision.
            store.apply("memory.put",new JSONObject().put("id","citation-"+id).put("project","Engineering")
                .put("subject","README.md").put("predicate","source_passage").put("epistemic","observation")
                .put("sourceSpan",new JSONObject().put("source_id",id).put("start",0).put("end",text.length())),scope);
        }
        // A genuine typed disagreement in the same slot must still be visible,
        // even when a claim cites a passage for its provenance.
        store.apply("memory.put",row("claim-a","README.md","source_passage","approved","first")
            .put("sourceSpan",new JSONObject().put("source_id","first").put("start",0).put("end",5)),scope);
        store.apply("memory.put",row("claim-b","README.md","source_passage","rejected","second"),scope);
        JSONObject rows=new ControlCognitiveStore(dir,key).snapshot().getJSONObject("records");
        for(String id:new String[]{"first","second","third"}){
            JSONObject citation=rows.getJSONObject("citation-"+id);
            check(citation.getBoolean("active")&&citation.getJSONArray("conflicts").length()==0,
                "same-title import misclassified as a conflicting claim: "+id);
        }
        JSONArray a=rows.getJSONObject("claim-a").getJSONArray("conflicts"),b=rows.getJSONObject("claim-b").getJSONArray("conflicts");
        check(a.length()==1&&b.length()==1&&a.getString(0).equals("claim-b")&&b.getString(0).equals("claim-a"),
            "explicit disagreement masked or linked to a filename-only citation");
        store.deleteSource("first");
        rows=store.metadataSnapshot().getJSONObject("records");
        check(!rows.has("citation-first")&&!rows.has("claim-a")&&rows.has("citation-second")&&rows.has("citation-third")
            &&rows.getJSONObject("claim-b").getJSONArray("conflicts").length()==0,"source cleanup altered unrelated citations");
    }
}
