package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only presentation of an explicitly selected acquisition result. This
 * checks the UI contract only; the native operation verifies the model seal,
 * acquired evidence and the actual host-authorized observation before use. */
final class ControlVisualWorkPreview {
    private ControlVisualWorkPreview(){}

    static JSONObject acquiredModel(String operation,JSONObject result){
        if(!"cognition.visual.learn".equals(operation)&&!"cognition.visual.retract".equals(operation))return null;
        if(result==null||!"acquired".equals(result.opt("state"))||result.has("hostRejectedResult")||result.has("error")
            ||result.has("ok")&&!Boolean.TRUE.equals(result.opt("ok")))return null;
        JSONObject model=result.optJSONObject("model"),state=model==null?null:model.optJSONObject("state");
        if(model==null||model.length()!=2||!(model.opt("revision") instanceof String revision)
            ||!revision.matches("[0-9a-f]{64}")||state==null||state.length()!=3
            ||!java.util.Set.of("asterion.control.visual-memory/1","asterion.control.visual-memory/2","asterion.control.visual-memory/3","asterion.control.visual-memory/4","asterion.control.visual-memory/5").contains(state.optString("schema",""))
            ||state.optJSONArray("examples")==null||integer(state.opt("generation"))<0)return null;
        return model;
    }

    static boolean interpreted(JSONObject receipt,String revision){
        JSONObject pixels=receipt==null?null:receipt.optJSONObject("pixels");
        JSONObject view=receipt==null?null:receipt.optJSONObject("visualInterpretation");
        return receipt!=null&&Boolean.TRUE.equals(receipt.opt("ok"))&&pixels!=null
            &&Boolean.TRUE.equals(pixels.opt("available"))&&view!=null
            &&"interpreted".equals(view.opt("state"))
            &&"asterion.control.visual-interpretation/1".equals(view.opt("schema"))
            &&revision.equals(view.opt("modelRevision"))&&view.optJSONArray("regions")!=null
            &&view.optJSONObject("coverage")!=null;
    }

    static boolean presentable(JSONObject receipt,String revision){
        if(interpreted(receipt,revision))return true;
        JSONObject pixels=receipt==null?null:receipt.optJSONObject("pixels"),view=receipt==null?null:receipt.optJSONObject("visualInterpretation");
        return receipt!=null&&Boolean.TRUE.equals(receipt.opt("ok"))&&pixels!=null&&Boolean.TRUE.equals(pixels.opt("available"))
            &&view!=null&&"unavailable".equals(view.opt("state"))&&revision.equals(view.opt("modelRevision"));
    }

    static String render(JSONObject receipt,String revision){
        if(presentable(receipt,revision)&&!interpreted(receipt,revision)){
            String reason=receipt.optJSONObject("visualInterpretation").optString("reason");
            String detail=reason.startsWith("E_RESOURCE")?"The current computation could not fit its resource grant.":
                "native_scene_unavailable".equals(reason)?"Native scene measurements are unavailable for this sample.":
                "The acquired model could not produce a verified native interpretation for this sample.";
            return "One captured sample · Read-only\n\nInterpretation unavailable. "+detail+
                "\nNo candidate labels or absence claims were established. Read-only details contain the returned reason.";
        }
        if(!interpreted(receipt,revision))return "No current interpretation was confirmed.";
        JSONObject view=receipt.optJSONObject("visualInterpretation"),coverage=view.optJSONObject("coverage");
        JSONArray regions=view.optJSONArray("regions");
        StringBuilder text=new StringBuilder("One captured sample · Read-only\n")
            .append("Candidate labels come from the selected visual examples. They are uncertain and are not independently calibrated.\n")
            .append("This view does not establish screen text, an action target or a verified world fact.\n\n");
        JSONObject source=view.optJSONObject("source");
        long captured=source==null?-1:integer(source.opt("capturedElapsedMs"));
        if(captured>=0)text.append("Captured at device uptime ").append(captured).append(" ms. This sample does not update as the screen changes.\n");
        long processed=integer(coverage.opt("processedPixels")),required=integer(coverage.opt("requiredPixels"));
        boolean counted=processed>=0&&required>0&&processed<=required;
        boolean complete=Boolean.TRUE.equals(coverage.opt("complete"))&&counted&&processed==required;
        text.append(complete?"Sampled frame coverage is complete; recognition can still be incomplete.":
            "Partial or unconfirmed sampled frame coverage. Unobserved areas remain unknown.");
        if(counted)text.append("\nProcessed ").append(processed).append(" of ").append(required).append(" sampled pixels.");
        text.append(" Missing pixels are not evidence that an object is absent.\n\n");
        int matched=0,ambiguous=0,partial=0,unacquired=0;
        for(int i=0;i<regions.length();i++){
            JSONObject row=regions.optJSONObject(i);
            String state=row==null?"":row.optString("state");
            switch(state){case "acquired-match"->matched++;case "ambiguous"->ambiguous++;
                case "incomplete-tile-shape"->partial++;default->unacquired++;}
        }
        text.append(matched).append(" regions with an acquired candidate; ").append(ambiguous).append(" ambiguous; ")
            .append(partial).append(" incomplete at tile boundaries; ").append(unacquired).append(" without an acquired interpretation.\n");
        JSONObject layout=view.optJSONObject("layoutHypotheses");
        JSONArray relations=layout==null?null:layout.optJSONArray("relations");
        if(complete&&relations!=null&&relations.length()>0){
            text.append("\nPossible measurements in adjacent lines");
            for(int i=0;i<Math.min(4,relations.length());i++){
                JSONObject row=relations.optJSONObject(i);if(row==null)continue;
                text.append("\n").append(label(row.opt("upperCandidate"))).append(" ")
                    .append(row.optString("relation")).append(" ").append(label(row.opt("lowerCandidate")));
            }
            text.append("\nThese comparisons depend on the glyph readings. Verify the original before use.\n");
        }
        int shown=Math.min(12,regions.length());
        for(int i=0;i<shown;i++){
            JSONObject row=regions.optJSONObject(i);
            text.append("\nRegion ").append(i+1).append(" · ");
            if(row==null){text.append("Unconfirmed region.");continue;}
            switch(row.optString("state")){
                case "acquired-match"->text.append("Candidate ").append(label(row.opt("candidateLabel")));
                case "ambiguous"->text.append("Ambiguous candidates");
                case "incomplete-tile-shape"->text.append("Incomplete shape at a tile boundary");
                case "insufficient-distribution-support"->text.append("Nearest example fits; source-balanced class evidence insufficient");
                default->text.append("No acquired interpretation");
            }
            JSONArray bounds=row.optJSONArray("nativeBounds");
            if(bounds!=null&&bounds.length()==4&&integer(bounds.opt(0))>=0&&integer(bounds.opt(1))>=0
                &&integer(bounds.opt(2))>=0&&integer(bounds.opt(3))>=0)
                text.append(" · native bounds ").append(bounds);
            JSONObject topology=row.optJSONObject("measuredTopology");
            if(topology!=null&&"asterion.control.visual-topology/1".equals(topology.optString("schema"))&&integer(topology.opt("holes"))>=0)
                text.append(" · measured enclosed holes ").append(integer(topology.opt("holes")));
            JSONObject spatial=row.optJSONObject("measuredSpatial");
            if(spatial!=null&&"asterion.control.visual-spatial-moments/1".equals(spatial.optString("schema")))
                text.append(" · measured joint spatial moments");
            JSONArray alternatives=row.optJSONArray("alternatives");
            int total=0,listed=0;
            for(int j=0;alternatives!=null&&j<alternatives.length();j++){
                JSONObject alternative=alternatives.optJSONObject(j);
                if(alternative==null||!Boolean.TRUE.equals(alternative.opt("withinAcquiredEnvelope")))continue;
                total++;
                if(listed<6){text.append(listed++==0?"\n  Acquired alternatives: ":", ").append(label(alternative.opt("label")));}
            }
            if(total>listed)text.append("; ").append(total-listed).append(" more in the read-only details");
        }
        if(shown<regions.length())text.append("\n\nShowing ").append(shown).append(" of ").append(regions.length())
            .append(" regions. Other regions and every alternative remain in the read-only details.");
        if(regions.length()==0)text.append("\nNo measured region was interpreted; this does not establish an empty screen.");
        return text.toString();
    }

    private static String label(Object value){
        if(!(value instanceof String text)||text.isBlank())return "(unconfirmed label)";
        StringBuilder clean=new StringBuilder("“");int shown=0;
        for(int offset=0;offset<text.length()&&shown<80;shown++){
            int point=text.codePointAt(offset);offset+=Character.charCount(point);
            clean.appendCodePoint(Character.isISOControl(point)||Character.getType(point)==Character.FORMAT?0xfffd:point);
        }
        if(text.codePointCount(0,text.length())>80)clean.append('…');
        return clean.append('”').toString();
    }
    private static long integer(Object value){
        return value instanceof Integer||value instanceof Long?((Number)value).longValue():-1;
    }
}
