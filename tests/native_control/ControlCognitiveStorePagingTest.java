package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import javax.crypto.Cipher;
import javax.crypto.SecretKey;
import javax.crypto.spec.SecretKeySpec;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Real store, synthetic inputs only. The fixed test key lets independent JVMs
 * reopen exactly the same encrypted fixture with a small heap on the reader. */
public final class ControlCognitiveStorePagingTest {
    private static final SecretKey KEY=new SecretKeySpec(new byte[16],"AES");
    private static final int PAGE=16384;
    private static final String PASSAGE="🙂 Durable preuve révision 49";
    private static int assertions;

    private interface Checked {void run() throws Exception;}
    private static void check(boolean ok,String message){assertions++;if(!ok)throw new AssertionError(message);}
    private static void rejects(Checked op,String message)throws Exception{
        try{op.run();}catch(Exception expected){assertions++;return;}
        throw new AssertionError(message);
    }
    private static ControlCognitiveStore open(Path dir)throws Exception{return new ControlCognitiveStore(dir.toFile(),KEY);}
    private static Path file(Path dir){return dir.resolve("cognition.v1.sealed");}
    private static JSONObject source(String id,String text)throws Exception{
        return new JSONObject().put("id",id).put("kind","conversation").put("project","Control")
            .put("conversation_id","review").put("text",text).put("revision","approved-r9");
    }
    private static JSONObject span(String id,String source,int start,int end)throws Exception{
        return new JSONObject().put("id",id).put("subject","contract").put("project","Control")
            .put("sourceSpan",new JSONObject().put("source_id",source).put("start",start).put("end",end));
    }
    private static void seed(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);
        // Same word count and UTF-16 length. Long runs of non-ASCII spaces
        // must not turn a paged no-match search into a document-sized token.
        String input="ctx ".repeat(262_144)+"ctx\u00a0".repeat(262_144)
            +"ctx\u202f".repeat(262_144)+"ctx\u3000".repeat(262_144)+PASSAGE+" tail";
        store.apply("source.put",source("big",input),"conversation:review");
        store.apply("memory.put",span("proof","big",input.indexOf(PASSAGE),input.indexOf(PASSAGE)+PASSAGE.length()),"conversation:review");
        // A direct source reference and an exact passage reached through a
        // supporting record are both legitimate in the same evidence path.
        store.apply("memory.put",new JSONObject().put("id","derived").put("text","Conclusion")
            .put("project","Control").put("source_ids",new JSONArray().put("big"))
            .put("record_ids",new JSONArray().put("proof")),"project:Control");
        store.apply("memory.put",span("document","big",0,input.length()).put("project","Archive"),"conversation:review");
        System.out.println("Seeded 1048576 synthetic words plus an exact source span");
    }
    private static void smallHeap(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);
        JSONObject metadata=store.metadataSnapshot();
        JSONObject meta=metadata.getJSONObject("sources").getJSONObject("big");
        check(metadata.getBoolean("metadata_only")&&!meta.has("text")&&meta.getInt("text_length_utf16")==4*1_048_576+PASSAGE.length()+5,"bounded snapshot metadata");
        check(metadata.getJSONArray("memory").getJSONObject(0).getString("id").equals("derived")&&
            metadata.getJSONArray("memory").getJSONObject(1).getString("id").equals("document")&&
            metadata.getJSONArray("memory").getJSONObject(2).getString("id").equals("proof"),"same stable memory ordering");
        check(!metadata.toString().contains(PASSAGE)&&metadata.getJSONObject("records").getJSONObject("proof").has("sourceSpan"),"metadata never hydrates passages");
        check(store.recall("absentword","Archive",1).length()==0,"bounded scan of a full-document span without full materialization");
        check(store.recall("start","Archive",1).length()==0,"a coordinate name selected the full document for hydration");
        check(store.recall("≤","Archive",1).length()==0,"symbol-only lookup expanded an unrelated full document");
        JSONArray result=store.recall("preuve","Control",1);
        check(result.length()==1&&PASSAGE.equals(result.getJSONObject(0).getString("text")),"selective exact UTF-16 materialization");
        JSONObject citation=store.recall("Conclusion","Control",1).getJSONObject(0).getJSONObject("evidence").getJSONObject("big");
        check(citation.getBoolean("text_is_passage")&&PASSAGE.equals(citation.getString("text")),"multi-hop passage materialization");
        check(citation.getInt("original_length")==4*1_048_576+PASSAGE.length()+5,"full original length known");
        check(!result.toString().contains("ctx "),"unrequested source text not returned");
        check(store.recall("ctx","Control",5).length()==0,"no implicit indexing of unreferenced text");
        check(store.apply("preferences",new JSONObject().put("quiet",true),"owner").getLong("revision")==5,"bounded update");
        check(open(dir).recall("preuve","Control",1).length()==1,"committed pages reopened exactly");
        check(open(dir).deleteConversation("review").getInt("removed_records")==3,"delete source and all exclusive hops");
        check(Files.size(file(dir))<8192,"deletion physically removes all encrypted page extents");
        check(store.recall("preuve","Control",1).length()==0,"other surface cannot see stale pages");
        check(store.sourceSnapshot("big")==null&&!store.metadataSnapshot().toString().contains("review"),"no stale source, scope or metadata");
        rejects(()->store.apply("source.put",source("big","resurrection"),"conversation:review"),"stale source resurrected");
        try(var entries=Files.list(dir)){check(entries.count()==2,"no sidecar corpus, journal or staging file");}
        System.out.println("Bounded restart, commit, recall and deletion passed: "+assertions);
    }
    private static void rejectsBadTag(Checked read,String message)throws Exception{
        try{read.run();}catch(javax.crypto.AEADBadTagException expected){assertions++;return;}
        throw new AssertionError(message);
    }
    private static void mixed(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);
        String text="x".repeat(PAGE)+PASSAGE+" second";
        store.apply("source.put",source("mixed",text),"conversation:review");
        store.apply("memory.put",span("a","mixed",PAGE,PAGE+PASSAGE.length()),"conversation:review");
        store.apply("memory.put",span("b","mixed",text.length()-6,text.length()),"conversation:review");
        JSONObject broad=new JSONObject().put("source_ids",new JSONArray().put("mixed"));
        JSONObject narrow=new JSONObject().put("record_ids",new JSONArray().put("a").put("b"));
        for(String order:new String[]{"whole","first","last"}){
            JSONArray paths=new JSONArray();
            if(order.equals("first"))paths.put(narrow);
            paths.put(broad);
            if(order.equals("last"))paths.put(narrow);
            store.apply("memory.put",new JSONObject().put("project","Control").put("text",order)
                .put("supports",paths).put("importance",order.equals("last")?1:.5),"project:Control");
        }
        check(text.equals(store.recall("whole","Control",1).getJSONObject(0).getJSONObject("evidence")
            .getJSONObject("mixed").getString("text")),"whole-source evidence remains exact");
        // Only the second page contains requested passages. A damaged first
        // page must not affect those reads, regardless of evidence path order.
        byte[] intact=Files.readAllBytes(file(dir)),damaged=intact.clone();
        damaged[8+17]^=1;Files.write(file(dir),damaged);
        rejectsBadTag(()->store.recall("whole","Control",1),"whole evidence bypassed page authentication");
        for(String order:new String[]{"first","last"}){
            JSONObject cited=open(dir).recall(order,"Control",1).getJSONObject(0).getJSONObject("evidence").getJSONObject("mixed");
            JSONArray parts=cited.getJSONArray("passages");
            check(cited.getBoolean("text_is_passage")&&cited.getInt("original_length")==text.length()&&parts.length()==2,
                "mixed evidence lost its passage bounds: "+order);
            check(parts.getJSONObject(0).getString("text").equals(PASSAGE)&&parts.getJSONObject(1).getString("text").equals("second")
                &&!cited.toString().contains("x".repeat(32)),"unexpected passage expansion: "+order);
            check(parts.getJSONObject(0).getJSONObject("sourceSpan").getInt("start")==PAGE
                &&parts.getJSONObject(1).getJSONObject("sourceSpan").getString("source_sha256").equals(cited.getString("sha256")),
                "selected citations lost their offsets or source revision: "+order);
        }
        // Empty query ranks by metadata alone. The following failure must come
        // from the winning evidence itself, not a scan of other candidates.
        check(store.recall("","Control",1).getJSONObject(0).getString("text").equals("last"),"unexpected metadata winner");
        damaged=intact.clone();damaged[8+2*PAGE+28+17]^=1;Files.write(file(dir),damaged);
        rejectsBadTag(()->store.recall("","Control",1),"selected passage bypassed page authentication");
        check(Arrays.equals(damaged,Files.readAllBytes(file(dir))),"failed read rewrote the sealed source");
        System.out.println("Mixed-path selection and whole-source authentication passed: "+assertions);
    }
    private static void lexical(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);
        String sample="avant\u202fE\u0301preuve_42-9\u00a0東京\u3000après";
        int start=PAGE-sample.indexOf('\u0301'); // E and its combining accent straddle the page.
        store.apply("source.put",source("terms","x".repeat(start)+sample),"conversation:review");
        store.apply("memory.put",span("phrase","terms",start,start+sample.length()),"conversation:review");
        for(String term:new String[]{"avant","épreuve_42-9","東京","après"}){
            JSONObject row=store.recall(term,"Control",1).getJSONObject(0);
            check(sample.equals(row.getString("text"))&&row.getJSONObject("sourceSpan").getInt("start")==start,
                "normalization changed a source quotation or UTF-16 offset: "+term);
        }
        check(store.recall("épreuve","Control",1).length()==0,"exact lexical lookup split an identifier");
        String guide="Start with the guide";
        store.apply("source.put",source("inline",guide),"conversation:review");
        store.apply("memory.put",span("guide","inline",0,guide.length()).put("importance",0),"conversation:review");
        ControlCognitiveStore reopened=open(dir);
        JSONObject winner=reopened.recall("start","Control",1).getJSONObject(0);
        check("guide".equals(winner.getString("id"))&&guide.equals(winner.getString("value")),
            "a paged citation's start offset outranked the actual word in a passage");
        check(reopened.recall("start","Control",8).length()==1,"coordinate labels contributed lexical matches");
        for(String field:new String[]{"end","source_sha256","offset_unit","UTF-16",String.valueOf(start)})
            check(reopened.recall(field,"Control",8).length()==0,"storage metadata became searchable content: "+field);
        check(winner.getJSONObject("sourceSpan").getInt("start")==0
            &&winner.getJSONObject("sourceSpan").getString("offset_unit").equals("UTF-16"),
            "excluding coordinate tokens stripped the actual citation");
        // A structured claim is still searchable even when it cites a passage.
        store.apply("memory.put",span("schedule","terms",start,start+sample.length())
            .put("text","Deployment").put("value",new JSONObject().put("end","autumn")),"conversation:review");
        JSONArray authored=reopened.recall("end","Control",8);
        check(authored.length()==1&&"autumn".equals(authored.getJSONObject(0).getJSONObject("value").getString("end")),
            "an authored structured value was mistaken for a storage coordinate");
        check(reopened.recall("≤","Control",8).length()==0,"symbol search became an unfiltered memory listing");
        String expression="🙂≤ ++++≠";
        store.apply("source.put",source("symbols","x".repeat(PAGE-1)+expression+"≥"),"conversation:review");
        store.apply("memory.put",span("formula","symbols",PAGE-1,PAGE-1+expression.length()).put("importance",0),"conversation:review");
        for(String literal:new String[]{"≤","  🙂≤  ","+++≠"}){
            JSONArray hit=reopened.recall(literal,"Control",8);
            check(hit.length()==1&&expression.equals(hit.getJSONObject(0).getString("text")),
                "literal failed across a split surrogate or repeated prefix: "+literal);
        }
        check(reopened.recall("≥","Control",8).length()==0,"literal escaped the approved citation boundary");
        check(reopened.recall("≤","Archive",8).length()==0,"literal escaped its named project");
        store.apply("memory.put",new JSONObject().put("id","inline-operator").put("project","Control")
            .put("text","Short note: ≤").put("source_ids",new JSONArray().put("inline")),"conversation:review");
        check(reopened.recall("≤","Control",8).length()==2,"literal did not match both an inline note and a paged passage");
        check(reopened.recall(" \u00a0 ","Control",8).length()==5,"actual blank browsing was disabled");
        JSONObject generated=span("generated","inline",0,guide.length()).put("project","Labels");
        generated.remove("subject");
        store.apply("memory.put",generated,"conversation:review");
        store.apply("memory.put",new JSONObject().put("project","Labels").put("text","Simple note")
            .put("source_ids",new JSONArray().put("inline")),"conversation:review");
        check(reopened.recall(":","Labels",8).length()==0,"generated subject prefixes matched as authored symbols");
        store.apply("memory.put",new JSONObject().put("project","Labels").put("subject","Note: unit")
            .put("text","Units").put("source_ids",new JSONArray().put("inline")),"conversation:review");
        check(reopened.recall(":","Labels",8).length()==1,"an authored subject was excluded from symbol lookup");
        System.out.println("Unicode page boundaries and exact lexical recall passed: "+assertions);
    }
    private static void retention(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);
        rejects(()->store.apply("source.put",source("escape","private").put("kind","project").put("conversation_id",""),"conversation:review"),
            "conversation-scoped source acquired independent retention without owner authority");
        rejects(()->store.apply("source.put",source("cross","private").put("conversation_id","another"),"conversation:review"),
            "mismatched conversation scope");
        check(store.snapshot().getLong("revision")==0,"rejections leave the empty store unchanged");
        System.out.println("Conversation retention checks passed: "+assertions);
    }
    private static void legacy(Path dir)throws Exception{
        // A v1 encrypted fixture, not a call to the current writer.
        Files.createDirectories(dir);
        String text=" ".repeat(PAGE-1)+PASSAGE+"x".repeat(PAGE*2);
        JSONObject oldSource=source("legacy",text);
        String digest=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256")
            .digest(text.getBytes(StandardCharsets.UTF_8)));
        oldSource.put("sha256",digest).put("content_identity","f".repeat(64)).put("created_ms",1);
        JSONObject image=new JSONObject().put("schema",1).put("revision",77).put("identity","Elysium")
            .put("sources",new JSONObject().put("legacy",oldSource)).put("records",new JSONObject())
            .put("preferences",new JSONObject().put("quiet",true)).put("events",new JSONArray())
            .put("tombstones",new JSONObject().put("retired-token",1L));
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,KEY);
        cipher.updateAAD("Asterion.Control.Cognition.v1".getBytes(StandardCharsets.UTF_8));
        byte[] body=cipher.doFinal(image.toString().getBytes(StandardCharsets.UTF_8));
        byte[] original=ByteBuffer.allocate(20+body.length).put(new byte[]{'A','C','O','G','V','1',0,0}).put(cipher.getIV()).put(body).array();
        Files.write(file(dir),original);
        ControlCognitiveStore store=open(dir);
        check(store.snapshot().getLong("revision")==77&&Arrays.equals(original,Files.readAllBytes(file(dir))),"v1 read does not rewrite user data");
        check(store.apply("memory.put",span("ref","legacy",PAGE-1,PAGE-1+PASSAGE.length()),"conversation:review").getLong("revision")==78,"v1 next revision continued");
        JSONObject restored=open(dir).snapshot();
        check(restored.getJSONObject("preferences").getBoolean("quiet")&&restored.getJSONObject("tombstones").has("retired-token"),"migration preserves permissions and tombstones");
        check(text.equals(restored.getJSONObject("sources").getJSONObject("legacy").getString("text")),"full privileged snapshot unchanged");
        check(text.equals(store.sourceSnapshot("legacy").getString("text"))&&store.sourceSnapshot("missing")==null,"exact single-source read and missing identity");
        JSONObject directory=store.metadataSnapshot();directory.getJSONObject("tombstones").remove("retired-token");
        check(store.metadataSnapshot().getJSONObject("tombstones").has("retired-token"),"metadata is fully detached");
        check(PASSAGE.equals(open(dir).recall("preuve","Control",1).getJSONObject(0).getString("text")),"exact span straddling a surrogate page boundary");
        rejects(()->store.apply("memory.put",span("broken","legacy",PAGE,PAGE+1),"conversation:review"),"low surrogate admitted as start");
        rejects(()->store.apply("memory.put",span("broken","legacy",PAGE-5,PAGE),"conversation:review"),"high surrogate admitted as end");
        byte[] paged=Files.readAllBytes(file(dir));
        check(paged[5]=='2',"legacy source was not converted to authenticated independent pages");
        check(!new String(paged,StandardCharsets.ISO_8859_1).contains("Durable"),"no plaintext source");
        int extent=2*PAGE+28;
        byte[] swapped=paged.clone();
        System.arraycopy(paged,8,swapped,8+extent,extent);System.arraycopy(paged,8+extent,swapped,8,extent);
        Files.write(file(dir),swapped);
        rejects(()->open(dir).recall("preuve","Control",1),"swapped authenticated pages");
        rejects(()->open(dir).apply("preferences",new JSONObject().put("quiet",false),"owner"),"corrupt ciphertext copied to a successful revision");
        check(Arrays.equals(swapped,Files.readAllBytes(file(dir))),"rejected commit cannot overwrite failed image");
        byte[] damage=paged.clone();damage[8+2*extent+17]^=1;Files.write(file(dir),damage);
        check(open(dir).recall("preuve","Control",1).length()==1,"scope-limited read need not materialize unrelated pages");
        rejects(()->open(dir).snapshot(),"full snapshot must authenticate even unselected pages");
        Files.write(file(dir),Arrays.copyOf(paged,paged.length-5));
        rejects(()->open(dir),"truncated directory accepted");
        byte[] directoryDamage=paged.clone();directoryDamage[paged.length-15]^=1;Files.write(file(dir),directoryDamage);
        rejects(()->open(dir),"altered encrypted directory accepted");
        Files.write(file(dir),paged);
        check(open(dir).deleteSource("legacy").getInt("removed_records")==1,"paged dependency deleted");
        check(open(dir).snapshot().getLong("revision")==79&&Files.size(file(dir))<8192,"no residual paged source");
        System.out.println("Migration, authentication and recovery passed: "+assertions);
    }
    private static void compact(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);
        String alpha="A".repeat(PAGE*2)+PASSAGE;
        String beta="B".repeat(PAGE*2)+" goldmarker";
        store.apply("source.put",source("zulu",beta).put("conversation_id","other"),"conversation:other");
        store.apply("memory.put",span("keep","zulu",PAGE*2,beta.length()),"conversation:other");
        store.apply("source.put",source("alpha",alpha),"conversation:review");
        store.apply("memory.put",span("discard","alpha",PAGE*2,alpha.length()),"conversation:review");
        store.apply("source.put",source("tiny","approved").put("kind","knowledge")
            .put("independently_retained",true).put("retention_authority","owner:explicit-test"),"conversation:review");
        check(store.metadataSnapshot().getJSONObject("sources").getJSONObject("tiny").getInt("text_length_utf16")==8,"inline and paged metadata agree");
        check(open(dir).sourceSnapshot("zulu").getString("text").equals(beta),"source extent relocated after sorted insertion");
        check(open(dir).recall("goldmarker","Control",2).length()==1,"correct source after insertion");
        check(open(dir).recall("preuve","Control",1).length()==1,"second scope readable");
        byte[] intact=Files.readAllBytes(file(dir)),mutated=intact.clone();
        int extent=2*PAGE+28;
        int other=8+2*extent+28+2*PASSAGE.length();
        System.arraycopy(intact,8,mutated,other,extent);
        Files.write(file(dir),mutated);
        rejects(()->store.sourceSnapshot("zulu"),"valid page from another source accepted");
        check(store.sourceSnapshot("alpha").getString("text").equals(alpha),"unrelated source remains independently addressable");
        Files.write(file(dir),intact);
        check(open(dir).deleteConversation("review").getInt("removed_records")==1,"compaction deletes the first source only");
        check(store.sourceSnapshot("alpha")==null&&store.sourceSnapshot("tiny").getString("text").equals("approved"),"only explicitly retained Knowledge survives");
        check(store.sourceSnapshot("zulu").getString("text").equals(beta)&&store.recall("goldmarker","Control",1).length()==1,"remaining page offsets rebound after deletion");
        check(store.recall("preuve","Control",1).length()==0&&Files.size(file(dir))<intact.length-2L*PAGE,"deleted pages physically absent");
        check(open(dir).deleteSource("tiny").getInt("removed_sources")==1,"separate retained Knowledge can still be explicitly deleted");
        System.out.println("Paged compaction and scope isolation passed: "+assertions);
    }
    public static void main(String[] args)throws Exception{
        Path dir=Path.of(args[1]);
        switch(args[0]){
            case "seed":seed(dir);break;
            case "bounded":smallHeap(dir);break;
            case "mixed":mixed(dir);break;
            case "lexical":lexical(dir);break;
            case "legacy":legacy(dir);break;
            case "retention":retention(dir);break;
            case "compact":compact(dir);break;
            default:throw new AssertionError("unknown fixture");
        }
    }
}
