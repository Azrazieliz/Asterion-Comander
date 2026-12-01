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
