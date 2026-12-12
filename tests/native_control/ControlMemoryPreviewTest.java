package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Run with the integrated bounded exact formatter and compiled Activity. */
public final class ControlMemoryPreviewTest {
    public static void main(String[] args) throws Exception {
        JSONObject value=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","unique")
            .put("names",new JSONArray().put("x").put("y")).put("particular",new JSONArray().put("7/9").put("1/"));
        int fixed=ControlCognitivePresentation.render(value).length();
        JSONObject row=new JSONObject().put("value",value);
        for(int length:new int[]{999,1000,1001,1002,1107,1199,1200,1201}){
            value.getJSONArray("particular").put(1,"1/"+"7".repeat(length-fixed));
            String full=ControlCognitivePresentation.render(value),preview=ControlCognitionActivity.memoryPreview(row);
            if(full.length()!=length||!preview.equals(ControlCognitivePresentation.render(value,1000))
                    ||preview.length()>1000||!preview.contains("x = 7/9")
                    ||(length<=1000?!preview.equals(full):preview.contains("y = ")))
                throw new AssertionError("partial assignment at "+length);
        }
        String text="t".repeat(1001);
        String preview=ControlCognitionActivity.memoryPreview(row.put("text",text));
        if(!preview.startsWith(text.substring(0,1000)+"\n…")||!row.getString("text").equals(text))
            throw new AssertionError("plain text preview or original changed");
        String ownerJson="{  \"schema\": \"asterion.control.exact-linear-result/1\", \"note\": \"owner\"  }";
        row.put("text",ownerJson);
        for(Object marker:new Object[]{null,false,"true",1}){
            row.put("textGeneratedFromValue",marker);
            if(!ControlCognitionActivity.memoryPreview(row).equals(ownerJson))
                throw new AssertionError("explicit JSON was replaced");
        }
        row.remove("textGeneratedFromValue");
        String canonical=value.toString();
        row.put("text",canonical);
        if(!ControlCognitionActivity.memoryPreview(row).startsWith(canonical.substring(0,1000)+"\n…"))
            throw new AssertionError("legacy row was guessed from JSON shape");
        row.put("textGeneratedFromValue",true);
        if(!ControlCognitionActivity.memoryPreview(row).equals(ControlCognitivePresentation.render(value,1000))
                ||!row.getString("text").equals(canonical))
            throw new AssertionError("generated text obscured the typed result");
        row.remove("value");
        if(!ControlCognitionActivity.memoryPreview(row.put("text",ownerJson)).equals(ownerJson))
            throw new AssertionError("no value for marked row");
        System.out.println("16 exact memory preview boundary and provenance checks passed");
    }
}
