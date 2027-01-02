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
    /** New observations of exact raster text regions use spatial identity,
     * never the position of a line in a newly sorted recognizer result. An
     * overlapping candidate is not another physical label. */
    private record OcrRegion(String identity,int left,int top,int right,int bottom,String text) {
        boolean overlaps(ControlVisualTextLines.Line line){return Math.min(right,line.right())>Math.max(left,line.left())&&Math.min(bottom,line.bottom())>Math.max(top,line.top());}
    }
    static void appendReobservedText(JSONObject source,int width,int height,ControlVisualTextLines.Result result,String objectivePin)throws Exception{
        String root=source.getString("sourceRoot");if(!root.equals("reviewed-image:"+source.getString("sourceRevision"))||!objectivePin.matches("[0-9a-f]{64}")||!result.resourceAdmitted()||!result.modelRevision().matches("[0-9a-f]{64}"))throw new SecurityException("original_ocr_reobservation_scope");
        JSONArray facts=source.getJSONArray("facts");java.util.Map<String,String> words=new java.util.HashMap<>();java.util.List<JSONArray> bounds=new java.util.ArrayList<>();java.util.Set<String> ids=new java.util.HashSet<>();
        for(int i=0;i<facts.length();i++){JSONObject fact=facts.getJSONObject(i),atom=fact.getJSONObject("atom");ids.add(fact.getString("id"));JSONArray a=atom.getJSONArray("arguments");if("local_ocr_candidate_text".equals(atom.optString("predicate"))&&a.length()==2)words.put(a.getString(0),a.getString(1));else if("local_ocr_candidate_bounds".equals(atom.optString("predicate"))&&a.length()==5)bounds.add(a);}
        java.util.List<OcrRegion> regions=new java.util.ArrayList<>();for(JSONArray a:bounds)regions.add(new OcrRegion(a.getString(0),a.getInt(1),a.getInt(2),a.getInt(3),a.getInt(4),words.get(a.getString(0))));
        JSONArray receipt=new JSONArray().put(root).put(objectivePin).put(result.modelRevision()).put(result.lines().size());JSONObject scoped=observed(root,"local_ocr_original_raster_reobservation_scope:"+sha(receipt.toString()),"local_ocr_original_raster_reobservation_scope",receipt);if(ids.add(scoped.getString("id")))facts.put(scoped);
        for(var line:result.lines()){
            if(line.left()<0||line.top()<0||line.right()>width||line.bottom()>height||line.left()>=line.right()||line.top()>=line.bottom()||line.admitted()<2||line.admitted()>line.total()||line.text().isBlank())continue;
            JSONArray box=new JSONArray().put(line.left()).put(line.top()).put(line.right()).put(line.bottom());
            java.util.List<OcrRegion> overlap=regions.stream().filter(r->r.overlaps(line)).toList();
            if(!overlap.isEmpty()){
                // Keep the existing entity. Record a competing actual reading
                // only as a hypothesis, not a second independently located object.
                if(overlap.size()==1&&!line.text().equals(overlap.get(0).text())){
                    JSONArray args=new JSONArray().put(overlap.get(0).identity()).put(box).put(line.text()).put(line.tentative()).put(line.admitted()).put(line.total()).put(result.modelRevision()).put(objectivePin);
                    JSONObject f=observed(root,"ocr-reobservation-alternative:"+sha(args.toString()),"local_ocr_reobserved_alternative_hypothesis",args).put("epistemic","hypothesis");if(ids.add(f.getString("id")))facts.put(f);
                }
                continue;
            }
            String regionPin=sha(box.toString()),entity=root+":ocr-line:reobserved-"+regionPin;
            // The same exact region keeps its identity across objectives; an
            // equal label at a different non-overlapping region is distinct.
            relation(facts,root,"local_ocr_candidate",root,entity);relation(facts,root,"local_ocr_candidate_text",entity,line.text());relation(facts,root,"local_ocr_tentative_text",entity,line.tentative());
            relation(facts,root,"local_ocr_candidate_bounds",entity,line.left(),line.top(),line.right(),line.bottom());relation(facts,root,"local_ocr_candidate_support",entity,line.admitted(),line.total());
            if(!line.recognitionContext().isEmpty()&&line.contextualModelRevision().matches("[a-f0-9]{64}")&&line.contextualEvaluationExamples()>0&&line.contextualEvaluationWrong()>=0&&line.contextualEvaluationWrong()<=line.contextualEvaluationExamples())relation(facts,root,"local_ocr_contextual_reading",entity,line.recognitionContext(),line.contextualModelRevision(),line.contextualEvaluationExamples(),line.contextualEvaluationWrong());
            relation(facts,root,"local_ocr_original_raster_reobservation",entity,root,objectivePin,result.modelRevision(),box);
            facts.put(observed(root,"ocr-reobserved-hypothesis:"+regionPin,"image_text_hypothesis",new JSONArray().put(entity).put(line.tentative())).put("epistemic","hypothesis"));
            regions.add(new OcrRegion(entity,line.left(),line.top(),line.right(),line.bottom(),line.text()));
        }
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
    // Spatial context for genuine recognized candidates. Panel boundaries
    // are measured raster separations, not an asserted application layout.
    private static int panelFor(java.util.List<ControlVisualTextLines.Panel> panels,int left,int top,int right,int bottom){
        int found=-1;for(int i=0;i<panels.size();i++){var p=panels.get(i);
            if(left>=p.left()&&top>=p.top()&&right<=p.right()&&bottom<=p.bottom()){
                if(found>=0)return -1;found=i;
            }
        }return found;
    }
    private static int labelDistance(ControlVisualIconRecognition.Icon icon,ControlVisualTextLines.Line line){
        int ih=icon.bottom()-icon.top(),lh=line.bottom()-line.top();
        int vo=Math.max(0,Math.min(icon.bottom(),line.bottom())-Math.max(icon.top(),line.top()));
        int horizontal=Math.max(0,Math.max(icon.left(),line.left())-Math.min(icon.right(),line.right()));
        if(vo*2<Math.min(ih,lh)||horizontal>Math.max(ih,lh)*3)return Integer.MAX_VALUE;
        return horizontal*2+Math.abs(icon.top()+icon.bottom()-line.top()-line.bottom());
    }
    private static void visualLayout(JSONArray facts,String root,int width,int height,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons)throws Exception{
        if(recognition==null)return;var panels=recognition.panels();var lines=recognition.lines();
        for(int i=0;i<panels.size();i++){var p=panels.get(i);
            if(p.left()<0||p.top()<0||p.right()>width||p.bottom()>height||p.left()>=p.right()||p.top()>=p.bottom())throw new IllegalArgumentException("invalid_visual_panel_extent");
            String entity=root+":visual-panel:"+(i+1);
            relation(facts,root,"image_raster_panel_candidate",root,entity);
            relation(facts,root,"image_raster_panel_bounds",entity,p.left(),p.top(),p.right(),p.bottom());
        }
        int[] linePanel=new int[lines.size()];
        for(int i=0;i<lines.size();i++){var line=lines.get(i);int at=panelFor(panels,line.left(),line.top(),line.right(),line.bottom());linePanel[i]=at;
            if(at>=0)relation(facts,root,"visual_panel_contains_candidate_bounds",root+":visual-panel:"+(at+1),root+":ocr-line:"+(i+1));
        }
        // Reading order only between candidates in the same measured panel:
        // never infer that adjacent letters in separate panes form a label.
        for(int i=0;i<lines.size();i++){var a=lines.get(i);int nearest=-1,distance=Integer.MAX_VALUE;boolean ambiguous=false;
            for(int j=0;j<lines.size();j++){if(i==j||linePanel[i]!=linePanel[j]||!panels.isEmpty()&&linePanel[i]<0)continue;var b=lines.get(j);
                if(a.bottom()>b.top()||Math.min(a.right(),b.right())<=Math.max(a.left(),b.left()))continue;
                int gap=b.top()-a.bottom();if(gap<distance){nearest=j;distance=gap;ambiguous=false;}else if(gap==distance)ambiguous=true;
            }
            if(nearest>=0&&!ambiguous){String from=root+":ocr-line:"+(i+1),to=root+":ocr-line:"+(nearest+1);
                relation(facts,root,"visual_next_aligned_text_below",from,to,distance);relation(facts,root,"above",from,to);
            }
        }
        if(icons==null)return;var symbols=icons.icons();int[] bestLine=new int[symbols.size()],bestIcon=new int[lines.size()],iconScore=new int[symbols.size()],lineScore=new int[lines.size()];
        java.util.Arrays.fill(bestLine,-1);java.util.Arrays.fill(bestIcon,-1);java.util.Arrays.fill(iconScore,Integer.MAX_VALUE);java.util.Arrays.fill(lineScore,Integer.MAX_VALUE);
        for(int i=0;i<symbols.size();i++){var icon=symbols.get(i);int at=panelFor(panels,icon.left(),icon.top(),icon.right(),icon.bottom());
            if(at>=0)relation(facts,root,"visual_panel_contains_candidate_bounds",root+":visual-panel:"+(at+1),root+":visual-symbol:"+(i+1));
            for(int j=0;j<lines.size();j++){if(at!=linePanel[j]||!panels.isEmpty()&&at<0)continue;int score=labelDistance(icon,lines.get(j));if(score==Integer.MAX_VALUE)continue;
                if(score<iconScore[i]){iconScore[i]=score;bestLine[i]=j;}else if(score==iconScore[i])bestLine[i]=-1;
                if(score<lineScore[j]){lineScore[j]=score;bestIcon[j]=i;}else if(score==lineScore[j])bestIcon[j]=-1;
            }
        }
        for(int i=0;i<symbols.size();i++){int j=bestLine[i];if(j<0||bestIcon[j]!=i)continue;
            String symbol=root+":visual-symbol:"+(i+1),line=root+":ocr-line:"+(j+1);
            relation(facts,root,"visual_mutually_nearest_aligned_candidates",symbol,line,iconScore[i]);
            // The possible semantic relation is deliberately a hypothesis,
            // not an asserted button purpose or authorization to interact.
            JSONObject hypothesis=observed(root,"possible-symbol-label:"+i+":"+j,"image_symbol_label_hypothesis",new JSONArray().put(symbol).put(line));
            hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
        }
    }
    static String layoutSummary(ControlVisualLayoutModel.Result layout){return layoutSummary(layout,null);}
    static String layoutSummary(ControlVisualLayoutModel.Result layout,ControlVisualTextLines.Result recognition){
        if(layout==null)return "";
        StringBuilder text=new StringBuilder("Local visual layout hypotheses (not established scene truth):");
        for(var c:layout.candidates())text.append("\n• ").append(c.label().replace('_',' ')).append(" · sample bounds (").append(c.bounds().left()).append(',').append(c.bounds().top()).append(")–(").append(c.bounds().right()).append(',').append(c.bounds().bottom()).append(')');
        for(var chart:layout.charts())text.append("\n• Candidate ").append(chart.proposedKind().replace('_',' ')).append(": ").append(chart.relativeGeometry().replace('_',' ')).append(" in sampled coordinates; chart values and axis scales are not established.");
        for(var change:ControlVisualChartAnalysis.orderChanges(layout.charts()))text.append("\n• Two candidate traces change relative vertical order between sampled x=").append(change.left()).append(" and ").append(change.right()).append("; series labels and numeric values remain unresolved.");
        for(var diagram:layout.diagrams()){
            text.append("\n• Diagram candidate: ").append(diagram.nodes().size()).append(" outline nodes and ").append(diagram.edges().size()).append(" visible connector candidates; ").append(diagram.edges().stream().mapToInt(edge->edge.arrowheads().size()).sum()).append(" arrowhead candidates; logical dependency is not established.");
            var paths=ControlVisualDiagramPaths.inspect(diagram);var labels=uniqueNodeLabels(diagram,recognition);
            if(!paths.paths().isEmpty()){
                text.append("\n  Candidate multi-step flow (shortest visible source-to-end paths): ").append(paths.paths().size());
                var shown=new java.util.ArrayList<>(paths.paths());shown.sort(java.util.Comparator.comparingInt((ControlVisualDiagramPaths.Path p)->p.nodes().size()).reversed());
                // Presentation shortlist only. All admitted path witnesses
                // remain in the native source-provenance rules.
                for(int at=0;at<Math.min(3,shown.size());at++){var path=shown.get(at);
                    text.append("\n  ");for(int i=0;i<path.nodes().size();i++){if(i>0)text.append(" → ");int node=path.nodes().get(i);var label=labels.get(node);text.append(label==null?"node "+node:label.tentative());}
                }
            }
            if(paths.cyclePresent())text.append("\n  Visible arrows also suggest a directed cycle; logical feedback is not established.");
            if(!paths.resourceAdmitted())text.append("\n  Some candidate paths remain unassessed within current phone resources.");
        }
        return text.toString();
    }
    private static boolean contains(ControlVisualLayoutModel.Box b,int l,int t,int r,int bottom){return l>=b.left()&&t>=b.top()&&r<=b.right()&&bottom<=b.bottom();}
    private static java.util.Map<Integer,ControlVisualTextLines.Line> uniqueNodeLabels(ControlVisualDiagramAnalysis.Diagram diagram,ControlVisualTextLines.Result recognition){
        var labels=new java.util.HashMap<Integer,ControlVisualTextLines.Line>();if(recognition==null)return labels;
        int number=0;for(var node:diagram.nodes()){number++;var b=node.bounds();var candidates=new java.util.ArrayList<ControlVisualTextLines.Line>();
            for(var text:recognition.lines())if(contains(b,text.left(),text.top(),text.right(),text.bottom())&&text.admitted()>=2&&text.admitted()*2>=text.total())candidates.add(text);
            if(candidates.size()==1)labels.put(number,candidates.get(0));
        }return labels;
    }
    private static JSONObject atom(String predicate,Object... args)throws Exception{return new JSONObject().put("predicate",predicate).put("arguments",new JSONArray(java.util.Arrays.asList(args))).put("negative",false);}
    private static void flowRules(JSONArray rules,JSONArray facts,String root,String panel,ControlVisualDiagramAnalysis.Diagram diagram,java.util.Map<Integer,ControlVisualTextLines.Line> labels)throws Exception{
        var analysis=ControlVisualDiagramPaths.inspect(diagram);
        relation(facts,root,"image_diagram_flow_analysis_scope",panel,analysis.sources(),analysis.sinks(),analysis.paths().size(),analysis.cyclePresent(),analysis.resourceAdmitted());
        for(var path:analysis.paths()){
            JSONArray nodes=new JSONArray(),premises=new JSONArray(),labelNames=new JSONArray(),labelPremises=new JSONArray();String previous=null;boolean whollyLabeled=true;
            for(int ordinal:path.nodes()){String id=panel+":diagram-node:"+ordinal;nodes.put(id);if(previous!=null)premises.put(atom("image_diagram_directed_connector_hypothesis",previous,id));previous=id;
                var label=labels.get(ordinal);if(label==null){whollyLabeled=false;}else{labelNames.put(label.tentative());labelPremises.put(atom("image_diagram_node_label_hypothesis",id,label.tentative(),label.admitted(),label.total()));}
            }
            JSONObject conclusion=atom("image_diagram_flow_path_hypothesis",nodes.getString(0),nodes.getString(nodes.length()-1),nodes);
            String key=sha(conclusion.toString());rules.put(new JSONObject().put("id",root+":diagram-flow-path:"+key).put("premises",premises).put("conclusion",conclusion).put("epistemic","hypothesis").put("sources",new JSONArray().put(root)));
            if(whollyLabeled){JSONArray allPremises=new JSONArray(premises.toString());for(int i=0;i<labelPremises.length();i++)allPremises.put(labelPremises.get(i));
                var labeled=atom("image_diagram_labeled_flow_path_hypothesis",nodes,labelNames);
                rules.put(new JSONObject().put("id",root+":diagram-labeled-flow-path:"+sha(labeled.toString())).put("premises",allPremises).put("conclusion",labeled).put("epistemic","hypothesis").put("sources",new JSONArray().put(root)));}
        }
    }
    private static void layoutEvidence(JSONArray facts,JSONArray rules,String root,int width,int height,ControlVisualLayoutModel.Result layout,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons)throws Exception{
        if(layout==null)return;
        if(!layout.revision().matches("[a-f0-9]{64}"))throw new IllegalArgumentException("invalid_visual_layout_revision");
        relation(facts,root,"image_layout_model_revision",root,layout.revision());
        relation(facts,root,"image_layout_proposal_profile",root,layout.proposalProfile());
        relation(facts,root,"image_layout_original_synthetic_evaluation",root,layout.fit(),layout.calibration(),layout.held(),layout.heldAdmitted(),layout.heldCorrect(),layout.heldWrong());
        int ordinal=0;for(var candidate:layout.candidates()){
            var b=candidate.bounds();if(b.left()<0||b.top()<0||b.right()>width||b.bottom()>height||b.left()>=b.right()||b.top()>=b.bottom())throw new IllegalArgumentException("invalid_visual_layout_candidate_bounds");
            String entity=root+":visual-layout:"+(++ordinal);
            relation(facts,root,"image_layout_candidate",root,entity);
            relation(facts,root,"image_layout_candidate_bounds",entity,b.left(),b.top(),b.right(),b.bottom());
            relation(facts,root,"image_layout_candidate_evidence_kind",entity,candidate.evidenceKind());
            if("learned-source-trained-classifier".equals(candidate.evidenceKind()))relation(facts,root,"image_layout_candidate_network_score",entity,candidate.confidence(),candidate.margin());
            JSONObject hypothesis=observed(root,"layout-category-hypothesis:"+ordinal,"image_layout_category_hypothesis",new JSONArray().put(entity).put(candidate.label()));
            hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
            if(recognition!=null){int i=0;for(var text:recognition.lines()){i++;if(contains(b,text.left(),text.top(),text.right(),text.bottom()))relation(facts,root,"image_layout_contains_candidate_bounds",entity,root+":ocr-line:"+i);}}
            if(icons!=null){int i=0;for(var symbol:icons.icons()){i++;if(contains(b,symbol.left(),symbol.top(),symbol.right(),symbol.bottom()))relation(facts,root,"image_layout_contains_candidate_bounds",entity,root+":visual-symbol:"+i);}}
        }
        int seriesOrdinal=0;
        for(var chart:layout.charts()){
            seriesOrdinal++;
            if(chart.panelIndex()<1||chart.panelIndex()>layout.candidates().size())throw new IllegalArgumentException("invalid_visual_chart_panel");
            String panel=root+":visual-layout:"+chart.panelIndex(),entity=panel+":chart-series:"+seriesOrdinal;JSONArray marks=new JSONArray(),trace=new JSONArray();
            relation(facts,root,"image_chart_series_candidate",panel,entity);
            for(var m:chart.marks())marks.put(new JSONArray().put(m.first()).put(m.left()).put(m.top()).put(m.right()).put(m.bottom()).put(m.pixels()));
            for(var t:chart.trace())trace.put(new JSONArray().put(t.left()).put(t.right()).put(t.sampleY()).put(t.pixels()));
            relation(facts,root,"image_chart_candidate_sample_geometry",entity,marks,trace);
            JSONObject hypothesis=observed(root,"chart-relative-geometry:"+chart.panelIndex()+":"+seriesOrdinal,"image_chart_relative_pattern_hypothesis",new JSONArray().put(entity).put(chart.proposedKind()).put(chart.relativeGeometry()));
            hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
        }
        for(var change:ControlVisualChartAnalysis.orderChanges(layout.charts())){
            String panel=root+":visual-layout:"+change.panelIndex(),first=panel+":chart-series:"+change.firstSeries(),second=panel+":chart-series:"+change.secondSeries();
            relation(facts,root,"image_chart_relative_order_sample_support",first,second,change.left(),change.right(),change.earlierDifference(),change.laterDifference());
            JSONObject hypothesis=observed(root,"chart-order-change:"+change.panelIndex()+":"+change.firstSeries()+":"+change.secondSeries()+":"+change.left(),"image_chart_relative_order_change_hypothesis",new JSONArray().put(panel).put(first).put(second).put(change.left()).put(change.right()));
            hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
        }
        if(recognition!=null)for(var region:recognition.interiorRegions())relation(facts,root,"image_ocr_diagram_interior_region",root+":visual-layout:"+region.panelIndex()+":diagram-node:"+region.nodeIndex(),region.left(),region.top(),region.right(),region.bottom(),region.lineCandidates(),region.resourceAdmitted());
        for(var diagram:layout.diagrams()){
            if(diagram.panelIndex()<1||diagram.panelIndex()>layout.candidates().size())throw new IllegalArgumentException("invalid_visual_diagram_panel");
            String panel=root+":visual-layout:"+diagram.panelIndex();int number=0;
            relation(facts,root,"image_diagram_routing_admission",panel,diagram.routingResourceAdmitted(),diagram.unresolvedConnectorComponents());
            var labels=new java.util.HashMap<Integer,ControlVisualTextLines.Line>();
            for(var node:diagram.nodes()){
                String id=panel+":diagram-node:"+(++number);var b=node.bounds();
                relation(facts,root,"image_diagram_outline_candidate",panel,id);
                relation(facts,root,"image_diagram_outline_sample_geometry",id,node.first(),b.left(),b.top(),b.right(),b.bottom(),node.pixels());
                if(recognition!=null){int line=0;var candidates=new java.util.ArrayList<ControlVisualTextLines.Line>();for(var text:recognition.lines()){line++;
                    if(contains(b,text.left(),text.top(),text.right(),text.bottom())){relation(facts,root,"image_diagram_outline_contains_ocr_line",id,root+":ocr-line:"+line);
                        if(text.admitted()>=2&&text.admitted()*2>=text.total())candidates.add(text);}}
                    if(candidates.size()==1){var label=candidates.get(0);labels.put(number,label);
                        JSONObject labelFact=observed(root,"diagram-label:"+diagram.panelIndex()+":"+number,"image_diagram_node_label_hypothesis",new JSONArray().put(id).put(label.tentative()).put(label.admitted()).put(label.total()));labelFact.put("epistemic","hypothesis");facts.put(labelFact);}}

            }
            for(var edge:diagram.edges()){
                if(edge.firstNode()<1||edge.secondNode()<=edge.firstNode()||edge.secondNode()>number)throw new IllegalArgumentException("invalid_diagram_outline_connection");
                String a=panel+":diagram-node:"+edge.firstNode(),b=panel+":diagram-node:"+edge.secondNode();
                relation(facts,root,"image_diagram_connector_sample_support",a,b,edge.sampleX1(),edge.sampleY1(),edge.sampleX2(),edge.sampleY2(),edge.supportedSamples(),edge.totalSamples(),edge.colorBin());
                if(!edge.rasterPath().isEmpty())relation(facts,root,"image_diagram_routed_connector_pixels",a,b,edge.colorBin(),new JSONArray(edge.rasterPath()));
                JSONObject hypothesis=observed(root,"diagram-connector:"+diagram.panelIndex()+":"+edge.firstNode()+":"+edge.secondNode(),"image_diagram_undirected_connection_hypothesis",new JSONArray().put(a).put(b));
                hypothesis.put("epistemic","hypothesis");facts.put(hypothesis);
                var labelA=labels.get(edge.firstNode());var labelB=labels.get(edge.secondNode());
                if(labelA!=null&&labelB!=null){JSONObject pair=observed(root,"diagram-label-pair:"+diagram.panelIndex()+":"+edge.firstNode()+":"+edge.secondNode(),"image_diagram_labeled_connection_hypothesis",new JSONArray().put(a).put(labelA.tentative()).put(b).put(labelB.tentative()));pair.put("epistemic","hypothesis");facts.put(pair);}
                for(var arrow:edge.arrowheads()){
                    if(arrow.towardNode()!=edge.firstNode()&&arrow.towardNode()!=edge.secondNode())throw new IllegalArgumentException("invalid_diagram_arrowhead_endpoint");
                    String from=arrow.towardNode()==edge.firstNode()?b:a,toward=arrow.towardNode()==edge.firstNode()?a:b;
                    relation(facts,root,"image_diagram_arrowhead_sample_support",from,toward,arrow.tipX(),arrow.tipY(),arrow.backwardLength(),arrow.wingOffset(),arrow.firstWingSupport(),arrow.secondWingSupport(),arrow.wingSamples());
                    JSONObject direction=observed(root,"diagram-direction:"+diagram.panelIndex()+":"+edge.firstNode()+":"+edge.secondNode()+":"+arrow.towardNode(),"image_diagram_directed_connector_hypothesis",new JSONArray().put(from).put(toward));
                    direction.put("epistemic","hypothesis");facts.put(direction);
                    if(labelA!=null&&labelB!=null){var fromLabel=arrow.towardNode()==edge.firstNode()?labelB:labelA;var toLabel=arrow.towardNode()==edge.firstNode()?labelA:labelB;
                        JSONObject labeled=observed(root,"diagram-direction-label:"+diagram.panelIndex()+":"+edge.firstNode()+":"+edge.secondNode()+":"+arrow.towardNode(),"image_diagram_labeled_direction_hypothesis",new JSONArray().put(from).put(fromLabel.tentative()).put(toward).put(toLabel.tentative()));labeled.put("epistemic","hypothesis");facts.put(labeled);}

                }
            }
            flowRules(rules,facts,root,panel,diagram,labels);
        }
    }
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons)throws Exception{
        return source(pin,originalWidth,originalHeight,width,height,measured,recognition,icons,null);
    }
    static JSONObject source(String pin,int originalWidth,int originalHeight,int width,int height,
                             ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons,ControlVisualLayoutModel.Result layout)throws Exception{
        return sourceAt("reviewed-image:"+pin,pin,originalWidth,originalHeight,width,height,measured,recognition,icons,layout);
    }
    static JSONObject pdfPageSource(String document,int page,String pin,int width,int height,ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition)throws Exception{
        if(document==null||!document.matches("[a-f0-9]{64}")||page<1||!pin.matches("[a-f0-9]{64}"))throw new SecurityException("Original PDF page identity");
        return sourceAt("reviewed-pdf-page-image:"+sha(document+"\n"+page+"\n"+pin),pin,width,height,width,height,measured,recognition,null,null);
    }
    private static JSONObject sourceAt(String root,String pin,int originalWidth,int originalHeight,int width,int height,
                                       ControlImageMeasurements.Result measured,ControlVisualTextLines.Result recognition,ControlVisualIconRecognition.Result icons,ControlVisualLayoutModel.Result layout)throws Exception{
        if(measured==null||width<1||height<1||width>originalWidth||height>originalHeight)throw new IllegalArgumentException("invalid_measured_frame");
        String body=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),pin)+"\n"+measured.answer();
        JSONArray rules=new JSONArray();JSONArray facts=new JSONArray().put(observed(root,"width","width",new JSONArray().put(root).put(originalWidth)))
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
                if(!line.glyphLattice().isEmpty()&&line.glyphLattice().size()==line.total()&&line.admitted()<line.total()){
                    JSONArray lattice=new JSONArray();
                    for(var glyph:line.glyphLattice()){
                        if(glyph.left()<line.left()||glyph.top()<line.top()||glyph.right()>line.right()||glyph.bottom()>line.bottom())throw new IllegalArgumentException("invalid_ocr_glyph_lattice_extent");
                        JSONArray alternatives=new JSONArray();for(var candidate:glyph.alternatives())if(!candidate.label().isBlank()&&Double.isFinite(candidate.distance()))alternatives.put(new JSONObject().put("label",candidate.label()).put("distance",candidate.distance()).put("globallyAdmitted",candidate.admitted()));
                        lattice.put(new JSONObject().put("bounds",new JSONArray().put(glyph.left()).put(glyph.top()).put(glyph.right()).put(glyph.bottom())).put("spaceBefore",glyph.spaceBefore()).put("admitted",glyph.admitted()).put("alternatives",alternatives));
                    }
                    relation(facts,root,"local_ocr_candidate_glyph_lattice",entity,lattice);
                }

                if(!line.recognitionContext().isEmpty()){
                    if(!line.contextualModelRevision().matches("[a-f0-9]{64}")||line.contextualEvaluationExamples()<1||line.contextualEvaluationWrong()<0||line.contextualEvaluationWrong()>line.contextualEvaluationExamples())throw new IllegalArgumentException("invalid_contextual_ocr_receipt");
                    relation(facts,root,"local_ocr_contextual_reading",entity,line.recognitionContext(),line.contextualModelRevision(),line.contextualEvaluationExamples(),line.contextualEvaluationWrong());
                }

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
        visualLayout(facts,root,width,height,recognition,icons);
        if(layout!=null){body+="\n"+layoutSummary(layout,recognition);layoutEvidence(facts,rules,root,width,height,layout,recognition,icons);}
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",pin)
            .put("sourceSha256",sha(body)).put("kind","local-image-measurement").put("text",body).put("facts",facts).put("rules",rules);
    }
}
