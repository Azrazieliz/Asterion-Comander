package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host presentation only. No picker, storage, analyzer, or Activity is started. */
public final class ControlWorkDocumentsTest {
    private static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    private static String hash(String content)throws Exception{
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(content.getBytes(StandardCharsets.UTF_8)));
    }
    private static JSONObject imported(int count)throws Exception{
        StringBuilder text=new StringBuilder();JSONArray symbols=new JSONArray();
        for(int i=1;i<=count;i++){
            text.append("def transform_").append(i).append("():\n    return ").append(i).append('\n');
            symbols.put(new JSONObject().put("kind","function").put("name","transform_"+i).put("line",2*i-1));
        }
        String digest=hash(text.toString()),id="acquired:"+hash(new JSONArray().put("General").put("")
            .put("content://synthetic/functions").put(digest).put(digest).toString());
        JSONObject file=new JSONObject().put("path","fonctions été.py").put("lines",2*count)
            .put("source_sha256",digest).put("symbols",symbols);
        JSONObject analysis=new JSONObject().put("schema","asterion.control.source-structure/1")
            .put("files",new JSONArray().put(file)).put("calls",new JSONArray()).put("dependencies",new JSONArray());
        JSONObject receipt=new JSONObject().put("ok",true).put("committed",true).put("kind","source.put")
            .put("revision",7).put("event_id","8eaf4023-3a15-4f4c-88cb-860ede4e36df").put("affected",new JSONArray().put(id));
        return new JSONObject().put("source_id",id).put("sha256",digest).put("retention","project").put("receipt",receipt)
            .put("understanding","exact source retained; inferred semantics require separate evidence").put("analysis",analysis);
    }
    private static void evidenceBoundaries()throws Exception{
        JSONObject report=new JSONObject().put("text","");
        int overhead=report.toString(2).length();
        report.put("text","é".repeat(120000-overhead));
        var exact=ControlCognitionActivity.EvidencePreview.from(report);
        check(!exact.partial()&&exact.text().equals(report.toString(2)),"Exact fit incorrectly marked partial");
        int prefix=report.put("text","📖").toString(2).indexOf("📖");
        for(int position:new int[]{119998,119999,120000}){
            report.put("text","a".repeat(position-prefix)+"📖 fin");
            String complete=report.toString(2);
            var preview=ControlCognitionActivity.EvidencePreview.from(report);
            int end=position==119999?119999:120000;
            check(complete.indexOf("📖")==position&&preview.partial(),"Preview boundary not exercised");
            check(complete.substring(0,end).equals(preview.text())&&StandardCharsets.UTF_8.newEncoder().canEncode(preview.text()),
                "Selectable JSON contains an incomplete character or a UI notice");
            check(complete.equals(report.toString(2)),"Preview altered the export");
        }
    }
    private static void suggestedNames(String full)throws Exception{
        byte[] staged=full.getBytes(StandardCharsets.UTF_8);
        String suffix="-"+hash(full).substring(0,12)+".json";
        for(String title:new String[]{"数学の復習","流体力学"})
            check(ControlCognitionActivity.suggestedJsonName(title,staged).equals(title+suffix),"Lost Unicode title");
        for(String title:new String[]{"Énergie: débit / temps","E\u0301nergie: de\u0301bit / temps"})
            check(ControlCognitionActivity.suggestedJsonName(title,staged).equals("énergie-débit-temps"+suffix),
                "Accents or separators changed the suggestion");
        String first=ControlCognitionActivity.suggestedJsonName("Source acquisition",staged);
        byte[] other=imported(2).toString(2).getBytes(StandardCharsets.UTF_8);
        check(first.equals("source-acquisition"+suffix)&&!first.equals(ControlCognitionActivity.suggestedJsonName("Source acquisition",other)),
            "Same-title reports were not distinguished by the staged artifact");
        String prefix="a".repeat(120001);
        byte[] a=new JSONObject().put("text",prefix+"A").toString(2).getBytes(StandardCharsets.UTF_8);
        byte[] b=new JSONObject().put("text",prefix+"B").toString(2).getBytes(StandardCharsets.UTF_8);
        check(!ControlCognitionActivity.suggestedJsonName("Study",a).equals(ControlCognitionActivity.suggestedJsonName("Study",b)),
            "The name ignored differences past the visible preview");
        check(ControlCognitionActivity.suggestedJsonName("💡",staged).equals("report"+suffix),"No usable fallback");
        String longName=ControlCognitionActivity.suggestedJsonName("𐐷".repeat(300),staged);
        check(longName.endsWith(suffix)&&longName.getBytes(StandardCharsets.UTF_8).length<=240
            &&StandardCharsets.UTF_8.newEncoder().canEncode(longName),"Suggestion clipped a character or exceeded the byte budget");
        check(java.util.Arrays.equals(staged,full.getBytes(StandardCharsets.UTF_8)),"Naming changed the staged bytes");
    }
    private static void workExport()throws Exception{
        JSONObject report=new JSONObject().put("text","Synthetic only ✨");
        JSONObject task=new JSONObject().put("id","selected").put("createdAt",99L).put("status","completed")
            .put("operation","cognition.language.translate").put("result",report);
        JSONObject other=new JSONObject().put("id","other");
        JSONObject state=new JSONObject().put("tasks",new JSONArray().put(task).put(other))
            .put("work",new JSONObject().put("revision",7L));
        byte[] expected=report.toString(2).getBytes(StandardCharsets.UTF_8);
        var work=new ControlCognitionActivity.WorkEvidence(0);
        var pending=new ControlCognitionActivity.PendingExport(expected,work.exportOwner(state));
        check(pending.owner()!=null,"No Work scope captured");
        // A stopped picker has no dialog or visible workspace. Only the returned
        // authoritative receipt, not the last displayed projection, can admit it.
        state.getJSONObject("work").put("revision",8L);other.put("withheld",true);
        var sink=new java.io.ByteArrayOutputStream();
        check(pending.write(()->state,()->true,()->sink)&&java.util.Arrays.equals(expected,sink.toByteArray()),
            "Unrelated withdrawal lost the selected report");
        java.util.concurrent.Callable<java.io.OutputStream> forbidden=()->{throw new AssertionError("Opened a retired destination");};
        for(String flag:new String[]{"deletionPending","revoked","hidden","withheld","deleted","redacted"}){
            task.put(flag,true);
            check(work.exportOwner(state)==null&&!pending.write(()->state,()->true,forbidden),"Withdrawal ignored: "+flag);
            task.remove(flag);
        }
        task.put("createdAt",100L);
        check(!pending.write(()->state,()->true,forbidden),"Reused task ID exported another owner's receipt");
        task.put("createdAt",99L).put("result",JSONObject.NULL);
        check(work.exportOwner(state)==null&&!pending.write(()->state,()->true,forbidden),"Cleared result exported");
        task.put("result",report);
        var exactDraft=new ControlCognitionActivity.PendingExport(expected,work.exportOwner(state).exactResult(ControlCognitiveTasks.requestSha256(report)));
        task.put("result",new JSONObject().put("text","Changed source draft"));
        check(!exactDraft.write(()->state,()->true,forbidden),"Changed exact draft result reached export destination");
        task.put("result",report);sink.reset();
        check(exactDraft.write(()->state,()->true,()->sink)&&java.util.Arrays.equals(expected,sink.toByteArray()),"Exact source draft export lost admitted bytes");
        boolean[] live={true};
        check(!pending.write(()->{live[0]=false;return state;},()->live[0],forbidden),"Shutdown during validation ignored");
        sink.reset();live[0]=true;
        check(!pending.write(()->state,()->live[0],()->{live[0]=false;return sink;})&&sink.size()==0,"Shutdown before write ignored");
        check(!pending.write(()->null,()->true,forbidden),"Missing snapshot accepted");
        state.getJSONObject("work").put("revision",6L);
        check(!pending.write(()->state,()->true,forbidden),"Older Work ledger accepted");
        check(!ControlCognitionActivity.PendingExport.WITHDRAWN.write(()->state,()->true,forbidden),"Retired picker reopened");
        var ordinary=new ControlCognitionActivity.PendingExport(expected,null);
        check(ordinary.write(()->{throw new AssertionError("Non-Work export consulted task data");},()->true,()->sink)
            &&java.util.Arrays.equals(expected,sink.toByteArray()),"Non-Work export changed");
    }
    private static void languageWork()throws Exception{
        String secret="synthetic-source-and-partial-wording";
        String op="cognition.language.translate";
        JSONObject result=new JSONObject().put("hostSchema",ControlNativeCognition.SCHEMA)
            .put("state","suspended").put("stage","generate").put("ok",true).put("objectiveComplete",false)
            .put("blocked",true).put("blockKind","resource-admission").put("semanticTransfer",true)
            .put("source",new JSONObject().put("meaning",secret))
            .put("translation",new JSONObject().put("state","suspended").put("text",secret));
        JSONObject task=new JSONObject().put("operation",op).put("status","blocked").put("objectiveComplete",false)
            .put("result",result);
        String exact=result.toString(2);
        for(int limit:new int[]{1200,50000}){
            String preview=ControlCognitionActivity.workResultPreview(op,task,limit);
            check(preview.contains("Translation")&&!preview.contains(secret),"Language preview disclosed a source or unfinished wording");
            JSONObject ordinary=new JSONObject().put("result",new JSONObject().put("total",42));
            check(ControlCognitionActivity.workResultPreview("other",ordinary,limit).contains("42"),"Unrelated work result intercepted");
        }
        check(exact.equals(ControlCognitionActivity.EvidencePreview.from(result).text())&&exact.contains(secret),
            "A language preview mutated the exact evidence");
    }
    private static void rejectedWork()throws Exception{
        String secret="synthetic-rejected-answer";
        JSONObject old=new JSONObject().put("schema","asterion.control.interaction-result/1")
            .put("state","answered").put("objectiveComplete","true").put("answer",secret);
        JSONObject rejected=new JSONObject().put("hostRejectedResult",true).put("legacyReturn",old)
            .put("ok",false).put("blocked",true).put("objectiveComplete",false)
            .put("state","blocked").put("blockKind","objective_completion_invalid");
        JSONObject task=new JSONObject().put("id","rejected").put("operation","cognition.converse")
            .put("status","blocked").put("objectiveComplete",false).put("reason","objective_completion_invalid")
            .put("replaySafe",true).put("createdAt",10L).put("result",rejected);
        String exact=rejected.toString(2);
        for(String operation:new String[]{"cognition.converse","cognition.language.translate","foundation.evaluate"}){
            task.put("operation",operation);
            for(int limit:new int[]{1200,50000,16,1,0}){
                String preview=ControlCognitionActivity.workResultPreview(operation,task,limit);
                check(preview.length()<=limit&&!preview.contains(secret)&&!preview.contains("Legacy"),
                    "Rejected legacy evidence escaped into the ordinary work preview");
                if(limit>=1200)check(preview.contains("rejected"),"Rejected result has no clear qualification");
            }
        }
        var safe=ControlCognitionActivity.TaskControls.from(task);
        check(safe.primary().isEmpty()&&safe.cancel(),"A rejected report became resumable or disallowed cancelling the unresolved objective");
        task.put("reason","reconciliation_required").put("replaySafe",false);
        var uncertain=ControlCognitionActivity.TaskControls.from(task);
        check(uncertain.primary().isEmpty()&&!uncertain.cancel(),"An uncertain effect falsely offered cancellation");
        check(ControlCognitionActivity.workResultPreview("foundation.evaluate",task,1200).contains("independent"),
            "A rejected effect lost its independent review requirement");
        task.put("status","cancelled").put("reason","owner_cancel");
        check(!ControlCognitionActivity.workResultPreview("foundation.evaluate",task,50000).contains(secret),
            "Cancelled history revived a rejected draft");
        check(exact.equals(ControlCognitionActivity.EvidencePreview.from(rejected).text())&&exact.contains(secret),
            "Ordinary presentation altered the explicit evidence");
        task.put("result",new JSONObject().put("hostRejectedResult","false").put("legacyReturn",old));
        check(!ControlCognitionActivity.workResultPreview("foundation.evaluate",task,1200).contains(secret),
            "An untyped flag exposed a legacy report");
        JSONObject unreadable=new JSONObject(){
            @Override public Object opt(String key){
                if("legacyReturn".equals(key))throw new AssertionError("Preview opened the rejected body");
                return super.opt(key);
            }
        }.put("hostRejectedResult",true).put("legacyReturn",old);
        task.put("result",unreadable);
        check(ControlCognitionActivity.workResultPreview("cognition.converse",task,1200).contains("rejected"),
            "A wrapped report lost its rejection after a status change");
    }
    private static void reviewedWork()throws Exception{
        JSONObject observed=new JSONObject().put("completed",true).put("objectiveComplete",false)
            .put("blocked",true).put("postcondition","private-fixture-observation");
        JSONObject task=new JSONObject().put("status","blocked").put("reason","reconciled_objective_incomplete")
            .put("objectiveComplete",false).put("reconciliation",new JSONObject(observed.toString())).put("result",observed);
        String exact=observed.toString(2);
        for(String op:new String[]{"cognition.converse","cognition.language.translate","foundation.evaluate"}){
            for(int limit:new int[]{1200,50000,16,1,0}){
                String preview=ControlCognitionActivity.workResultPreview(op,task,limit);
                check(preview.length()<=limit&&!preview.contains("Completed: Yes")&&!preview.contains("private-fixture"),
                    "Confirmed operation reported as a completed objective or leaked observation");
                if(limit>=1200)check(preview.contains("confirmed")&&preview.contains("incomplete"),
                    "Review did not separate the operation from the objective");
            }
        }
        check(exact.equals(ControlCognitionActivity.EvidencePreview.from(observed).text()),
            "Review changed the requested evidence");
        task.getJSONObject("reconciliation").put("completed","true");
        check(!ControlCognitionActivity.workResultPreview("cognition.converse",task,1200).contains("operation was confirmed"),
            "Untyped independent review endorsed the operation");
        task.put("status","cancelled").put("reason","owner_cancel");
        String cancelled=ControlCognitionActivity.workResultPreview("cognition.converse",task,1200);
        check(cancelled.contains("cancelled")&&!cancelled.contains("private-fixture"),"Cancellation revived the old review");
    }
    private static void lateCancellation()throws Exception{
        String op="cognition.converse",answer="Completed fixture answer.";
        JSONObject result=new JSONObject().put("schema","asterion.control.interaction-result/1")
            .put("state","answered").put("phase","done").put("objectiveComplete",true)
            .put("ok",true).put("blocked",false).put("answer",answer)
            .put("answers",new JSONObject().put("status","supported").put("closureComplete",true));
        JSONObject task=new JSONObject().put("operation",op).put("status","completed")
            .put("reason","computation_returned").put("controlTooLate","cancel").put("result",result);
        for(int limit:new int[]{1200,50000})
            check(answer.equals(ControlCognitionActivity.workResultPreview(op,task,limit)),
                "A late request erased a completed answer");
        result.put("state","suspended").put("phase","realize").put("objectiveComplete",false)
            .put("blocked",true).put("blockKind","resource-admission").put("continuationInTaskCheckpoint",true);
        task.put("status","blocked").put("reason","objective_incomplete").put("objectiveComplete",false);
        check(ControlCognitionActivity.workResultPreview(op,task,1200).contains("waiting for resources"),
            "A late request became a cancellation before acknowledgement");
        String exact=result.toString(2);
        task.put("status","cancelled").put("reason","owner_cancel");
        for(int limit:new int[]{1200,50000}){
            String preview=ControlCognitionActivity.workResultPreview(op,task,limit);
            check(preview.contains("cancelled")&&!preview.contains("waiting")&&!preview.contains(answer),
                "A retained suspension overrode an acknowledged cancellation");
        }
        check(exact.equals(ControlCognitionActivity.EvidencePreview.from(result).text()),"Cancellation rewrote the receipt");
    }
    public static void main(String[] args)throws Exception{
        workExport();
        lateCancellation();
        reviewedWork();
        rejectedWork();
        languageWork();
        evidenceBoundaries();
        JSONObject report=imported(2000);String full=report.toString(2);
        suggestedNames(full);
        check(full.length()>120000,"Fixture must exceed both Work previews");
        String shown=ControlCognitionActivity.importPreview(report);
        String lead=shown.substring(0,Math.min(500,shown.length()));
        check(lead.contains("project")&&lead.contains(report.getString("source_id"))&&lead.contains(report.getString("sha256")),
            "Import receipt displaced by analysis: "+shown.substring(0,Math.min(100,shown.length())));
        check(lead.contains("JSON")&&lead.contains("not the original file"),"Export confused with a document backup");
        check(shown.length()<=50000&&shown.contains("transform_1 · line 1")&&shown.contains("complete evidence")
            &&shown.contains("compiler"),"Preview lost its boundary, first symbol or limits");
        check(full.equals(report.toString(2))&&full.contains("transform_2000")&&full.contains("fonctions été.py"),
            "Preview altered the complete export");
        JSONObject small=imported(1);
        check(ControlCognitionActivity.importPreview(small).contains("transform_1 · line 1"),"Short import lost its analysis");
        small.remove("analysis");
        check(ControlCognitionActivity.importPreview(small).contains("No structure analysis"),"Invented an analysis");
        small.put("analysis_status","unavailable_for_this_source");
        String unavailable=ControlCognitionActivity.importPreview(small);
        check(unavailable.contains("Text saved")&&unavailable.contains("unavailable"),"Conflated analysis availability with retention");
        // A real source can have an analysis result even if the separate analysis record did not persist.
        small.put("analysis",imported(1).getJSONObject("analysis"));
        String partial=ControlCognitionActivity.importPreview(small);
        check(partial.contains("unavailable")&&partial.contains("transform_1 · line 1"),"Lost the analysis or its limitation");
        small.put("receipt",report.getJSONObject("receipt"));
        check(ControlCognitionActivity.importPreview(small).contains("not confirmed"),"Another source's receipt confirmed this document");
        System.out.println("Work documents: import receipts, Unicode preview boundaries, distinct picker names and unchanged JSON passed");
    }
}
