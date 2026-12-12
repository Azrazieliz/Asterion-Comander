package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
public final class ControlCognitivePresentationHarness {
    private static void require(boolean condition,String message){if(!condition)throw new AssertionError(message);}
    private static void exactPreviews(JSONObject unique)throws Exception{
        String ratio="9".repeat(1210)+"/2";
        JSONObject large=new JSONObject(unique.toString()).put("particular",new JSONArray().put("31/7").put(ratio));
        JSONObject envelope=new JSONObject().put("ok",true).put("result",large);
        String before=envelope.toString(),full=ControlCognitivePresentation.render(envelope);
        require(full.contains("current = "+ratio)&&full.contains("independently recomputed"),"Full rational or proof lost");
        String preview=ControlCognitivePresentation.render(envelope,1200);
        require(preview.length()<=1200&&preview.contains("voltage = 31/7")&&!preview.contains("current =")&&
            preview.contains("complete evidence"),"A short preview can cut the denominator off an exact value");
        require(ControlCognitivePresentation.render(envelope,full.length()).equals(full),"Exact fit was shortened");
        require(before.equals(envelope.toString()),"Rendering changed the original evidence");
        JSONObject family=new JSONObject(unique.toString()).put("status","underdetermined")
            .put("particular",new JSONArray().put("31/7").put("0"))
            .put("nullspace",new JSONArray().put(new JSONArray().put(ratio).put("1")));
        String direction=ControlCognitivePresentation.render(family,256);
        require(direction.length()<=256&&!direction.contains("Direction 1:")&&direction.contains("complete evidence"),
            "A partial solution direction was exposed");
    }
    private static void hypothesisLabels()throws Exception{
        JSONObject observation=new JSONObject().put("proof","sensor").put("hypothetical",false);
        JSONObject assumption=new JSONObject().put("proof","forecast").put("hypothetical",true);
        JSONArray assumed=new JSONArray().put(assumption),observed=new JSONArray().put(observation);
        JSONObject row=new JSONObject().put("query",new JSONObject().put("predicate","rain")
            .put("args",new JSONArray().put("Paris"))).put("status","supported").put("support",assumed);
        JSONObject result=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
            .put("queries",new JSONArray().put(row)).put("verification",new JSONObject().put("proof_replayed",true));
        String text=ControlCognitivePresentation.render(result);
        require(text.contains("Supported (hypothetical evidence only)")&&text.contains("independently replayed"),
            "Proof replay was mistaken for observed support");
        row.put("support",new JSONArray().put(observation).put(assumption));
        require(ControlCognitivePresentation.render(result).contains("Supported (includes hypothetical evidence)"),
            "Mixed provenance was flattened");
        row.put("status","both").put("support",observed).put("opposition",assumed);
        require(ControlCognitivePresentation.render(result).contains("Conflicting evidence (opposition: hypothetical evidence only)"),
            "A hypothetical objection was presented as an observed conflict");
        row.put("status","refuted").put("support",JSONObject.NULL);
        require(ControlCognitivePresentation.render(result).contains("Refuted (hypothetical evidence only)"),
            "Hypothetical refutation was not qualified");
        row.put("status","supported").put("support",new JSONArray().put(observation)
            .put(new JSONObject().put("proof","sensor2").put("hypothetical",false))).put("opposition",JSONObject.NULL);
        require(ControlCognitivePresentation.render(result).startsWith("rain(Paris) — Supported\n"),
            "Corroborated support changed");
        row.put("support",new JSONArray().put(new JSONObject().put("hypothetical","false")));
        require(ControlCognitivePresentation.render(result).contains("Supported (provenance unknown)"),
            "A string was treated as a typed proof flag");
        row.put("status","unknown").put("support",JSONObject.NULL);
        result.put("verification",new JSONObject().put("proof_replayed","true"));
        require(ControlCognitivePresentation.render(result).equals("rain(Paris) — Unknown\n"),
            "Unknown or unverified evidence was promoted");
        row.put("status","supported").put("support",assumed);
        row.optJSONObject("query").put("args",new JSONArray().put("x".repeat(1178)));
        String limited=ControlCognitivePresentation.render(result,1200);
        require(limited.length()<=1200&&!limited.contains("Supported")&&limited.contains("complete evidence"),
            "A preview cut the qualification off a hypothetical result");
        row.optJSONObject("query").put("args",new JSONArray().put("Paris"));
        result.put("counterfactual",new JSONObject().put("isolated",true).put("base_modified",false));
        require(ControlCognitivePresentation.render(result).startsWith("Counterfactual scenario"),
            "An isolated branch was presented as the base result");
    }
    public static void main(String[] args)throws Exception{
        hypothesisLabels();
        JSONObject unique=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","unique").put("names",new JSONArray().put("voltage").put("current")).put("particular",new JSONArray().put("31/7").put("-2/9"));
        String text=ControlCognitivePresentation.render(unique);require(text.contains("voltage = 31/7")&&text.contains("current = -2/9"),"Exact values lost their variable identity");require(!text.contains("independently"),"Absent verification was invented");
        unique.put("verification",new JSONObject().put("certificate_recomputed",true).put("original_residuals",new JSONArray().put("0").put("0")));require(ControlCognitivePresentation.render(unique).contains("independently recomputed"),"Actual certificate receipt was not shown");
        exactPreviews(unique);
        JSONObject family=new JSONObject(unique.toString()).put("status","underdetermined").put("nullspace",new JSONArray().put(new JSONArray().put("1").put("2")));text=ControlCognitivePresentation.render(family);require(text.contains("family of solutions")&&!text.contains("Unique"),"Underdetermined system falsely presented as unique");
        JSONObject impossible=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","inconsistent");require(ControlCognitivePresentation.render(impossible).startsWith("No solution"),"Inconsistency was hidden");
        JSONObject reasoning=new JSONObject().put("schema","asterion.control.grounded-reasoning/1").put("queries",new JSONArray().put(new JSONObject().put("query",new JSONObject().put("predicate","valid").put("args",new JSONArray().put("candidate"))).put("status","both")).put(new JSONObject().put("query",new JSONObject().put("predicate","safe").put("args",new JSONArray().put("candidate"))).put("status","unknown")));
        text=ControlCognitivePresentation.render(reasoning);require(text.contains("Conflicting evidence")&&text.contains("Unknown"),"Conflict or uncertainty was flattened");require(!text.contains("independently replayed"),"Missing proof replay was claimed");
        System.out.println("cognitive_presentation_passed: exact mappings, incomplete evidence, solution families, conflicts and unknowns");
    }
}
