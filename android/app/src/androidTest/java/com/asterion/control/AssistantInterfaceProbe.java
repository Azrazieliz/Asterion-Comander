package com.asterion.control;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Context;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.TextView;
import org.json.JSONObject;

/** Runs only in the isolated Android emulator. */
public final class AssistantInterfaceProbe extends Instrumentation {
    private static final String DOCUMENT = """
        {"version":1,"title":"Transfer forecast",
         "state":{"files":{"min":1,"max":20,"initial":3}},
         "layout":{"type":"column","children":[
           {"type":"row","children":[
             {"type":"value","label":"Total","formula":"$files * 18","unit":"MB"},
             {"type":"value","label":"Time","formula":"$files * 18 / 12","unit":"s"}]},
           {"type":"when","formula":"$files * 18 - 100","children":[{"type":"text","label":"Large batch"}]},
           {"type":"chart","label":"Transfer sizes","bars":[{"label":"Current","formula":"$files * 18"},{"label":"Capacity","formula":"180"}]},
           {"type":"set","label":"Use 8 files","field":"files","formula":"8"},
           {"type":"review","label":"Review queue","package":"com.asterion.nexus","action":"queue.test",
            "payload":{"files":{"formula":"$files"}}}
         ]}}
        """;

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        start();
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        runOnMainSync(() -> {
            try {
                verify();
                result.putString("stream", "native_interface_passed");
            } catch (Exception | AssertionError failure) {
                result.putString("stream", failure.getClass().getSimpleName() + ": " + failure.getMessage());
            }
        });
        if("native_interface_passed".equals(result.getString("stream"))){
            try{
                result.putString("memory_scale",verifyIndexedProjectMemory(getTargetContext()).toString());
                result.putString("project_intelligence",verifyArtifactInventory(getTargetContext()).toString());
            }catch(Exception|AssertionError failure){
                result.putString("stream",failure.getClass().getSimpleName()+": "+failure.getMessage());
            }
        }
        finish("native_interface_passed".equals(result.getString("stream")) ? Activity.RESULT_OK : Activity.RESULT_CANCELED, result);
    }

    private void verify() throws Exception {
        Context context = getTargetContext();
        verifyAdaptiveAdmission(context);
        verifySymbolicComputation(context);
        verifyOwnerProjectFocus();
        verifyProjectVisuals(context);
        AssistantConversation conversation = new AssistantConversation();
        long revision = conversation.begin("Estimate a transfer");
        conversation.update(revision, "```asterion_ui\n" + DOCUMENT + "```", "completed");
        AssistantConversation.Message message = conversation.messages.get(1);
        AssistantInterface spec = AssistantInterface.parse(DOCUMENT);
        JSONObject[] reviewed = {null};
        AssistantInterfaceView.Host host = new AssistantInterfaceView.Host() {
            public AssistantInterfaceState snapshot() { return message.interfaceState; }
            public boolean commit(AssistantInterfaceState next) {
                message.interfaceState = next;
                try { ControlAssistantMemory.saveConversation(context, conversation); }
                catch (Exception error) { throw new AssertionError(error); }
                return true;
            }
            public void submit(String event) { throw new AssertionError("unexpected assistant submission"); }
            public void review(JSONObject proposal) { reviewed[0] = proposal; }
        };
        View view = AssistantInterfaceView.render(context, spec, 0xffeeeeee, 0xff999999, 0xff223344, host);
        require(find(view, "54 MB") != null && find(view, "4.5 s") != null, "initial native bindings");
        require(find(view, "Current  ·  54") != null && find(view, "Capacity  ·  180") != null, "initial native chart");
        require(find(view, "Large batch") == null && reviewed[0] == null, "initial condition and review isolation");
        ((Button)find(view, "Use 8 files")).performClick();
        require(find(view, "144 MB") != null && find(view, "12 s") != null, "recomputed native bindings");
        require(find(view, "Current  ·  144") != null && find(view, "Current  ·  54") == null, "chart recomputed after state change");
        require(find(view, "Large batch") != null && reviewed[0] == null, "updated condition without tool submission");
        AssistantConversation recovered = ControlAssistantMemory.loadConversation(context, conversation.id);
        require(spec.restore(recovered.messages.get(1).interfaceState).get("files") == 8, "encrypted state restoration");
        ((Button)find(view, "Review queue")).performClick();
        require(reviewed[0] != null && reviewed[0].getJSONObject("payload").getInt("files") == 8,
            "explicit review receives current values");
    }

    private static JSONObject tier(String file,String sha,long bytes,String precision)throws Exception{
        return new JSONObject().put("file",file).put("bytes",bytes).put("sha256",sha)
            .put("source","Synthetic signed-profile parser fixture only")
            .put("foundation_revision","a".repeat(40)).put("qualification_evidence_sha256","b".repeat(64))
            .put("distribution","owner_import").put("weight_precision",precision)
            .put("max_input_chars",24000).put("max_new_tokens",768).put("context_tokens",4096)
            .put("system_text","Same cognitive identity").put("allow_smaller_context",true)
            .put("memory_budget",new JSONObject().put("resident_weight_bytes",bytes)
                .put("workspace_bytes",256L<<20).put("kv_bytes_per_token",128L<<10))
            .put("adapter",new JSONObject().put("file","fixture-adapter.gguf")
                .put("bytes",1L<<20).put("sha256","c".repeat(64)).put("base_sha256",sha));
    }
    private static int admit(OnDeviceModelProfile p,long available,boolean warm){
        return ModelMemoryPolicy.context(available,128L<<20,false,false,p.residentBytes,
            p.adapterBytes,p.workspaceBytes,p.kvBytesPerToken,p.contextTokens,p.outputTokens,
            p.allowSmallerContext,warm);
    }
    private static void verifyAdaptiveAdmission(Context context)throws Exception{
        JSONObject high=tier("fixture-q4.gguf","d".repeat(64),3032091584L,"Q4_K_M");
        JSONObject compact=tier("fixture-iq2.gguf","e".repeat(64),1953751008L,"IQ2_M");
        high.put("fallback_profiles",new org.json.JSONArray().put(compact));
        java.util.List<OnDeviceModelProfile> profiles=OnDeviceModelProfile.parseProfiles(high);
        require(profiles.size()==2&&profiles.get(0).adapterSha256.equals(profiles.get(1).adapterSha256),
            "signed tiers share one learned adapter");
        OnDeviceModelProfile q4=profiles.get(0),iq2=profiles.get(1);
        try{admit(q4,3_000_000_000L,false);throw new AssertionError("Q4 admitted without memory");}
        catch(IllegalStateException expected){require(expected.getMessage().contains("memory_budget"),"Q4 low-memory failure");}
        try{admit(iq2,2_000_000_000L,false);throw new AssertionError("compact admitted without reserve");}
        catch(IllegalStateException expected){require(expected.getMessage().contains("memory_budget"),"compact low-memory failure");}
        require(admit(iq2,3_000_000_000L,false)>=1024,"3GB compact context");
        require(admit(q4,4_000_000_000L,false)>=1024,"4GB admitted Q4");
        require(admit(q4,5_000_000_000L,false)==4096,"5GB full Q4 context");
        require(admit(q4,2_000_000_000L,true)==4096,"warm resident is not double counted");
        long cold=ModelMemoryPolicy.minimumCold(q4.residentBytes,q4.adapterBytes,q4.workspaceBytes,
            q4.kvBytesPerToken,q4.contextTokens,q4.outputTokens,q4.allowSmallerContext);
        require(!ModelMemoryPolicy.considerUpgrade(3_000_000_000L,128L<<20,iq2.residentBytes,cold,1),
            "upgrade cooldown");
        require(ModelMemoryPolicy.considerUpgrade(3_000_000_000L,128L<<20,iq2.residentBytes,cold,30000),
            "reclaim estimate warrants fresh sample");
        require(!ModelMemoryPolicy.considerUpgrade(3_000_000_000L,128L<<20,0,cold,30000),
            "fresh sample still denies cold upgrade");
        require(ModelMemoryPolicy.considerUpgrade(5_000_000_000L,128L<<20,0,cold,30000),
            "fresh high-memory sample permits upgrade");
        try{ModelMemoryPolicy.context(5_000_000_000L,128L<<20,true,false,q4.residentBytes,
            q4.adapterBytes,q4.workspaceBytes,q4.kvBytesPerToken,4096,768,true,false);
            throw new AssertionError("low-memory flag ignored");}
        catch(IllegalStateException expected){require("android_memory_pressure".equals(expected.getMessage()),"low memory gate");}
        compact.put("foundation_revision","f".repeat(40));
        try{OnDeviceModelProfile.parseProfiles(high);throw new AssertionError("unrelated foundation accepted");}
        catch(IllegalArgumentException expected){require("incompatible_adaptive_profile".equals(expected.getMessage()),"foundation binding");}
        compact.put("foundation_revision","a".repeat(40)).remove("qualification_evidence_sha256");
        try{OnDeviceModelProfile.parseProfiles(high);throw new AssertionError("unqualified fallback accepted");}
        catch(IllegalArgumentException expected){require("incompatible_adaptive_profile".equals(expected.getMessage()),"qualification gate");}
        require(OnDeviceModelProfile.readProfiles(context).size()==1,"existing signed legacy profile unchanged");
    }


    private static String computeBlock(String body){
        String fence=String.valueOf((char)96).repeat(3);
        return fence+AssistantCompute.FENCE+"\n"+body+"\n"+fence;
    }
    private static AssistantCompute.Receipt compute(String body){
        AssistantCompute.Receipt receipt=AssistantCompute.direct(computeBlock(body));
        require(receipt!=null&&receipt.ok(),"valid computation: "+body+(receipt==null?"":": "+receipt.error));
        return receipt;
    }
    private static void rejectCompute(String body){
        AssistantCompute.Receipt receipt=AssistantCompute.direct(computeBlock(body));
        require(receipt!=null&&!receipt.ok(),"invalid input not rejected");
    }
    private static void verifySymbolicComputation(Context context)throws Exception{
        require(compute("linear|x|y\neq|2|3|7\neq|4|-1|5").result.contains("x = 11/7, y = 9/7"),
            "exact rational linear solution");
        require(compute("linear|x\neq|0.25|1/3").result.contains("x = 4/3"),"decimal and fractional coefficients");
        require(compute("linear|x|y\neq|1|1|3").result.contains("Free variable y: x = -1, y = 1"),
            "parametric nullspace");
        require(compute("linear|x\neq|1|2\neq|1|3").result.contains("0 = 1"),"inconsistency certificate");
        require(compute("linear|x\neq|0|0").result.contains("Infinitely many solutions"),"zero rank");
        require(compute("linear|x|y\neq|0|1|2\neq|1|0|3\neq|1|1|5").result.contains("x = 3, y = 2"),
            "row swap and overdetermined system");
        require(compute("schedule\ntask|Build|3|\ntask|Test|5|Build\ntask|Docs|2|Build\ntask|Release|1|Test,Docs")
            .result.contains("Minimum completion time: 9 time units"),"minimum dependency makespan");
        require(compute("schedule\ntask|Build|3|\ntask|Test|5|Build\ntask|Docs|2|Build\ntask|Release|1|Test,Docs")
            .result.contains("Docs | 3 | 5 | 6 | 3"),"schedule slack");
        require(compute("schedule\ntask|A|1|B\ntask|B|2|A").result.contains("cycle A -> B -> A"),"cycle witness");
        require(compute("schedule\ntask|A|3|\ntask|B|8|").result.contains("A | 0 | 3 | 5 | 5"),"independent branches");
        require(compute("path|A|D\nedge|A|B|4\nedge|B|D|4\nedge|A|C|2\nedge|C|B|1\nedge|C|D|9")
            .result.contains("A -> C -> B -> D.\nTotal cost: 7"),"optimal path, not greedy destination");
        require(compute("path|A|B\nedge|B|A|1").result.contains("No directed path"),"unreachable path");
        require(compute("path|A|A\nedge|A|B|0").result.contains("Total cost: 0"),"zero length route");
        require(compute("path|A|C\nedge|A|B|0\nedge|B|A|0\nedge|B|C|0").result.contains("Total cost: 0"),
            "zero cost cycle handled");
        rejectCompute("linear|x|x\neq|1|2|3");
        rejectCompute("linear|x\neq|1/0|2");
        rejectCompute("linear|x\neq|System.exit(0)|2");
        rejectCompute("schedule\ntask|A|2|Unknown");
        rejectCompute("schedule\ntask|A|1|\ntask|A|3|");
        rejectCompute("path|A|B\nedge|A|B|-1");
        rejectCompute("path|A|B\nedge|A|B|2\nedge|A|B|1");
        require(!AssistantCompute.direct(computeBlock("linear|x\neq|1|2")+"\nignored").ok(),"trailing data rejected");
        require(AssistantCompute.direct(computeBlock("linear|x\neq|1|2").replace("\n","\r\n")).ok(),"CRLF supported");
        // Seeded independent exact integer solutions, with nonzero diagonal
        // coefficients and a guaranteed full-rank triangular coefficient matrix.
        java.util.Random random=new java.util.Random(20261201L);
        for(int sample=0;sample<32;sample++){
            long[] x={random.nextInt(31)-15,random.nextInt(31)-15,random.nextInt(31)-15};
            StringBuilder rows=new StringBuilder("linear|x|y|z");
            for(int i=0;i<3;i++){
                long rhs=0;long[] coefficients=new long[3];
                for(int j=i;j<3;j++){
                    coefficients[j]=j==i?random.nextInt(7)+1:random.nextInt(15)-7;
                    rhs+=coefficients[j]*x[j];
                }
                rows.append("\neq|").append(coefficients[0]).append("|").append(coefficients[1])
                    .append("|").append(coefficients[2]).append("|").append(rhs);
            }
            require(compute(rows.toString()).result.contains("x = "+x[0]+", y = "+x[1]+", z = "+x[2]),
                "generated independent exact solution "+sample);
        }
        // Real Android assistant generation entry point, not just a direct
        // solver call. The native symbolic branch must succeed without model
        // weights; its telemetry must explicitly report no neural inference.
        InferenceGate.Request request=new InferenceGate.Request();
        String answer=OnDeviceLlm.generate(context,computeBlock("linear|x\neq|3|7"),request);
        require(answer.contains("x = 7/3")&&"end_of_generation".equals(request.finishReason()),
            "integrated direct assistant computation");
        JSONObject metrics=OnDeviceLlm.status(context).getJSONObject("last_completed_generation");
        require("native_symbolic".equals(metrics.getString("engine"))&&!metrics.getBoolean("model_used")
            &&metrics.getBoolean("local_compute_verified"),"truthful model-free telemetry");
    }


    private static long metric(String report,String label){
        java.util.regex.Matcher m=java.util.regex.Pattern.compile(java.util.regex.Pattern.quote(label)+": ([0-9]+)").matcher(report);
        require(m.find(),"missing memory metric "+label);return Long.parseLong(m.group(1));
    }

    private static JSONObject verifyIndexedProjectMemory(Context context)throws Exception{
        // Exercise the identical Unicode term and overlapping-window semantics,
        // including a term truncated at an excerpt boundary. No probabilistic
        // prefilter may remove a hit from the original exact ranker.
        String unicode=" ".repeat(1595)+"abcdefghijkl ＡＳＴＥＲＩＯＮ mémoire 日本語検索 "+
            "漢字かなカナ 한글 💫 "+("ordinary evidence ").repeat(700)+"tailidentifier";
        ProjectSourceText sample=new ProjectSourceText("MetadataKeyword",unicode.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        java.util.List<ProjectSourceText.Passage> spans=sample.passages();
        ProjectSourceIndex decoded=ProjectSourceIndex.decode(ProjectSourceIndex.build(spans,unicode.length()).encode(),unicode.length());
        for(String term:new String[]{"abcde","abcdefghijkl","asterion","mémoire","日本語","語検","한글","tailidentifier","MetadataKeyword","missingword"}){
            AssistantMemorySearch baseline=new AssistantMemorySearch(term),filtered=new AssistantMemorySearch(term);
            for(int i=0;i<spans.size();i++){
                ProjectSourceText.Passage p=spans.get(i);
                require(decoded.matches(i,p.start,p.end),"exact indexed span");
                String id="passage-"+i;
                baseline.add(id,"Index fixture",sample.name,p.text,1,true);
                if(decoded.mightMatch(i,filtered)||filtered.matchesMetadata(sample.name))
                    filtered.add(id,"Index fixture",sample.name,p.text,1,true);
            }
            require(baseline.render().equals(filtered.render()),"index changed exact search result for "+term);
        }
        // Real v3 -> v4 database migration on this disposable emulator.
        // Only the derived index table is removed. Original encrypted data,
        // IDs, history and the original AndroidKeyStore key remain untouched.
        String migrationProject="Index Migration Fixture",legacyText="Legacyquartz exact archived decision.";
        String legacyId=ControlAssistantMemory.importProjectSource(context,migrationProject,
            new ProjectSourceText("legacy-source.txt",legacyText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        java.io.File database=context.getDatabasePath("asterion_control_ai_memories_v1.db");
        try(android.database.sqlite.SQLiteDatabase db=android.database.sqlite.SQLiteDatabase.openDatabase(
                database.getAbsolutePath(),null,android.database.sqlite.SQLiteDatabase.OPEN_READWRITE)){
            db.execSQL("DROP TABLE project_source_index");db.setVersion(3);
        }
        require(ControlAssistantMemory.readProjectSource(context,migrationProject,legacyId).equals(legacyText),"migration preserves exact original");
        String migrated=ControlAssistantMemory.projectSourceContext(context,migrationProject,"Legacyquartz",new InferenceGate.Request());
        require(migrated.contains(legacyText)&&metric(migrated,"derived indexes repaired")==1,"legacy source reindexed after exact digest");
        String indexed=ControlAssistantMemory.projectSourceContext(context,migrationProject,"Legacyquartz",new InferenceGate.Request());
        require(indexed.contains(legacyText)&&metric(indexed,"indexed documents")==1,"persistent index reopened");
        // Authenticated index corruption must fall back to exact originals, not
        // silently hide them, and must never rewrite the source passages.
        try(android.database.sqlite.SQLiteDatabase db=android.database.sqlite.SQLiteDatabase.openDatabase(
                database.getAbsolutePath(),null,android.database.sqlite.SQLiteDatabase.OPEN_READWRITE)){
            android.content.ContentValues row=new android.content.ContentValues();
            row.put("payload",new byte[32]);db.update("project_source_index",row,"source_id=?",new String[]{legacyId});
        }
        String repaired=ControlAssistantMemory.projectSourceContext(context,migrationProject,"Legacyquartz",new InferenceGate.Request());
        require(repaired.contains(legacyText)&&metric(repaired,"invalid indexes")==1&&metric(repaired,"derived indexes repaired")==1,
            "damaged index recovered from exact authenticated data");
        require(ControlAssistantMemory.deleteProjectSource(context,migrationProject,legacyId),"delete original and index");
        try(android.database.sqlite.SQLiteDatabase db=android.database.sqlite.SQLiteDatabase.openDatabase(
                database.getAbsolutePath(),null,android.database.sqlite.SQLiteDatabase.OPEN_READONLY);
                android.database.Cursor rows=db.rawQuery("SELECT COUNT(*) FROM project_source_index WHERE source_id=?",new String[]{legacyId})){
            require(rows.moveToFirst()&&rows.getInt(0)==0,"deleted source left no derived index");
        }

        // Real Android storage corpus, larger than the previous 32 MiB scan
        // ceiling. The wanted original is older than every distractor. Test
        // data contains only synthetic non-owner content.
        String project="Large Index Fixture",marker="stellarcinnabarvault";
        String sentence="calibration transmission catalogue stability verified numerical workspace archival reference measured component deterministic output.\n";
        int repeats=1_800_000/sentence.length();
        String body=sentence.repeat(repeats);
        java.util.List<String> ids=new java.util.ArrayList<>();
        long bytes=0,newerBytes=0,words=0,started=android.os.SystemClock.elapsedRealtime();
        String oldest=null,oldText=null;
        for(int i=0;i<20;i++){
            String text="Synthetic batch "+i+"\n"+(i==0?marker+" retained original requirement.\n":"")+body;
            byte[] raw=text.getBytes(java.nio.charset.StandardCharsets.UTF_8);
            String id=ControlAssistantMemory.importProjectSource(context,project,new ProjectSourceText("corpus-"+i+".txt",raw));
            ids.add(id);bytes+=raw.length;words+=(long)repeats*13;
            if(i==0){oldest=id;oldText=text;}else newerBytes+=raw.length;
        }
        long importMs=android.os.SystemClock.elapsedRealtime()-started;
        require(newerBytes>32L*1024*1024&&words>1_000_000,"scale fixture exceeds old scan ceiling");
        String isolatedId=ControlAssistantMemory.importProjectSource(context,"Different Index Fixture",
            new ProjectSourceText("unrelated.txt",(marker+" foreign project only").getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        long before=android.os.SystemClock.elapsedRealtime();
        String result=ControlAssistantMemory.projectSourceContext(context,project,marker,new InferenceGate.Request());
        long queryMs=android.os.SystemClock.elapsedRealtime()-before;
        require(result.contains("coverage: all project passages"),"complete indexed lexical coverage: "+result.substring(0,Math.min(600,result.length())));
        require(result.contains(oldest+"/0")&&result.contains(marker+" retained original requirement.")&&!result.contains(isolatedId),
            "old exact passage and project isolation");
        long considered=metric(result,"Considered passages"),decrypted=metric(result,"decrypted passages"),
            skipped=metric(result,"conservative lexical prefilter skipped");
        require(metric(result,"indexed documents")==20&&considered>4000&&decrypted<16&&considered==decrypted+skipped,
            "large corpus was not selectively retrieved");
        require(ControlAssistantMemory.readProjectSource(context,project,oldest).equals(oldText),"complete old original still recoverable");
        for(String id:ids)require(ControlAssistantMemory.deleteProjectSource(context,project,id),"fixture deletion");
        require(ControlAssistantMemory.deleteProjectSource(context,"Different Index Fixture",isolatedId),"cross-project fixture deletion");
        return new JSONObject().put("source_bytes",bytes).put("newer_source_bytes",newerBytes)
            .put("synthetic_word_occurrences_lower_bound",words).put("documents",20)
            .put("considered_passages",considered).put("decrypted_passages",decrypted).put("prefiltered_passages",skipped)
            .put("import_ms",importMs).put("retrieval_ms",queryMs)
            .put("legacy_migration",true).put("authenticated_index_recovery",true)
            .put("exact_old_source_readback",true).put("project_isolation",true)
            .put("lexical_coverage_complete",true).put("physical_samsung_verified",false);
    }


    private static void verifyOwnerProjectFocus()throws Exception{
        JSONObject nexus=new JSONObject().put("package","com.asterion.nexus.acceptance").put("name","Asterion Nexus");
        JSONObject old=new JSONObject().put("package","com.asterion.rounder").put("name","Asterion Rounder");
        require(AssistantProjectFocus.providerBonus(nexus,"index my asset library","General")>0,"Nexus preferred for library task");
        require(AssistantProjectFocus.providerBonus(old,"index my asset library","General")<0,"legacy deprioritized");
        require(AssistantProjectFocus.providerBonus(old,"inspect Rounder migration","Nexus")==0,"explicit legacy discovery preserved");
        require(AssistantProjectFocus.providerBonus(nexus,"write an essay","General")==0,"no unrelated provider preference");
        require(AssistantProjectFocus.context("What is photosynthesis?","General").isEmpty(),"no unrelated project instructions");
        require(AssistantProjectFocus.context("Asterion creative merger","Asterion").contains("open decision"),"creative consolidation not finalized");
        require(AssistantProjectFocus.context("Nexus migration","Nexus").contains("retirement is intended"),"retirement distinguished from actual state");
        JSONObject relevant=new JSONObject().put("name","library.index").put("intent","catalogue.refresh");
        JSONObject unrelated=new JSONObject().put("name","status").put("intent","health");
        require(AssistantCapabilities.actionRank(relevant,"refresh library index")>AssistantCapabilities.actionRank(unrelated,"refresh library index"),
            "signed actions ranked by relevant capability");
    }
    private static void verifyProjectVisuals(Context context)throws Exception{
        String doc="""
            {"version":1,"title":"Project decisions","state":{"mode":{"min":0,"max":2,"initial":0}},
              "layout":{"type":"column","children":[
                {"type":"choice","label":"Architecture","field":"mode","options":[
                  {"label":"Compare designs","value":0},{"label":"Use verified design","value":2}]},
                {"type":"table","label":"Evidence comparison","headers":["Design","Status"],"rows":[["A","Pending"],["B","Verified"]]},
                {"type":"flow","label":"Acceptance workflow","steps":["Inspect original","Implement","Test actual behavior"]},
                {"type":"when","formula":"$mode","children":[{"type":"text","label":"Selected verified design"}]},
                {"type":"event","name":"record_choice","label":"Submit selection"}
              ]}}
            """;
        AssistantInterface spec=AssistantInterface.parse(doc);
        AssistantInterfaceState[] stored={null};String[] event={null};
        AssistantConversation chat=new AssistantConversation();
        long revision=chat.begin("Compare architectures");
        chat.update(revision,computeBlock("linear|x\neq|1|1"),"completed");
        AssistantInterfaceView.Host host=new AssistantInterfaceView.Host(){
            public AssistantInterfaceState snapshot(){return stored[0];}
            public boolean commit(AssistantInterfaceState next){
                stored[0]=next;chat.messages.get(1).interfaceState=next;
                try{ControlAssistantMemory.saveConversation(context,chat);}catch(Exception error){throw new AssertionError(error);}
                return true;
            }
            public void submit(String message){event[0]=message;}
            public void review(JSONObject proposal){throw new AssertionError("visuals must not execute a provider action");}
        };
        View view=AssistantInterfaceView.render(context,spec,0xffeeeeee,0xff999999,0xff223344,host);
        require(find(view,"Evidence comparison")!=null&&find(view,"Verified")!=null&&find(view,"Test actual behavior")!=null,"native table and flow render");
        require(find(view,"Selected verified design")==null&&event[0]==null,"conditional view and event initial state");
        ((android.widget.RadioButton)find(view,"Use verified design")).performClick();
        require(find(view,"Selected verified design")!=null&&event[0]==null,"choice updates without dispatch");
        AssistantConversation restored=ControlAssistantMemory.loadConversation(context,chat.id);
        require(spec.restore(restored.messages.get(1).interfaceState).get("mode")==2,"encrypted project choice restoration");
        ((Button)find(view,"Submit selection")).performClick();
        require(event[0]!=null&&event[0].contains("\"mode\":2"),"explicit event reflects current choice");
        for(String invalid:new String[]{doc.replace("\"value\":2","\"value\":5"),doc.replace("\"value\":2","\"value\":0"),
                doc.replace("[\"B\",\"Verified\"]","[\"B\"]"),doc.replace("[\"Inspect original\",\"Implement\",\"Test actual behavior\"]","[\"One\"]")}){
            try{AssistantInterface.parse(invalid);throw new AssertionError("invalid project visual accepted");}
            catch(IllegalArgumentException expected){}
        }
    }
    private static JSONObject verifyArtifactInventory(Context context)throws Exception{
        // Actual APK of the isolated Android target, not a synthetic claim
        // about package contents or the owner's installed production APK.
        java.io.File apk=new java.io.File(context.getApplicationInfo().sourceDir);
        JSONObject observed;
        try(java.io.FileInputStream input=new java.io.FileInputStream(apk)){
            observed=AssistantArtifactInspection.inspect(input.getChannel());
        }
        require(observed.getString("format").equals("APK_candidate")&&observed.getBoolean("manifest_present")&&
            observed.getInt("dex_files")>0&&observed.getBoolean("inventory_complete")&&
            !observed.getBoolean("signature_verified")&&!observed.getBoolean("execution_performed"),"actual APK inventory");
        java.security.MessageDigest hash=java.security.MessageDigest.getInstance("SHA-256");
        try(java.io.InputStream input=new java.io.FileInputStream(apk)){
            byte[] buffer=new byte[65536];int n;while((n=input.read(buffer))!=-1)hash.update(buffer,0,n);
        }
        StringBuilder digest=new StringBuilder();for(byte b:hash.digest())digest.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        require(observed.getString("sha256").equals(digest.toString()),"independent APK hash");
        int entries;
        try(java.util.zip.ZipFile zip=new java.util.zip.ZipFile(apk)){entries=zip.size();}
        require(observed.getInt("archive_members")==entries,"independent APK directory count");
        java.io.File fixture=java.io.File.createTempFile("artifact-fixture",".bin",context.getCacheDir());
        try{
            byte[] elf=new byte[64];elf[0]=127;elf[1]=69;elf[2]=76;elf[3]=70;elf[4]=2;elf[5]=1;elf[6]=1;elf[16]=3;elf[18]=(byte)183;
            java.nio.file.Files.write(fixture.toPath(),elf);
            try(java.io.FileInputStream input=new java.io.FileInputStream(fixture)){
                JSONObject facts=AssistantArtifactInspection.inspect(input.getChannel());
                require(facts.getString("architecture").equals("ARM64")&&facts.getInt("bits")==64,"ELF header observation");
            }
            byte[] malformed=new byte[64];malformed[0]=77;malformed[1]=90;
            java.nio.file.Files.write(fixture.toPath(),malformed);
            try(java.io.FileInputStream input=new java.io.FileInputStream(fixture)){
                AssistantArtifactInspection.inspect(input.getChannel());throw new AssertionError("malformed PE accepted");
            }catch(java.io.IOException expected){}
        }finally{if(!fixture.delete())throw new AssertionError("fixture cleanup failed");}
        return new JSONObject().put("project_focus_verified",true).put("native_choice_table_flow_verified",true)
            .put("actual_apk_members",entries).put("actual_apk_dex",observed.getInt("dex_files"))
            .put("actual_apk_hash_verified",true).put("elf_fixture_verified",true).put("malformed_pe_rejected",true)
            .put("physical_device_verified",false).put("complete_reverse_engineering_qualified",false);
    }

    private static View find(View view, String value) {
        if (view instanceof TextView text && value.contentEquals(text.getText())) return view;
        if (view instanceof ViewGroup group)
            for (int i = 0; i < group.getChildCount(); i++) {
                View found = find(group.getChildAt(i), value);
                if (found != null) return found;
            }
        return null;
    }
    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
}
