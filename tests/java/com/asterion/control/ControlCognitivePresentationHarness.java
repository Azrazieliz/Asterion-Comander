package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
public final class ControlCognitivePresentationHarness {
    private static void require(boolean condition,String message){if(!condition)throw new AssertionError(message);}
    public static void main(String[] args)throws Exception{
        JSONObject unique=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","unique").put("names",new JSONArray().put("voltage").put("current")).put("particular",new JSONArray().put("31/7").put("-2/9"));
        String text=ControlCognitivePresentation.render(unique);require(text.contains("voltage = 31/7")&&text.contains("current = -2/9"),"Exact values lost their variable identity");require(!text.contains("independently"),"Absent verification was invented");
        unique.put("verification",new JSONObject().put("certificate_recomputed",true).put("original_residuals",new JSONArray().put("0").put("0")));require(ControlCognitivePresentation.render(unique).contains("independently recomputed"),"Actual certificate receipt was not shown");
        JSONObject family=new JSONObject(unique.toString()).put("status","underdetermined").put("nullspace",new JSONArray().put(new JSONArray().put("1").put("2")));text=ControlCognitivePresentation.render(family);require(text.contains("family of solutions")&&!text.contains("Unique"),"Underdetermined system falsely presented as unique");
        JSONObject impossible=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","inconsistent");require(ControlCognitivePresentation.render(impossible).startsWith("No solution"),"Inconsistency was hidden");
        JSONObject reasoning=new JSONObject().put("schema","asterion.control.grounded-reasoning/1").put("queries",new JSONArray().put(new JSONObject().put("query",new JSONObject().put("predicate","valid").put("args",new JSONArray().put("candidate"))).put("status","both")).put(new JSONObject().put("query",new JSONObject().put("predicate","safe").put("args",new JSONArray().put("candidate"))).put("status","unknown")));
        text=ControlCognitivePresentation.render(reasoning);require(text.contains("Conflicting evidence")&&text.contains("Unknown"),"Conflict or uncertainty was flattened");require(!text.contains("independently replayed"),"Missing proof replay was claimed");
        System.out.println("cognitive_presentation_passed: exact mappings, incomplete evidence, solution families, conflicts and unknowns");
    }
}
