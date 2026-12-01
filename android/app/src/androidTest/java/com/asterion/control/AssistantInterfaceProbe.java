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
        finish("native_interface_passed".equals(result.getString("stream")) ? Activity.RESULT_OK : Activity.RESULT_CANCELED, result);
    }

    private void verify() throws Exception {
        Context context = getTargetContext();
        verifyAdaptiveAdmission(context);
        verifySymbolicComputation(context);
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
