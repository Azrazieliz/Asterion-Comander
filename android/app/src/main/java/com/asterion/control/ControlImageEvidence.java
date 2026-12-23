package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;

/** Typed exact sample evidence for the shared native workspace.
 * No pixels or original image permission are retained in this representation. */
final class ControlImageEvidence {
    private ControlImageEvidence(){}
    private static String sha(String text)throws Exception{
        // HexFormat is not available on all supported Android API levels.
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8));
        StringBuilder out=new StringBuilder(64);
        for(byte b:digest)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static JSONObject observed(String root,String identity,String predicate,JSONArray arguments)throws Exception{
        return new JSONObject().put("id",root+":"+identity).put("atom",new JSONObject().put("predicate",predicate)
            .put("arguments",arguments).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root));
    }
    private static String region(String root,int first){return root+":region:"+first;}
    private static boolean pairPredicate(String predicate){return switch(predicate){
        case "sample_region_strictly_left_of","sample_region_strictly_above","sample_region_bounds_enclose","sample_region_boundary_adjacency"->true;
        default->false;
    };}
    private static void relation(JSONArray facts,String root,String predicate,Object... values)throws Exception{
        JSONArray arguments=new JSONArray(java.util.Arrays.asList(values));
        facts.put(observed(root,predicate+":"+sha(arguments.toString()),predicate,arguments));
    }
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured)throws Exception{
        return source(pin,originalWidth,originalHeight,width,height,measured,null);
    }
    static String recognitionSummary(ControlVisualTextLines.Result result){
        if(result==null)return "";
        StringBuilder text=new StringBuilder("Local OCR candidates (not exact transcription):");
        if(!result.resourceAdmitted())return "Local OCR unavailable within current phone resources.";
        if(!result.hasCandidates())return "Local OCR found no sufficiently supported line candidates.";
        for(ControlVisualTextLines.Line line:result.lines())text.append("\n• ").append(line.text()).append(" [").append(line.admitted()).append('/').append(line.total()).append(" supported glyphs]").append(line.text().equals(line.tentative())?"":"; uncertain reading: "+line.tentative());
        return text.toString();
    }
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition)throws Exception{
        return source(pin,originalWidth,originalHeight,width,height,measured,recognition,null);
    }
    static String iconSummary(ControlVisualIconRecognition.Result result){
        if(result==null)return "";
        StringBuilder text=new StringBuilder("Local visual interface-symbol hypotheses (not verified actions):");
        if(!result.resourceAdmitted())return "Local visual symbol recognition unavailable within current phone resources.";
        if(result.icons().isEmpty())return "No independently calibrated interface-symbol candidates admitted.";
        for(var icon:result.icons())text.append("\n• ").append(icon.label().replace('|','/')).append(" · sample bounds (").append(icon.left()).append(',').append(icon.top()).append(")–(").append(icon.right()).append(',').append(icon.bottom()).append(')');
        return text.toString();
    }
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons)throws Exception{
        if(measured==null||width<1||height<1||width>originalWidth||height>originalHeight)throw new IllegalArgumentException("invalid_measured_frame");
        String root="reviewed-image:"+pin,body=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),pin)+"\n"+measured.answer();
        JSONArray facts=new JSONArray().put(observed(root,"width","width",new JSONArray().put(root).put(originalWidth)))
            .put(observed(root,"height","height",new JSONArray().put(root).put(originalHeight)))
            .put(observed(root,"sample_width","sample_width",new JSONArray().put(root).put(width)))
            .put(observed(root,"sample_height","sample_height",new JSONArray().put(root).put(height)));
        // Each actual frame is its own entity, not a conflict over one anonymous image.
        java.util.HashSet<Integer> regions=new java.util.HashSet<>();int rank=0;
        int pairCount=0,regionCount=0;for(ControlImageMeasurements.Observation observation:measured.observations()){
            if(pairPredicate(observation.predicate()))pairCount++;
            else if("sample_connected_color_region".equals(observation.predicate()))regionCount++;
        }
        // Store dense exact relations as one typed graph rather than thousands
        // of duplicate source entities. Native query projection brings back
        // matching original relations, including on scoped follow-ups.
        boolean packed=pairCount>2L*regionCount&&regionCount>0;
        JSONObject graph=new JSONObject();java.util.HashSet<String> rawWitnesses=new java.util.HashSet<>();
        for(ControlImageMeasurements.Observation observation:measured.observations()){
            if(packed&&pairPredicate(observation.predicate())){
                JSONArray rows=graph.optJSONArray(observation.predicate());if(rows==null){rows=new JSONArray();graph.put(observation.predicate(),rows);}
                rows.put(new JSONArray(observation.values()));
                // A genuine exemplar preserves the relation vocabulary for
                // the shared contextual-language discovery lane. All edges
                // remain available through exact native projection.
                if(!rawWitnesses.add(observation.predicate()))continue;
            }
            JSONArray arguments=new JSONArray().put(root);
            for(Object value:observation.values())arguments.put(value);
            facts.put(observed(root,observation.predicate()+":"+sha(arguments.toString()),observation.predicate(),arguments));
            if("sample_connected_color_region".equals(observation.predicate())&&observation.values().size()==8&&
                observation.values().get(0) instanceof Integer first&&regions.add(first)){
                // Source-local entity identity and relational projection.
                // Region labels are measured graph nodes, not recognized objects.
                String entity=region(root,first),label="region "+(++rank);
                relation(facts,root,"image_region",root,entity);
                relation(facts,root,"region_label",entity,label);
                relation(facts,root,"alias_of",label,entity);
                relation(facts,root,"alias_of","region-"+rank,entity);
                relation(facts,root,"has_color",entity,observation.values().get(7));
                relation(facts,root,"pixel_count",entity,observation.values().get(1));
            }
        }
        if(packed)relation(facts,root,"image_region_relation_graph",root,graph);
        // Keep the exact numerical evidence above, and additionally expose
        // ordinary binary relations to the existing native semantic reasoner.
        // Dense graphs preserve the original observations in the packed graph.
        java.util.HashSet<String> binaryWitnesses=new java.util.HashSet<>();
        for(ControlImageMeasurements.Observation observation:measured.observations()){
            if(packed&&pairPredicate(observation.predicate())&&!binaryWitnesses.add(observation.predicate()))continue;
            String predicate=switch(observation.predicate()){
                case "sample_region_strictly_left_of"->"left_of";
                case "sample_region_strictly_above"->"above";
                case "sample_region_bounds_enclose"->"bounds_enclose";
                case "sample_region_boundary_adjacency"->"adjacent_to";
                default->"";
            };
            if(predicate.isEmpty()||observation.values().size()<2||!(observation.values().get(0) instanceof Integer a)||
                !(observation.values().get(1) instanceof Integer b)||a.equals(b)||!regions.contains(a)||!regions.contains(b))continue;
            String one=region(root,a),two=region(root,b);relation(facts,root,predicate,one,two);
            if("adjacent_to".equals(predicate))relation(facts,root,predicate,two,one);
        }
        if(recognition!=null){
            String summary=recognitionSummary(recognition);body+="\n"+summary;
            relation(facts,root,"local_ocr_resource_admitted",root,recognition.resourceAdmitted());
            var calibration=recognition.calibration();if(calibration!=null){
                if(!recognition.modelRevision().matches("[0-9a-f]{64}"))throw new IllegalArgumentException("invalid_visual_model_revision");
                relation(facts,root,"local_ocr_model_revision",root,recognition.modelRevision());
                relation(facts,root,"local_ocr_synthetic_evaluation",root,calibration.classes(),calibration.fit(),calibration.calibrationExamples(),calibration.evaluationExamples(),calibration.evaluationAccepted(),calibration.evaluationCorrect(),calibration.evaluationWrong());
            }
            int ordinal=0;for(ControlVisualTextLines.Line line:recognition.lines()){
                if(line.left()<0||line.top()<0||line.right()>width||line.bottom()>height||line.left()>=line.right()||line.top()>=line.bottom())throw new IllegalArgumentException("invalid_recognized_line_extent");
                String entity=root+":ocr-line:"+(++ordinal);
                relation(facts,root,"local_ocr_candidate",root,entity);
                relation(facts,root,"local_ocr_candidate_text",entity,line.text());
                relation(facts,root,"local_ocr_tentative_text",entity,line.tentative());
                relation(facts,root,"local_ocr_candidate_bounds",entity,line.left(),line.top(),line.right(),line.bottom());
                relation(facts,root,"local_ocr_candidate_support",entity,line.admitted(),line.total());
                // Inferred text is a hypothesis; the fact above only attests
                // the recognizer produced this candidate, not its truth.
                JSONObject hypothesis=observed(root,"ocr-hypothesis:"+ordinal,"image_text_hypothesis",new JSONArray().put(entity).put(line.tentative()));hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
            }
        }
        if(icons!=null){
            body+="\n"+iconSummary(icons);relation(facts,root,"local_visual_symbol_resource_admitted",root,icons.resourceAdmitted());
            relation(facts,root,"local_visual_symbol_proposals",root,icons.proposals(),icons.inspected());
            var c=icons.calibration();if(c!=null){
                if(!icons.revision().matches("[0-9a-f]{64}"))throw new IllegalArgumentException("invalid_visual_symbol_model_revision");
                relation(facts,root,"local_visual_symbol_model_revision",root,icons.revision());
                relation(facts,root,"local_visual_symbol_original_style_evaluation",root,c.classes(),c.fit(),c.calibrationExamples(),c.evaluationExamples(),c.evaluationAccepted(),c.evaluationCorrect(),c.evaluationWrong());
            }
            int ordinal=0;for(var icon:icons.icons()){
                if(icon.left()<0||icon.top()<0||icon.right()>width||icon.bottom()>height||icon.left()>=icon.right()||icon.top()>=icon.bottom())throw new IllegalArgumentException("invalid_visual_symbol_extent");
                String entity=root+":visual-symbol:"+(++ordinal);
                relation(facts,root,"image_interface_symbol_candidate",root,entity);
                relation(facts,root,"image_visual_symbol_candidate_label",entity,icon.label());
                relation(facts,root,"image_visual_symbol_bounds",entity,icon.left(),icon.top(),icon.right(),icon.bottom());
                relation(facts,root,"image_visual_symbol_support",entity,icon.distance(),icon.margin(),icon.foreground());
                JSONObject hypothesis=observed(root,"visual-symbol-hypothesis:"+ordinal,"image_symbol_identity_hypothesis",new JSONArray().put(entity).put(icon.label()));
                hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
                // Combine actual symbol and OCR regions geometrically. A
                // neighboring text candidate is not proof of a button action.
                if(recognition!=null){int lineIndex=0;
                    for(var line:recognition.lines()){lineIndex++;
                        int verticalOverlap=Math.max(0,Math.min(icon.bottom(),line.bottom())-Math.max(icon.top(),line.top()));
                        int distance=Math.max(0,Math.max(icon.left(),line.left())-Math.min(icon.right(),line.right()));
                        int scale=Math.max(icon.bottom()-icon.top(),line.bottom()-line.top());
                        if(verticalOverlap*2>=Math.min(icon.bottom()-icon.top(),line.bottom()-line.top())&&distance<=scale*3){
                            String lineEntity=root+":ocr-line:"+lineIndex;
                            relation(facts,root,"image_symbol_text_horizontal_alignment",entity,lineEntity,distance,verticalOverlap);
                            if(icon.right()<=line.left())relation(facts,root,"left_of",entity,lineEntity);
                            else if(line.right()<=icon.left())relation(facts,root,"left_of",lineEntity,entity);
                        }
                    }
                }
            }
        }
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",pin)
            .put("sourceSha256",sha(body)).put("kind","local-image-measurement").put("text",body).put("facts",facts);
    }
}
