package com.asterion.control;

import java.math.BigDecimal;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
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
            if (args.length > 1) verifyScenario(external, args[1]);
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
        String chartDocument = """
            {"version":1,"title":"Bound chart","state":{"count":{"min":0,"max":20,"initial":3}},
             "layout":{"type":"chart","label":"Sizes","bars":[
                {"label":"Current","formula":"$count * 18"},
                {"label":"Capacity","formula":"180"}]}}
            """;
        AssistantInterface chartSpec = AssistantInterface.parse(chartDocument);
        AssistantInterface.Chart chart = (AssistantInterface.Chart)chartSpec.layout;
        Map<String,Integer> chartInitial = chartSpec.restore(null);
        AssistantStructured first = chart.data(chartInitial);
        check(first.rows.get(0).display.equals("54") && Math.abs(first.fraction(0)-0.3)<1e-10,
            "actual initial chart magnitude");
        AssistantStructured second = chart.data(chartSpec.restore(chartSpec.update(chartInitial, "count", 8)));
        check(second.rows.get(0).display.equals("144") && Math.abs(second.fraction(0)-0.8)<1e-10,
            "actual chart magnitude after state update");
        reject(() -> AssistantInterface.parse(chartDocument.replace("Capacity", "Current")));
        reject(() -> AssistantInterface.parse(chartDocument.replace("Current", "Bad|Label")));
        reject(() -> AssistantInterface.parse(chartDocument.replace("$count", "$missing")));
        reject(() -> ((AssistantInterface.Chart)AssistantInterface.parse(chartDocument.replace("$count * 18", "-1")).layout)
            .data(chartInitial));
        System.out.println("Native interface calculations, restoration, scope, chart and review payload passed");
    }

    private static void verifyScenario(AssistantInterface spec, String scenario) {
        int[] values = switch (scenario) {
            case "transfer-estimate" -> new int[]{3, 8};
            case "batch-build" -> new int[]{2, 4};
            case "cache-simulation" -> new int[]{2048, 4096};
            default -> throw new IllegalArgumentException("Unknown evaluation scenario");
        };
        String field = spec.fields.entrySet().stream()
            .filter(entry -> entry.getValue().initial() == values[0] && entry.getValue().max() >= values[1])
            .map(Map.Entry::getKey).findFirst().orElseThrow(() -> new IllegalArgumentException("Missing adjustable input"));
        Map<String, Integer> initial = spec.restore(null), updated = spec.restore(spec.update(initial, field, values[1]));
        List<String> start = outcomes(spec.layout, initial);
        List<String> after = outcomes(spec.layout, updated);
        boolean correct = switch (scenario) {
            case "transfer-estimate" -> start.containsAll(List.of("54", "4.5")) &&
                after.containsAll(List.of("144", "12")) &&
                start.stream().noneMatch(s -> s.startsWith("conditional:")) &&
                after.stream().anyMatch(s -> s.startsWith("conditional:"));
            case "batch-build" -> start.containsAll(List.of("1680", "840")) &&
                after.containsAll(List.of("1680", "420", "1260")) && after.contains("reset:" + field + "=2");
            case "cache-simulation" -> start.containsAll(List.of("544", "288", "event")) &&
                after.containsAll(List.of("1088", "576", "event")) &&
                start.stream().anyMatch(s -> s.toLowerCase(java.util.Locale.ROOT).contains("measured"));
            default -> false;
        };
        check(correct, "Native behavior mismatched. Initial " + start + ". Updated " + after);
    }

    private static List<String> outcomes(AssistantInterface.Node node, Map<String, Integer> state) {
        List<String> out = new ArrayList<>();
        if (node instanceof AssistantInterface.Group group) {
            for (var child : group.children()) out.addAll(outcomes(child, state));
        } else if (node instanceof AssistantInterface.Text text) out.add(text.label());
        else if (node instanceof AssistantInterface.Value value) out.add(value.formula().evaluate(state));
        else if (node instanceof AssistantInterface.SetValue action)
            out.add("reset:" + action.field() + "=" + action.formula().evaluate(state));
        else if (node instanceof AssistantInterface.Event) out.add("event");
        else if (node instanceof AssistantInterface.When when &&
                 new BigDecimal(when.formula().evaluate(state)).signum() > 0)
            for (var child : when.children()) for (var result : outcomes(child, state))
                out.add("conditional:" + result);
        return out;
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
