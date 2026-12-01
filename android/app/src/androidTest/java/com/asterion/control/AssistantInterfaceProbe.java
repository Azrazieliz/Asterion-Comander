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
