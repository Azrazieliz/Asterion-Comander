package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact transient native translation, with explicit capture authority doubles. */
final class ControlScreenTranslationJniTest {
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    public static void main(String[] args)throws Exception{
        require(NativeControlKernel.available(),"Missing actual native runtime");
        ControlScreenTranslation.Pin pin=ControlScreenTranslation.pin();
        require(pin!=null&&pin.current(),"Missing capture fixture");
        JSONObject receipt=new JSONObject().put("ok",true).put("pixels",new JSONObject().put("available",true)
            .put("generation",pin.generation()).put("near_black",false))
            .put("accessibility",new JSONObject().put("available",true))
            .put("text_regions",new JSONArray().put(new JSONObject().put("text","Nexus uses memory.")));
        var regions=ControlScreenTranslation.regions(receipt,pin);
        require(regions.size()==1,"Exact accessible text not selected");
        ControlScreenTranslation.Worker worker=(request,stop)->ControlNativeCognition.runTransient(
            request.put("memory_bytes",1L<<30),null,NativeControlKernel::callAuthenticatedContinuation,stop);
        String answer=ControlScreenTranslation.translate(regions.get(0),"fr",pin,()->false,worker);
        require("Nexus utilise memory.".equals(answer),"Actual native selected screen translation failed");
        JSONObject discussed=ControlScreenTranslation.ask(regions.get(0),"What does Nexus use?",pin,()->false,worker);
        require(discussed!=null&&discussed.getJSONObject("reviewedEvidence").getInt("sourcesIntegrated")==1,
            "Selected text did not enter the actual shared native reasoning workspace");
        require(!discussed.getJSONObject("grounding").getBoolean("worldEffectsExecuted")&&
            "volatile-history-disabled".equals(discussed.opt("retention")),"Screen question acquired effects or retention");
        ControlScreenTranslation.Dialogue dialogue=new ControlScreenTranslation.Dialogue(regions.get(0),pin);
        ControlScreenTranslation.DialogueWorker conversational=(request,context,stop)->ControlNativeCognition.runTransient(
            request.put("memory_bytes",1L<<30),context,NativeControlKernel::callAuthenticatedContinuation,stop);
        JSONObject first=dialogue.ask("What does Nexus use?",()->false,conversational);
        require(first!=null&&dialogue.hasContext(),"Actual native selected screen dialogue did not retain its live context");
        JSONObject followup=dialogue.ask("Why?",()->false,conversational);
        require(followup!=null&&followup.getJSONObject("meaning").optBoolean("explain")&&
            "conditional".equals(followup.getJSONObject("answers").opt("status"))&&
            followup.getJSONObject("reviewedEvidence").getInt("sourcesIntegrated")==1&&
            !followup.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),
            "The exact selected screen claim did not support native conversational follow-up explanation");
        receipt.getJSONObject("pixels").put("native_width",900).put("native_height",600)
            .put("temporal_comparison_available",true).put("changed_regions",new JSONArray()
            .put(new JSONObject().put("native_bounds",new JSONArray("[675,450,787,525]"))));
        receipt.getJSONObject("accessibility").put("coordinate_space","accessibility_screen").put("truncated",false);
        JSONArray nodes=new JSONArray();
        for(Object[] item:new Object[][]{{"Résumé Δ","[12,210,210,270]",false},{"Inspect","[242,211,362,260]",true},
                {"Inspect","[242,50,360,104]",true},{"軌道","[240,340,380,391]",false}}){
            nodes.put(new JSONObject().put("text",item[0]).put("bounds",new JSONArray((String)item[1]))
                .put("clickable",item[2]).put("id","private-resource"));
        }
        receipt.put("text_regions",nodes);
        var layout=ControlScreenTranslation.layout(receipt,pin);
        require(layout!=null&&!layout.text().contains("private-resource"),"Scene leaked device identifiers");
        var spatial=new ControlScreenTranslation.Dialogue(layout,pin);
        JSONObject duplicate=spatial.ask("Where is Inspect?",()->false,conversational);
        require(duplicate.getJSONObject("answers").getJSONObject("layout").getJSONArray("matches").length()==2,
            "Duplicate controls collapsed");
        JSONObject specific=spatial.ask("Which button is right of Résumé Δ?",()->false,conversational);
        require(specific.getJSONObject("answers").getJSONObject("layout").getJSONArray("matches").getJSONObject(0).getInt("index")==1,
            "Wrong row correspondence");
        JSONObject below=spatial.ask("What is below it?",()->false,conversational);
        require(below.getString("answer").contains("軌道")&&!below.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),
            "Missing root-bound reference or unauthorized action");
        require(ControlCognitivePresentation.interaction(below).text().contains("軌道"),"Layout evidence did not reach user presentation");
        JSONObject change=spatial.ask("What changed?",()->false,conversational);
        require(change.getString("answer").contains("lower right")&&
            !change.getJSONObject("answers").getJSONObject("layout").getBoolean("pixelAlignmentVerified"),"Inferred false pixel alignment");
        spatial.retire();
        require(!spatial.hasContext(),"Layout outlived grant");
        ControlViewportHost.verify(pin,conversational);
        boolean bounded=false;
        try{ControlScreenTranslation.ask(regions.get(0),"What does Nexus use?",pin,()->false,(request,stop)->{
            require("What does Nexus use?".equals(request.opt("text"))&&
                "Nexus uses memory.".equals(request.getJSONArray("reviewedSources").getJSONObject(0).opt("text")),
                "Original screen text was interpolated into the request instead of being reviewed evidence");
            JSONObject result=worker.run(request,stop);ControlAccessibilityService.active=null;return result;
        });}catch(InterruptedException revoked){bounded=true;}
        require(bounded,"Revoked screen access retained a source-grounded response");
        require(!dialogue.current()&&!dialogue.hasContext(),"Revoked screen grant retained dialogue context");
        ControlAccessibilityService.active=pin.access();
        require(!dialogue.current(),"Reopened access resurrected a retired selected-screen dialogue");
        receipt.getJSONObject("pixels").put("near_black",true);
        require(ControlScreenTranslation.regions(receipt,pin).isEmpty(),"Protected or dark raster became accessible text");
        receipt.getJSONObject("pixels").put("near_black",false).put("generation",pin.generation()+1);
        require(ControlScreenTranslation.regions(receipt,pin).isEmpty(),"Wrong sharing generation accepted");
        boolean stopped=false;
        try{ControlScreenTranslation.translate(regions.get(0),"fr",pin,()->false,(request,stop)->{
            JSONObject result=worker.run(request,stop);
            ControlAccessibilityService.active=null;
            return result;
        });}catch(InterruptedException revoked){stopped=true;}
        require(stopped&&!pin.current(),"Revoked screen access retained translated text");
        try{ControlScreenTranslation.translate(regions.get(0),"fr",pin,()->false,(request,stop)->{
            throw new AssertionError("Retired authority dispatched a translation");
        });throw new AssertionError("Retired authority was accepted");}catch(InterruptedException expected){}
        System.out.println("Actual native screen text translation and revocation boundary passed");
    }
}
