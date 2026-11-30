package com.asterion.control;

import java.math.BigDecimal;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import org.json.JSONObject;

public final class AssistantInterfaceTest {
    static final String DOCUMENT = """
        {"version":1,"title":"Transfer forecast",
         "state":{"files":{"min":1,"max":20,"initial":4},"rate":{"min":1,"max":100,"initial":10}},
         "layout":{"type":"column","children":[
           {"type":"panel","children":[{"type":"text","label":"Use the measured size and rate."}]},
           {"type":"range","field":"files","label":"File count"},
           {"type":"row","children":[
             {"type":"value","label":"Total","formula":"$files * 20","unit":"MB"},
             {"type":"value","label":"Duration","formula":"$files * 20 / $rate","unit":"s"}]},
           {"type":"when","formula":"$files - 10","children":[{"type":"text","label":"Large batch"}]},
           {"type":"set","label":"Reset count","field":"files","formula":"4"},
           {"type":"event","label":"Continue analysis","name":"continue_analysis"},
           {"type":"review","label":"Review queue","package":"com.asterion.nexus","action":"queue.test",
            "payload":{"fileCount":{"formula":"$files"},"sourceId":"reviewed-sample"}}
         ]}}
        """;

    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            AssistantInterface external = AssistantInterface.parse(Files.readString(Path.of(args[0])));
            System.out.println("Validated " + external.title + " with " + external.fields.size() + " state fields");
            return;
        }
        AssistantInterface view = AssistantInterface.parse(DOCUMENT);
        Map<String, Integer> initial = view.restore(null);
        check(initial.equals(Map.of("files", 4, "rate", 10)), "defaults");
        AssistantInterface.Group layout = (AssistantInterface.Group)view.layout;
        AssistantInterface.Group row = (AssistantInterface.Group)layout.children().get(2);
        AssistantInterface.Value duration = (AssistantInterface.Value)row.children().get(1);
        check(duration.formula().evaluate(initial).equals("8"), "real calculation");
        AssistantInterfaceState changed = view.update(initial, "files", 12);
        AssistantInterface reopened = AssistantInterface.parse(DOCUMENT);
        AssistantInterfaceState persisted = AssistantInterface.loadState(
            new JSONObject(AssistantInterface.saveState(changed).toString()));
        Map<String, Integer> restored = reopened.restore(persisted);
        check(duration.formula().evaluate(restored).equals("24"), "calculation after restore");
        AssistantInterface.When condition = (AssistantInterface.When)layout.children().get(3);
        check(new BigDecimal(condition.formula().evaluate(initial)).signum() < 0, "initial condition");
        check(new BigDecimal(condition.formula().evaluate(restored)).signum() > 0, "updated condition");
        AssistantInterface.Review review = (AssistantInterface.Review)layout.children().get(6);
        JSONObject payload = review.proposal(restored).getJSONObject("payload");
        check(payload.getInt("fileCount") == 12 && payload.getString("sourceId").equals("reviewed-sample"),
            "signed-operation proposal uses restored inputs");
        check(AssistantInterface.parse(DOCUMENT.replace("Transfer forecast", "Other response"))
            .restore(persisted).equals(initial), "state isolation by document hash");
        reject(() -> view.update(initial, "files", 21));
        reject(() -> AssistantInterface.parse(DOCUMENT.replace("$rate", "$private")));
        reject(() -> AssistantInterface.parse(DOCUMENT.replace("$rate", "java.lang.Runtime")));
        reject(() -> AssistantInterface.parse(DOCUMENT + "{}"));
        reject(() -> AssistantInterface.parse(DOCUMENT.replace("\"panel\"", "\"webview\"")));
        reject(() -> AssistantInterface.parse(DOCUMENT.replace("\"name\":\"continue_analysis\"", "\"script\":\"arbitrary\"")));
        reject(() -> AssistantInterface.parse("[".repeat(80) + "]".repeat(80)));
        reject(() -> AssistantInterface.parse("/* \" */" + "[".repeat(100) + "]".repeat(100)));
        System.out.println("Native interface calculations, restoration, scope and review payload passed");
    }

    private interface Operation { void run() throws Exception; }
    private static void reject(Operation attempt) throws Exception {
        try { attempt.run(); }
        catch (IllegalArgumentException | org.json.JSONException expected) { return; }
        throw new AssertionError("Unsafe interface was accepted");
    }
    private static void check(boolean passed, String message) {
        if (!passed) throw new AssertionError(message);
    }
}
