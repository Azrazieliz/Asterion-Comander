package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;

/** Original project document claims through actual native acquisition,
 * ordinary retained conversation, exact scope and record revocation. */
public final class ControlProjectKnowledgeJniTest{
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        var field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);return(ControlCognitiveTasks)field.get(runtime);
    }
    private static ControlNativeCognition cognition(ControlCognitionRuntime runtime)throws Exception{
        var field=ControlCognitionRuntime.class.getDeclaredField("nativeCognition");field.setAccessible(true);return(ControlNativeCognition)field.get(runtime);
    }
    private static JSONObject terminal(ControlCognitiveTasks work,String id)throws Exception{
        long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(90);
        while(System.nanoTime()<until){
            JSONObject task=work.task(id);String status=task.optString("status");
            if("completed".equals(status)||"failed".equals(status)||("blocked".equals(status)&&task.has("result")))return task;
            Thread.sleep(10);
        }
        throw new AssertionError("Native document task did not settle");
    }
    private static JSONObject question(ControlCognitionRuntime runtime,String project,String conversation)throws Exception{
        return runtime.converse(new JSONObject().put("objectiveId","knowledge-test:"+java.util.UUID.randomUUID())
            .put("conversation_id",conversation).put("project",project).put("language","en")
            .put("text","What does Nexus read?"),()->false);
    }
    private static int claims(JSONObject result,String root)throws Exception{
        JSONArray facts=result.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");int count=0;
        for(int i=0;i<facts.length();i++){
            JSONObject fact=facts.getJSONObject(i);JSONArray sources=fact.getJSONArray("sources");
            for(int j=0;j<sources.length();j++)if(root.equals(sources.getString(j))){
                check("hypothesis".equals(fact.opt("epistemic")),"Project source claim was promoted to observed truth");count++;break;
            }
        }
        return count;
    }
    private static void verifyVisualRecognition(ControlCognitionRuntime runtime,String project)throws Exception{
        // Exact first original held Open Images object-pair annotation, not
        // a synthetic relation or a pretrained vision answer.
        JSONObject relation=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.relationships").put("requestId","original-visual-relationship-lookup")
            .put("subject","Coffee cup").put("object","Coffee (drink)").put("subjectBox",new JSONArray().put(.425).put(0).put(.6625).put(.24375))
            .put("objectBox",new JSONArray().put(.478125).put(.0125).put(.603125).put(.04375)).put("grant",new JSONObject().put("memoryBytes",32L<<20)));
        check("ranked".equals(relation.opt("state"))&&relation.getInt("heldCorrectCandidate")==602&&relation.getInt("heldCorrectBaseline")==579&&relation.getInt("heldTotal")==656&&!relation.getBoolean("relationshipExistsEstablished"),"Actual original source visual relation model or uncertainty boundary unavailable");
        check("contain".equals(relation.getJSONArray("relationCandidates").getJSONObject(0).opt("relation"))&&relation.getBoolean("conditionalOnObjectCandidatesAndRelationshipExistence")&&!relation.getBoolean("externalModel"),"Actual held original geometric relation did not produce source-accountable native candidate");

        // The text candidates originate from actual supervised raster
        // recognition of an unseen rendered line, not supplied OCR strings.
        var textFixture=ControlVisualTextLinesTest.fixture();
        String textPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(textFixture.pixels()));
        var textMeasured=ControlImageMeasurements.inspect("read selected image text",textFixture.width(),textFixture.height(),textFixture.width(),textFixture.height(),textFixture.pixels(),()->false);
        JSONObject textImage=ControlImageEvidence.source(textPin,textFixture.width(),textFixture.height(),textFixture.width(),textFixture.height(),textMeasured,textFixture.result());
        int originalEdges=0,packedEdges=0;
        for(var observation:textMeasured.observations())if(java.util.Set.of("sample_region_strictly_left_of","sample_region_strictly_above","sample_region_bounds_enclose","sample_region_boundary_adjacency").contains(observation.predicate()))originalEdges++;
        JSONArray packedFacts=textImage.getJSONArray("facts");for(int i=0;i<packedFacts.length();i++){JSONObject atom=packedFacts.getJSONObject(i).getJSONObject("atom");if("image_region_relation_graph".equals(atom.opt("predicate"))){JSONObject graph=atom.getJSONArray("arguments").getJSONObject(1);java.util.Iterator<String> keys=graph.keys();while(keys.hasNext())packedEdges+=graph.getJSONArray(keys.next()).length();}}
        check(originalEdges>0&&packedEdges==originalEdges&&packedFacts.length()<textMeasured.observations().size(),"Dense exact measured pairs were lost or expanded redundantly");
        JSONObject textRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId","reviewed-image-ocr").put("requestId","reviewed-image-ocr").put("conversation_id","reviewed-image-ocr").put("text","What text is in this image?");
        JSONObject textVisual=runtime.converseReviewedEvidence(textRequest,null,new JSONArray().put(textImage),()->true,false,()->false);
        check(textVisual.getJSONObject("reviewedEvidence").getInt("sourcesIntegrated")==1&&!textVisual.getBoolean("externalEffectsAuthorized"),"Actual learned visual recognition did not reach native reviewed evidence");
        JSONArray textFacts=textVisual.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");boolean candidateText=false,hypothesisText=false,pinModel=false;
        for(int i=0;i<textFacts.length();i++){JSONObject row=textFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray arguments=atom.getJSONArray("arguments");if(!row.getJSONArray("sources").toString().contains(textImage.getString("sourceRoot")))continue;
            if("local_ocr_tentative_text".equals(atom.opt("predicate"))&&"observed".equals(row.opt("epistemic"))&&"NEXUS READY".equals(arguments.optString(1)))candidateText=true;
            if("image_text_hypothesis".equals(atom.opt("predicate"))&&"hypothesis".equals(row.opt("epistemic"))&&"NEXUS READY".equals(arguments.optString(1)))hypothesisText=true;
            if("local_ocr_model_revision".equals(atom.opt("predicate"))&&textFixture.result().modelRevision().equals(arguments.optString(1)))pinModel=true;
        }
        check(candidateText&&hypothesisText&&pinModel,"Actual visual candidate lost its uncertainty, model identity or shared source provenance");
        JSONObject visualAnalysis=textVisual.getJSONObject("reviewedEvidence").optJSONObject("visualTextSemanticAnalysis");
        check(visualAnalysis!=null&&visualAnalysis.getInt("processed")==visualAnalysis.getInt("total")&&visualAnalysis.getInt("processed")>0&&!visualAnalysis.getBoolean("recognitionTruthEstablished"),"Native learned semantic analysis did not process actual recognized source text");
        boolean interpreted=false,conditional=true;
        for(int i=0;i<textFacts.length();i++){JSONObject f=textFacts.getJSONObject(i),atom=f.getJSONObject("atom");String predicate=atom.optString("predicate");
            if(predicate.equals("image_text_analysis_revision"))interpreted=true;
            if(java.util.Set.of("image_text_concept_hypothesis","image_text_relation_hypothesis","image_text_meaning_hypothesis").contains(predicate)&&!f.optString("epistemic").equals("hypothesis"))conditional=false;
        }
        check(interpreted&&conditional,"The native language model failed to interpret actual OCR or promoted it into world truth");

        var panelFixture=ControlVisualTextLinesTest.mixedPanels();
        String panelPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(panelFixture.pixels()));
        var panelMeasured=ControlImageMeasurements.inspect("read selected image layout",panelFixture.width(),panelFixture.height(),panelFixture.width(),panelFixture.height(),panelFixture.pixels(),()->false);
        JSONObject panelImage=ControlImageEvidence.source(panelPin,panelFixture.width(),panelFixture.height(),panelFixture.width(),panelFixture.height(),panelMeasured,panelFixture.result());
        JSONArray layout=panelImage.getJSONArray("facts");java.util.Map<String,String> ownership=new java.util.HashMap<>();
        java.util.Set<String> samePanelOrder=new java.util.HashSet<>();
        for(int i=0;i<layout.length();i++){JSONObject fact=layout.getJSONObject(i),atom=fact.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments");
            if(atom.optString("predicate").equals("visual_panel_contains_candidate_bounds"))ownership.put(args.getString(1),args.getString(0));
            if(atom.optString("predicate").equals("visual_next_aligned_text_below"))samePanelOrder.add(args.getString(0)+"|"+args.getString(1));
        }
        check(ownership.size()>=2&&new java.util.HashSet<>(ownership.values()).size()==2,"Actual independently recognized lines lost original raster panel grounding");
        boolean validSequence=true;for(String order:samePanelOrder){String[] ids=order.split("\\|");if(!java.util.Objects.equals(ownership.get(ids[0]),ownership.get(ids[1])))validSequence=false;}
        check(validSequence,"Reading order crossed an original raster panel boundary");
        var scene=javax.imageio.ImageIO.read(java.nio.file.Path.of("tests/native_control/fixtures/control-layout-composite.png").toFile());
        int sw=scene.getWidth(),sh=scene.getHeight();byte[] pixels=new byte[sw*sh*3];
        for(int y=0;y<sh;y++)for(int x=0;x<sw;x++){int value=scene.getRGB(x,y),at=(y*sw+x)*3;pixels[at]=(byte)(value>>>16);pixels[at+1]=(byte)(value>>>8);pixels[at+2]=(byte)value;}
        var layoutModel=ControlVisualLayoutModel.load(java.nio.file.Files.newInputStream(java.nio.file.Path.of("android/app/src/main/assets/models/control-layout-model.json.gz")),128L<<20,()->false);
        var complexMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",sw,sh,sw,sh,pixels,()->false);
        var complex=layoutModel.inspect(sw,sh,pixels,complexMeasured,null,()->false);
        check(complex.candidates().size()==4&&"observed-raster-panel-partition".equals(complex.proposalProfile())&&complex.inspected()==4,"Actual complex scene partition or original-trained detection failed: "+complex);
        String[] classes={"table","line_chart","flow_diagram","form"};for(int i=0;i<classes.length;i++){String expected=classes[i];var box=new ControlVisualLayoutModel.Box(i%2*240,i/2*160,i%2*240+240,i/2*160+160);
            check(complex.candidates().stream().anyMatch(c->c.label().equals(expected)&&c.bounds().intersection(box)*2>=box.area()),"Independent rendered scene omitted or mislocalized "+expected);}
        check(complex.charts().size()==1,"Actual chart structure was not recovered from the learned layout candidate");
        var chart=complex.charts().get(0);int seriesPixel=chart.marks().get(0).first()*3;
        check("line_chart".equals(complex.candidates().get(chart.panelIndex()-1).label())&&chart.trace().size()==5&&
            "visible_color_series_trace".equals(chart.proposedKind())&&"mixed_visible_heights".equals(chart.relativeGeometry())&&
            ((pixels[seriesPixel]&255)>>4)==8&&((pixels[seriesPixel+1]&255)>>4)==7&&((pixels[seriesPixel+2]&255)>>4)==6,
            "The exact original chart series was not separated from axes/grid lines: "+chart);
        check(complex.diagrams().size()==1,"Original flow diagram did not produce source-measured connectivity candidates");
        var diagram=complex.diagrams().get(0);check(diagram.nodes().size()==6&&diagram.edges().size()==5,"Outline nodes and exact connecting strokes were not recovered: "+diagram);
        for(int i=0;i<diagram.edges().size();i++){var edge=diagram.edges().get(i);check(edge.firstNode()==i+1&&edge.secondNode()==i+2&&edge.supportedSamples()*5>=edge.totalSamples()*4,"Recovered graph contains unsupported shortcut: "+edge);}
        var removed=diagram.edges().get(2);byte[] altered=pixels.clone();int cx=(removed.sampleX1()+removed.sampleX2())/2,cy=(removed.sampleY1()+removed.sampleY2())/2;
        int background=(complex.candidates().get(diagram.panelIndex()-1).bounds().top()+4)*sw+complex.candidates().get(diagram.panelIndex()-1).bounds().left()+4;
        for(int y=cy-6;y<=cy+6;y++)for(int x=cx-7;x<=cx+7;x++)System.arraycopy(pixels,background*3,altered,(y*sw+x)*3,3);
        var alteredMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",sw,sh,sw,sh,altered,()->false);
        var alteredGraph=ControlVisualDiagramAnalysis.inspect(sw,sh,altered,alteredMeasured,complex.candidates(),()->false);
        check(alteredGraph.size()==1&&alteredGraph.get(0).edges().stream().noneMatch(e->e.firstNode()==3&&e.secondNode()==4)&&alteredGraph.get(0).edges().size()==4,"Broken raster connector was still treated as diagram connectivity");
        String complexPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(pixels));
        JSONObject complexImage=ControlImageEvidence.source(complexPin,sw,sh,sw,sh,complexMeasured,null,null,complex);
        JSONObject complexRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId","reviewed-complex-layout").put("requestId","reviewed-complex-layout").put("conversation_id","reviewed-complex-layout").put("text","What types of visual content are in this image?");
        JSONObject result=runtime.converseReviewedEvidence(complexRequest,null,new JSONArray().put(complexImage),()->true,false,()->false);
        JSONArray resultFacts=result.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");java.util.Set<String> categories=new java.util.HashSet<>();
        for(int i=0;i<resultFacts.length();i++){JSONObject f=resultFacts.getJSONObject(i),atom=f.getJSONObject("atom");if("image_layout_category_hypothesis".equals(atom.opt("predicate"))){
            check("hypothesis".equals(f.opt("epistemic"))&&f.getJSONArray("sources").getString(0).equals(complexImage.getString("sourceRoot")),"Inferred layout class escaped its source and uncertainty");
            categories.add(atom.getJSONArray("arguments").getString(1));
        }}
        check(categories.equals(java.util.Set.of(classes))&&!result.getBoolean("externalEffectsAuthorized"),"Complex visual candidate meaning did not enter the actual native reasoning context");
        boolean chartPattern=false;
        for(int i=0;i<resultFacts.length();i++){JSONObject f=resultFacts.getJSONObject(i),atom=f.getJSONObject("atom");if("image_chart_relative_pattern_hypothesis".equals(atom.opt("predicate"))){chartPattern="hypothesis".equals(f.opt("epistemic"))&&"mixed_visible_heights".equals(atom.getJSONArray("arguments").getString(2));}}
        check(chartPattern,"Actual chart geometry was not retained as a scoped semantic hypothesis");
        // Add two visibly distinct opposing traces to the complete chart
        // panel of the actual raster. No expected series metadata is given
        // to the learned layout model or native semantic source path.
        var multiImage=new java.awt.image.BufferedImage(sw,sh,java.awt.image.BufferedImage.TYPE_INT_RGB);
        var traceGraphics=multiImage.createGraphics();traceGraphics.drawImage(scene,0,0,null);
        var plot=complex.candidates().get(chart.panelIndex()-1).bounds();
        int x0=plot.left()+plot.width()/10,x1=plot.right()-plot.width()/10,y0=plot.top()+plot.height()/7,y1=plot.bottom()-plot.height()/7;
        traceGraphics.setStroke(new java.awt.BasicStroke(3f));traceGraphics.setColor(new java.awt.Color(25,75,220));traceGraphics.drawLine(x0,y0,x1,y1);
        traceGraphics.setColor(new java.awt.Color(220,35,45));traceGraphics.drawLine(x0,y1,x1,y0);traceGraphics.dispose();
        byte[] multiPixels=new byte[sw*sh*3];for(int y=0;y<sh;y++)for(int x=0;x<sw;x++){int value=multiImage.getRGB(x,y),at=(y*sw+x)*3;multiPixels[at]=(byte)(value>>>16);multiPixels[at+1]=(byte)(value>>>8);multiPixels[at+2]=(byte)value;}
        var multiMeasured=ControlImageMeasurements.inspect("Analyze this visual layout and compare the traces",sw,sh,sw,sh,multiPixels,()->false);
        var multi=layoutModel.inspect(sw,sh,multiPixels,multiMeasured,null,()->false);
        var changes=ControlVisualChartAnalysis.orderChanges(multi.charts());
        var pairs=new java.util.HashSet<Integer>();for(var ch:multi.charts()){if(ch.trace().isEmpty())continue;int i=ch.marks().get(0).first()*3;int bin=((multiPixels[i]&255)>>4)<<8|((multiPixels[i+1]&255)>>4)<<4|((multiPixels[i+2]&255)>>4);pairs.add(bin);}
        check(pairs.contains(0x14d)&&pairs.contains(0xd22)&&!changes.isEmpty(),"Complex visual traces did not remain distinct through actual learned chart layout and geometry: "+multi.charts());
        String multiPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(multiPixels));
        JSONObject multiSource=ControlImageEvidence.source(multiPin,sw,sh,sw,sh,multiMeasured,null,null,multi);
        JSONObject multiRequest=new JSONObject(complexRequest.toString()).put("objectiveId","reviewed-multiseries-chart").put("requestId","reviewed-multiseries-chart").put("conversation_id","reviewed-multiseries-chart").put("text","How do the chart traces relate?");
        JSONObject multiAnswer=runtime.converseReviewedEvidence(multiRequest,null,new JSONArray().put(multiSource),()->true,false,()->false);
        JSONArray multiFacts=multiAnswer.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");boolean compared=false;
        for(int i=0;i<multiFacts.length();i++){JSONObject f=multiFacts.getJSONObject(i),atom=f.getJSONObject("atom");if("image_chart_relative_order_change_hypothesis".equals(atom.opt("predicate")))compared|="hypothesis".equals(f.opt("epistemic"))&&multiSource.getString("sourceRoot").equals(f.getJSONArray("sources").getString(0));}
        check(compared,"Relative trace order change was not retained as a native source-grounded visual meaning hypothesis");

        int diagramLinks=0;for(int i=0;i<resultFacts.length();i++){JSONObject fact=resultFacts.getJSONObject(i),atom=fact.getJSONObject("atom");if("image_diagram_undirected_connection_hypothesis".equals(atom.opt("predicate"))){
            check("hypothesis".equals(fact.opt("epistemic"))&&complexImage.getString("sourceRoot").equals(fact.getJSONArray("sources").getString(0)),"Diagram connection escaped original source or became an asserted direction");diagramLinks++;}}
        check(diagramLinks==5,"Measured diagram connection hypotheses did not reach actual native semantic reasoning");
        check(diagram.edges().stream().allMatch(e->e.arrowheads().isEmpty()),"Undirected original strokes were assigned fictional arrow directions");
        var arrowEdge=diagram.edges().get(0);double length=Math.hypot(arrowEdge.sampleX2()-arrowEdge.sampleX1(),arrowEdge.sampleY2()-arrowEdge.sampleY1());
        double dx=(arrowEdge.sampleX2()-arrowEdge.sampleX1())/length,dy=(arrowEdge.sampleY2()-arrowEdge.sampleY1())/length;
        int tipX=(int)Math.round(arrowEdge.sampleX2()-2*dx),tipY=(int)Math.round(arrowEdge.sampleY2()-2*dy),strokeColor=arrowEdge.colorBin();byte[] directedPixels=pixels.clone();
        // Independent source variant: draw two real same-colored wings rather
        // than adding any label or desired direction to the recognizer input.
        for(int step=0;step<=11;step++)for(int side:new int[]{-1,1}){double spread=side*step*6.0/11;int x=(int)Math.round(tipX-step*dx-spread*dy),y=(int)Math.round(tipY-step*dy+spread*dx);
            for(int oy=-1;oy<=1;oy++)for(int ox=-1;ox<=1;ox++){int xx=x+ox,yy=y+oy;boolean outside=diagram.nodes().stream().noneMatch(n->xx>=n.bounds().left()&&xx<n.bounds().right()&&yy>=n.bounds().top()&&yy<n.bounds().bottom());if(outside&&xx>=0&&xx<sw&&yy>=0&&yy<sh){int at=(yy*sw+xx)*3;directedPixels[at]=(byte)((strokeColor>>8)*16+8);directedPixels[at+1]=(byte)(((strokeColor>>4)&15)*16+8);directedPixels[at+2]=(byte)((strokeColor&15)*16+8);}}
        }
        var directedMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",sw,sh,sw,sh,directedPixels,()->false);
        var directedLayout=layoutModel.inspect(sw,sh,directedPixels,directedMeasured,null,()->false);
        check(directedLayout.diagrams().size()==1,"Original visible arrow variant lost its diagram category");
        var directedGraph=directedLayout.diagrams().get(0);var changed=directedGraph.edges().stream().filter(e->e.firstNode()==arrowEdge.firstNode()&&e.secondNode()==arrowEdge.secondNode()).findFirst().orElseThrow();
        check(changed.arrowheads().size()==1&&changed.arrowheads().get(0).towardNode()==arrowEdge.secondNode(),"Visible arrowhead direction did not follow only the original added stroke pixels");
        String directedPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(directedPixels));
        JSONObject directedImage=ControlImageEvidence.source(directedPin,sw,sh,sw,sh,directedMeasured,null,null,directedLayout);
        JSONObject directedRequest=new JSONObject(complexRequest.toString()).put("objectiveId","reviewed-directed-connector").put("requestId","reviewed-directed-connector").put("conversation_id","reviewed-directed-connector").put("text","What direction does the connector show?");
        JSONObject directedResult=runtime.converseReviewedEvidence(directedRequest,null,new JSONArray().put(directedImage),()->true,false,()->false);
        JSONArray directedFacts=directedResult.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");int directedCount=0;
        for(int i=0;i<directedFacts.length();i++){JSONObject fact=directedFacts.getJSONObject(i),atom=fact.getJSONObject("atom");if("image_diagram_directed_connector_hypothesis".equals(atom.opt("predicate"))){directedCount++;
            check("hypothesis".equals(fact.opt("epistemic"))&&directedImage.getString("sourceRoot").equals(fact.getJSONArray("sources").getString(0))&&atom.getJSONArray("arguments").getString(0).endsWith(":diagram-node:1")&&atom.getJSONArray("arguments").getString(1).endsWith(":diagram-node:2"),"Raster direction was not carried as exact source-bound uncertain meaning");}}
        check(directedCount==1&&!directedResult.getBoolean("externalEffectsAuthorized"),"Native context did not preserve distinct direction evidence without inventing causal authority");
        // Add a second real arrowhead to the independent raster. The source
        // flow proof must link 1 to 3 through 2, without inventing a direct stroke.
        byte[] pathPixels=directedPixels.clone();var secondEdge=diagram.edges().get(1);
        double secondLength=Math.hypot(secondEdge.sampleX2()-secondEdge.sampleX1(),secondEdge.sampleY2()-secondEdge.sampleY1());
        double sx=(secondEdge.sampleX2()-secondEdge.sampleX1())/secondLength,sy=(secondEdge.sampleY2()-secondEdge.sampleY1())/secondLength;
        int tx=(int)Math.round(secondEdge.sampleX2()-2*sx),ty=(int)Math.round(secondEdge.sampleY2()-2*sy),sc=secondEdge.colorBin();
        for(int step=0;step<=11;step++)for(int side:new int[]{-1,1}){double spread=side*step*6.0/11;int x=(int)Math.round(tx-step*sx-spread*sy),y=(int)Math.round(ty-step*sy+spread*sx);
            for(int oy=-1;oy<=1;oy++)for(int ox=-1;ox<=1;ox++){int xx=x+ox,yy=y+oy;boolean outside=diagram.nodes().stream().noneMatch(n->xx>=n.bounds().left()&&xx<n.bounds().right()&&yy>=n.bounds().top()&&yy<n.bounds().bottom());if(outside&&xx>=0&&xx<sw&&yy>=0&&yy<sh){int at=(yy*sw+xx)*3;pathPixels[at]=(byte)((sc>>8)*16+8);pathPixels[at+1]=(byte)(((sc>>4)&15)*16+8);pathPixels[at+2]=(byte)((sc&15)*16+8);}}
        }
        var pathMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",sw,sh,sw,sh,pathPixels,()->false);
        var pathLayout=layoutModel.inspect(sw,sh,pathPixels,pathMeasured,null,()->false);
        check(pathLayout.diagrams().size()==1,"Actual two-arrow variant lost its diagram");
        var paths=ControlVisualDiagramPaths.inspect(pathLayout.diagrams().get(0));
        check(paths.resourceAdmitted()&&paths.paths().size()==1&&paths.paths().get(0).nodes().equals(java.util.List.of(1,2,3)),"Actual source arrow trace did not produce the two-hop visible flow");
        String pathPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(pathPixels));
        JSONObject pathImage=ControlImageEvidence.source(pathPin,sw,sh,sw,sh,pathMeasured,null,null,pathLayout);
        check(pathImage.getJSONArray("rules").length()==1&&pathImage.getJSONArray("rules").getJSONObject(0).getJSONArray("premises").length()==2,
            "Multi-step flow did not retain both actual directional evidence premises");
        JSONObject reasoning=new JSONObject().put("operation","cognition.semantic.reason").put("requestId","actual-visual-path-reason").put("facts",pathImage.getJSONArray("facts")).put("rules",pathImage.getJSONArray("rules")).put("workGrant",10000).put("memoryBytes",256L<<20);
        JSONObject reason=null;for(int z=0;z<100;z++){reason=NativeControlKernel.callAuthenticatedContinuation(reasoning);if(reason.getBoolean("complete"))break;reasoning.put("checkpoint",reason.getJSONObject("checkpoint"));}
        check(reason!=null&&reason.getBoolean("complete"),"Actual native diagram path proof did not complete");
        boolean pathProved=false;JSONArray beliefs=reason.getJSONObject("checkpoint").getJSONArray("beliefs");
        for(int i=0;i<beliefs.length();i++){JSONObject belief=beliefs.optJSONObject(i);if(belief==null)continue;JSONObject a=belief.getJSONObject("atom");if("image_diagram_flow_path_hypothesis".equals(a.opt("predicate"))){
            JSONArray args=a.getJSONArray("arguments");pathProved="hypothesis".equals(belief.opt("epistemic"))&&belief.getJSONArray("parents").length()==2&&args.getString(0).endsWith(":diagram-node:1")&&args.getString(1).endsWith(":diagram-node:3")&&args.getJSONArray(2).length()==3;}}
        check(pathProved,"Native proof did not retain both original directional hypotheses without claiming causal truth");
        JSONObject verify=new JSONObject().put("operation","cognition.semantic.verify").put("requestId","actual-visual-path-verification").put("facts",pathImage.getJSONArray("facts")).put("rules",pathImage.getJSONArray("rules")).put("beliefs",beliefs).put("workGrant",10000).put("memoryBytes",256L<<20);
        JSONObject checked=null;for(int z=0;z<100;z++){checked=NativeControlKernel.callAuthenticatedContinuation(verify);if(checked.getBoolean("complete"))break;verify.put("checkpoint",checked.getJSONObject("checkpoint"));verify.remove("facts");verify.remove("rules");verify.remove("beliefs");}
        check(checked!=null&&checked.getBoolean("verified"),"Independent native proof replay did not verify actual visible path");
        // Break only the second original stroke, leaving the first arrow
        // intact. The disconnected end must not be inferred reachable.
        byte[] brokenPath=pathPixels.clone();int bx=(secondEdge.sampleX1()+secondEdge.sampleX2())/2,by=(secondEdge.sampleY1()+secondEdge.sampleY2())/2;
        for(int y=by-6;y<=by+6;y++)for(int x=bx-7;x<=bx+7;x++)System.arraycopy(pixels,background*3,brokenPath,(y*sw+x)*3,3);
        var brokenMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",sw,sh,sw,sh,brokenPath,()->false);
        var brokenDiagrams=ControlVisualDiagramAnalysis.inspect(sw,sh,brokenPath,brokenMeasured,complex.candidates(),()->false);
        check(brokenDiagrams.size()==1&&ControlVisualDiagramPaths.inspect(brokenDiagrams.get(0)).paths().isEmpty(),"A disconnected raster stroke still produced a multi-step direction path");
        // Independent labeled workflow: OCR must read actual original node crops,
        // never supplied labels or a source-free interpretation of rectangles.
        int dw=640,dh=340;var img=new java.awt.image.BufferedImage(dw,dh,java.awt.image.BufferedImage.TYPE_INT_RGB);var graphics=img.createGraphics();
        graphics.setColor(java.awt.Color.WHITE);graphics.fillRect(0,0,dw,dh);graphics.setRenderingHint(java.awt.RenderingHints.KEY_TEXT_ANTIALIASING,java.awt.RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
        int[][] boxes={{24,34,205,94},{365,137,555,197},{24,242,205,302}};String[] labels={"SOURCE","NEXUS","CONTROL"};
        graphics.setColor(new java.awt.Color(190,43,59));graphics.setStroke(new java.awt.BasicStroke(3));for(int i=0;i<2;i++){int[] a=boxes[i],b=boxes[i+1];graphics.drawLine((a[0]+a[2])/2,(a[1]+a[3])/2,(b[0]+b[2])/2,(b[1]+b[3])/2);}
        for(int i=0;i<boxes.length;i++){int[] b=boxes[i];graphics.setColor(java.awt.Color.WHITE);graphics.fillRect(b[0],b[1],b[2]-b[0],b[3]-b[1]);graphics.setColor(new java.awt.Color(78,95,115));graphics.setStroke(new java.awt.BasicStroke(2));graphics.drawRect(b[0],b[1],b[2]-b[0],b[3]-b[1]);graphics.setColor(java.awt.Color.BLACK);graphics.setFont(new java.awt.Font("SansSerif",0,27));graphics.drawString(labels[i],b[0]+12,b[1]+38);}
        graphics.dispose();byte[] labeledPixels=new byte[dw*dh*3];for(int y=0;y<dh;y++)for(int x=0;x<dw;x++){int c=img.getRGB(x,y),at=(y*dw+x)*3;labeledPixels[at]=(byte)(c>>>16);labeledPixels[at+1]=(byte)(c>>>8);labeledPixels[at+2]=(byte)c;}
        var glyph=ControlVisualTextLinesTest.learnedModel();var global=ControlVisualTextLines.inspect(dw,dh,labeledPixels,ignored->glyph,()->false);
        var labeledMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",dw,dh,dw,dh,labeledPixels,()->false);
        var labeledLayout=layoutModel.inspect(dw,dh,labeledPixels,labeledMeasured,global,()->false);
        var local=ControlVisualTextLines.refineDiagramNodes(dw,dh,labeledPixels,labeledLayout,global,ignored->glyph,()->false);
        check(labeledLayout.diagrams().size()==1&&labeledLayout.diagrams().get(0).nodes().size()==3&&local.interiorRegions().size()==3,"Measured labeled diagram did not expose actual local source regions: candidates="+labeledLayout.candidates()+", diagrams="+labeledLayout.diagrams().stream().map(d->d.nodes().size()+"/"+d.edges().size()).toList()+", regions="+local.interiorRegions().size());
        for(String label:labels)check(local.lines().stream().anyMatch(l->label.equals(l.tentative())),"Original node crop did not recover label candidate "+label);
        String labeledPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(labeledPixels));
        JSONObject labeledImage=ControlImageEvidence.source(labeledPin,dw,dh,dw,dh,labeledMeasured,local,null,labeledLayout);
        JSONObject labelRequest=new JSONObject(complexRequest.toString()).put("objectiveId","reviewed-labeled-diagram").put("requestId","reviewed-labeled-diagram").put("conversation_id","reviewed-labeled-diagram").put("text","What nodes connect in this diagram?");
        JSONObject labelResult=runtime.converseReviewedEvidence(labelRequest,null,new JSONArray().put(labeledImage),()->true,false,()->false);
        JSONArray labelFacts=labelResult.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");java.util.Set<String> nodeLabels=new java.util.HashSet<>(),labelPairs=new java.util.HashSet<>();
        for(int i=0;i<labelFacts.length();i++){JSONObject fact=labelFacts.getJSONObject(i),atom=fact.getJSONObject("atom");String predicate=atom.optString("predicate");JSONArray args=atom.getJSONArray("arguments");
            if("image_diagram_node_label_hypothesis".equals(predicate)||"image_diagram_labeled_connection_hypothesis".equals(predicate)){
                check("hypothesis".equals(fact.opt("epistemic"))&&labeledImage.getString("sourceRoot").equals(fact.getJSONArray("sources").getString(0)),"Localized OCR label escaped its exact original frame or uncertainty");
                if("image_diagram_node_label_hypothesis".equals(predicate))nodeLabels.add(args.getString(1));else labelPairs.add(args.getString(1)+"|"+args.getString(3));}}
        check(nodeLabels.equals(java.util.Set.of(labels))&&labelPairs.equals(java.util.Set.of("SOURCE|NEXUS","NEXUS|CONTROL"))&&!labelResult.getBoolean("externalEffectsAuthorized"),"Actual original diagram connectivity and text were not jointly preserved in native source semantics: "+nodeLabels+" / "+labelPairs);


    }
    private static byte[] raster(java.awt.image.BufferedImage image){
        int w=image.getWidth(),h=image.getHeight();byte[] rgb=new byte[w*h*3];
        for(int y=0;y<h;y++)for(int x=0;x<w;x++){int c=image.getRGB(x,y),at=(y*w+x)*3;rgb[at]=(byte)(c>>>16);rgb[at+1]=(byte)(c>>>8);rgb[at+2]=(byte)c;}
        return rgb;
    }
    private static void routeStroke(java.awt.Graphics2D g,int... points){
        for(int i=2;i<points.length;i+=2)g.drawLine(points[i-2],points[i-1],points[i],points[i+1]);
    }
    private static void outlineBox(java.awt.Graphics2D g,int x,int y,int w,int h){
        g.setColor(java.awt.Color.WHITE);g.fillRect(x,y,w,h);g.setColor(new java.awt.Color(67,92,118));g.setStroke(new java.awt.BasicStroke(2));g.drawRect(x,y,w,h);
    }
    private static void verifyRoutedVisual(ControlCognitionRuntime runtime,String project)throws Exception{
        int w=760,h=520;
        var image=new java.awt.image.BufferedImage(w,h,java.awt.image.BufferedImage.TYPE_INT_RGB);
        var g=image.createGraphics();g.setColor(java.awt.Color.WHITE);g.fillRect(0,0,w,h);g.setStroke(new java.awt.BasicStroke(3));
        g.setColor(new java.awt.Color(176,34,52));routeStroke(g,180,70,260,70,260,180,350,180,350,90,400,90);
        g.setColor(new java.awt.Color(35,125,72));routeStroke(g,540,90,650,90,650,380,540,380);
        g.setColor(new java.awt.Color(176,34,52));routeStroke(g,400,380,300,380,300,450,180,450,180,380);
        outlineBox(g,40,40,140,60);outlineBox(g,400,60,140,60);outlineBox(g,40,350,140,60);outlineBox(g,400,350,140,60);g.dispose();
        byte[] rgb=raster(image);var measured=ControlImageMeasurements.inspect("Analyze this visual layout",w,h,w,h,rgb,()->false);
        var model=ControlVisualLayoutModel.load(Files.newInputStream(java.nio.file.Path.of("android/app/src/main/assets/models/control-layout-model.json.gz")),128L<<20,()->false);
        var layout=model.inspect(w,h,rgb,measured,null,()->false);
        check(layout.diagrams().size()==1,"Layout did not recover original orthogonal diagram: "+layout.candidates());
        check("measured-outline-and-connector-topology".equals(layout.candidates().get(layout.diagrams().get(0).panelIndex()-1).evidenceKind()),"A sparse learned classification must not be fabricated for the new original topology");
        var diagram=layout.diagrams().get(0);check(diagram.nodes().size()==4&&diagram.edges().size()==3&&diagram.routingResourceAdmitted(),"Original bent routes not recovered: "+diagram);
        var pairs=new java.util.HashSet<String>();for(var edge:diagram.edges()){
            pairs.add(edge.firstNode()+"-"+edge.secondNode());check(!edge.rasterPath().isEmpty(),"Nonstraight connection lost pixel route witness");
            int prev=-1;for(int pixel:edge.rasterPath()){
                int color=(((rgb[pixel*3]&255)>>4)<<8)|(((rgb[pixel*3+1]&255)>>4)<<4)|((rgb[pixel*3+2]&255)>>4);
                check(Math.max(Math.abs((color>>8)-(edge.colorBin()>>8)),Math.max(Math.abs(((color>>4)&15)-((edge.colorBin()>>4)&15)),Math.abs((color&15)-(edge.colorBin()&15))))<=1,"Route traversed unsupported source color");
                if(prev>=0)check(Math.abs(prev%w-pixel%w)<=1&&Math.abs(prev/w-pixel/w)<=1,"Route witness is not spatially continuous");prev=pixel;
            }
        }
        check(pairs.equals(java.util.Set.of("1-2","2-4","3-4")),"Unexpected shortcut or missing original route: "+pairs);
        String pin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(rgb));
        JSONObject evidence=ControlImageEvidence.source(pin,w,h,w,h,measured,null,null,layout);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId","reviewed-routed-diagram").put("requestId","reviewed-routed-diagram").put("conversation_id","reviewed-routed-diagram").put("text","What nodes connect in this diagram?");
        JSONObject result=runtime.converseReviewedEvidence(request,null,new JSONArray().put(evidence),()->true,false,()->false);
        JSONArray bases=result.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");int paths=0,connections=0;
        for(int i=0;i<bases.length();i++){JSONObject fact=bases.getJSONObject(i),atom=fact.getJSONObject("atom");if("image_diagram_routed_connector_pixels".equals(atom.opt("predicate")))paths++;if("image_diagram_undirected_connection_hypothesis".equals(atom.opt("predicate"))){connections++;check("hypothesis".equals(fact.opt("epistemic")),"Routed visual relation lost uncertainty");}}
        check(paths==3&&connections==3&&!result.getBoolean("externalEffectsAuthorized"),"Actual native context omitted original pixel routes or exceeded scope");
        byte[] broken=rgb.clone();for(int y=114;y<141;y++)for(int x=253;x<268;x++){int p=(y*w+x)*3;broken[p]=broken[p+1]=broken[p+2]=(byte)255;}
        var brokenMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",w,h,w,h,broken,()->false);
        var brokenDiagrams=ControlVisualDiagramAnalysis.inspect(w,h,broken,brokenMeasured,layout.candidates(),()->false);
        check(brokenDiagrams.size()==1&&brokenDiagrams.get(0).edges().size()==2&&brokenDiagrams.get(0).edges().stream().noneMatch(e->e.firstNode()==1&&e.secondNode()==2),"Disconnected original route survived measurement");
        var ambiguousImage=new java.awt.image.BufferedImage(w,h,java.awt.image.BufferedImage.TYPE_INT_RGB);
        g=ambiguousImage.createGraphics();g.drawImage(image,0,0,null);g.setColor(new java.awt.Color(176,34,52));g.setStroke(new java.awt.BasicStroke(3));routeStroke(g,260,180,260,380,180,380);g.dispose();
        byte[] ambiguousPixels=raster(ambiguousImage);var ambiguousMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",w,h,w,h,ambiguousPixels,()->false);
        var ambiguousDiagram=ControlVisualDiagramAnalysis.inspect(w,h,ambiguousPixels,ambiguousMeasured,layout.candidates(),()->false);
        check(ambiguousDiagram.size()==1&&ambiguousDiagram.get(0).unresolvedConnectorComponents()>=1&&ambiguousDiagram.get(0).edges().stream().noneMatch(e->e.firstNode()==1&&e.secondNode()==3),"Ambiguous junction became an unsupported direct edge");
        var labeledRouteImage=new java.awt.image.BufferedImage(w,h,java.awt.image.BufferedImage.TYPE_INT_RGB);
        g=labeledRouteImage.createGraphics();g.drawImage(image,0,0,null);g.setStroke(new java.awt.BasicStroke(3));
        g.setColor(new java.awt.Color(176,34,52));routeStroke(g,387,84,398,90,387,96);
        g.setColor(new java.awt.Color(35,125,72));routeStroke(g,553,374,542,380,553,386);
        g.setColor(java.awt.Color.BLACK);g.setFont(new java.awt.Font("SansSerif",0,23));
        g.drawString("SOURCE",52,79);g.drawString("NEXUS",412,99);g.drawString("FILES",52,389);g.drawString("CONTROL",412,389);g.dispose();
        byte[] labeledRoute=raster(labeledRouteImage);var learnedGlyph=ControlVisualTextLinesTest.learnedModel();
        var global=ControlVisualTextLines.inspect(w,h,labeledRoute,ignored->learnedGlyph,()->false);
        var labeledRouteMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",w,h,w,h,labeledRoute,()->false);
        var labeledRouteLayout=model.inspect(w,h,labeledRoute,labeledRouteMeasured,global,()->false);
        check(labeledRouteLayout.diagrams().size()==1,"Labeled routed diagram was not recovered");
        var directed=labeledRouteLayout.diagrams().get(0);var routedFlow=ControlVisualDiagramPaths.inspect(directed);
        check(routedFlow.paths().stream().anyMatch(path->path.nodes().equals(java.util.List.of(1,2,4))),"Original routed arrows did not establish the actual two-hop flow: "+directed.edges().stream().map(e->e.firstNode()+"-"+e.secondNode()+":"+e.arrowheads()).toList());
        var local=ControlVisualTextLines.refineDiagramNodes(w,h,labeledRoute,labeledRouteLayout,global,ignored->learnedGlyph,()->false);
        for(String label:java.util.List.of("SOURCE","NEXUS","CONTROL"))check(local.lines().stream().anyMatch(l->label.equals(l.tentative())),"Actual routed node label not recognized: "+label);
        String labelPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(labeledRoute));
        JSONObject labelEvidence=ControlImageEvidence.source(labelPin,w,h,w,h,labeledRouteMeasured,local,null,labeledRouteLayout);
        JSONObject reasonRequest=new JSONObject().put("operation","cognition.semantic.reason").put("requestId","actual-labeled-routed-visual-proof").put("facts",labelEvidence.getJSONArray("facts")).put("rules",labelEvidence.getJSONArray("rules")).put("workGrant",10000).put("memoryBytes",256L<<20);
        JSONObject reason=null;for(int z=0;z<100;z++){reason=NativeControlKernel.callAuthenticatedContinuation(reasonRequest);if(reason.getBoolean("complete"))break;reasonRequest.put("checkpoint",reason.getJSONObject("checkpoint"));}
        check(reason!=null&&reason.getBoolean("complete"),"Actual routed visual native semantic proof did not complete");
        boolean labelPath=false;JSONArray beliefs=reason.getJSONObject("checkpoint").getJSONArray("beliefs");
        for(int i=0;i<beliefs.length();i++){JSONObject fact=beliefs.optJSONObject(i);if(fact==null)continue;JSONObject a=fact.getJSONObject("atom");if("image_diagram_labeled_flow_path_hypothesis".equals(a.opt("predicate"))){JSONArray names=a.getJSONArray("arguments").getJSONArray(1);if(names.toString().equals(new JSONArray(java.util.List.of("SOURCE","NEXUS","CONTROL")).toString())&&"hypothesis".equals(fact.opt("epistemic")))labelPath=true;}}
        check(labelPath,"Native semantic source proof did not retain the actual routed labeled flow hypothesis");
        int lw=760,lh=490,columns=12,rows=12;var largeImage=new java.awt.image.BufferedImage(lw,lh,java.awt.image.BufferedImage.TYPE_INT_RGB);g=largeImage.createGraphics();
        g.setColor(java.awt.Color.WHITE);g.fillRect(0,0,lw,lh);g.setColor(new java.awt.Color(176,34,52));g.setStroke(new java.awt.BasicStroke(3));
        for(int row=0;row<rows;row++)for(int col=0;col<columns-1;col++){int x=18+col*58,y=18+row*36+11;g.drawLine(x+42,y,x+58,y);}
        for(int row=0;row<rows;row++)for(int col=0;col<columns;col++)outlineBox(g,18+col*58,18+row*36,42,22);g.dispose();
        byte[] large=raster(largeImage);var largeMeasured=ControlImageMeasurements.inspect("Analyze this visual layout",lw,lh,lw,lh,large,()->false);
        // This distinct scale case explicitly supplies its full diagram panel.
        // It assesses measured routing, not automatic layout classification.
        var largePanels=java.util.List.of(new ControlVisualLayoutModel.Candidate("flow_diagram",1,1,new ControlVisualLayoutModel.Box(0,0,lw,lh)));
        var largeDiagrams=ControlVisualDiagramAnalysis.inspect(lw,lh,large,largeMeasured,largePanels,()->false);
        check(largeDiagrams.size()==1&&largeDiagrams.get(0).nodes().size()==144&&largeDiagrams.get(0).edges().size()==132&&largeDiagrams.get(0).routingResourceAdmitted(),"Large supplied diagram was truncated or lost connections: "+(largeDiagrams.isEmpty()?"none":largeDiagrams.get(0).nodes().size()+"/"+largeDiagrams.get(0).edges().size()));
        for(var edge:largeDiagrams.get(0).edges())check(edge.secondNode()==edge.firstNode()+1&&(edge.firstNode()-1)%columns!=columns-1,"Large graph acquired cross-row shortcut");
        String output=System.getenv("CONTROL_JNI_ROUTED_VISUAL_OUTPUT");
        if(output!=null){java.nio.file.Path dir=java.nio.file.Path.of(output);Files.createDirectories(dir);javax.imageio.ImageIO.write(image,"png",dir.resolve("orthogonal-original.png").toFile());javax.imageio.ImageIO.write(largeImage,"png",dir.resolve("large-original.png").toFile());javax.imageio.ImageIO.write(labeledRouteImage,"png",dir.resolve("labeled-routed-original.png").toFile());javax.imageio.ImageIO.write(ambiguousImage,"png",dir.resolve("ambiguous-junction-original.png").toFile());Files.writeString(dir.resolve("receipt.json"),new JSONObject().put("actualNativeContext",true).put("automaticLayoutRecoveredFromSourceStructure",true).put("learnedClassifierAloneAdmitted",false).put("originalRoutedNodes",4).put("originalRoutedEdges",3).put("brokenRouteRejected",true).put("ambiguousJunctionUnresolved",true).put("actualNativeLabeledRoutedFlowProof",true).put("largePanelSupplied",true).put("largeNodes",144).put("largeEdges",132).put("sourceBoundHypotheses",true).put("generalVisualQualified",false).toString());}
    }
    private static void verifyOriginalReplicaChat(ControlCognitionRuntime runtime,String project)throws Exception{
        String id="ordinary-original-replica",objective="Build a collaborative incident notebook that synchronizes replicas. Preserve conflicting offline edits.";
        JSONObject req=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId",id).put("requestId",id).put("conversation_id","ordinary-replica-chat").put("text",objective);
        JSONObject result=runtime.converse(req,()->false),answers=result.getJSONObject("answers");
        check("original-native-source-constructed".equals(answers.opt("status")),"Original replica goal did not enter native Chat construction: "+answers.opt("status")+" / "+result.opt("blocker"));
        JSONObject candidate=answers.getJSONObject("candidate");check("native-replica-algebra-source-proposed".equals(candidate.opt("state"))&&objective.equals(candidate.opt("originalObjective"))&&candidate.optString("sourceRoot").startsWith("utterance:"),"Original replica objective provenance lost");
        check(candidate.getJSONArray("generatedFiles").length()==6&&candidate.getJSONObject("androidCandidate").getJSONArray("generatedFiles").length()==7,"Ordinary Chat lost connected generated sources");
        JSONObject prospective=candidate.getJSONObject("nativeProspectiveAssessment"),expression=prospective.getJSONObject("selectedExpression");
        check("Union".equals(expression.opt("combine"))&&"CausalMaximum".equals(expression.opt("projection"))&&prospective.getJSONArray("candidateExpressions").length()==12&&prospective.getJSONObject("finalGenerated").getBoolean("allMatched"),"Native replica algebra search or final generated laws not retained");
        check(!candidate.getBoolean("publicationAuthorized")&&!candidate.getBoolean("externalEffectsAuthorized")&&!result.getBoolean("objectiveComplete")&&!candidate.getBoolean("originalSnapshotModified"),"Replica source overqualified or overauthorized");
        check("owned-native-strategy-observation-retained".equals(answers.getJSONObject("selfLearning").opt("state"))&&!answers.getJSONObject("selfLearning").getBoolean("activationAuthorized"),"Actual source strategy evidence was not retained honestly");
        check(ControlCognitivePresentation.interaction(result).text().contains("Android workspace source files"),"Original Chat source result not presented");
        JSONObject task=tasks(runtime).task(id);check(ControlNativeCognition.OPERATION.equals(task.getJSONObject("request").opt("operation")),"A different special Work mode was substituted for ordinary Chat");
        JSONObject direct=terminal(tasks(runtime),runtime.submitInventedMechanism("Create an offline document workspace that will synchronize replicas. Retain concurrent conflicts.")),workResult=direct.getJSONObject("result");
        check("native-replica-algebra-source-proposed".equals(workResult.opt("state"))&&!workResult.getBoolean("externalEffectsAuthorized"),"Actual retained source Work did not construct replica candidate");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(direct));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("causal synchronization"),"Elysium did not recognize retained replica Work result");
        String output=System.getenv("CONTROL_JNI_REPLICA_CHAT_OUTPUT");if(output!=null)Files.writeString(java.nio.file.Path.of(output),new JSONObject().put("chat",candidate).put("work",workResult).toString());
    }
    private static void verifyOriginalRecordIndexChat(ControlCognitionRuntime runtime,String project)throws Exception{
        String id="ordinary-original-record-index",objective="Build a persistent equipment inventory. Search records by name, owner and category. Show a compact list with record details.";
        JSONObject req=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId",id).put("requestId",id).put("conversation_id","ordinary-record-index-chat").put("text",objective);
        JSONObject result=runtime.converse(req,()->false),answers=result.getJSONObject("answers");
        check("original-native-source-constructed".equals(answers.opt("status")),"Original record goal did not enter native Chat construction: "+answers.opt("status")+" / "+result.opt("blocker"));
        JSONObject candidate=answers.getJSONObject("candidate");check("native-indexed-catalog-source-proposed".equals(candidate.opt("state"))&&objective.equals(candidate.opt("originalObjective"))&&candidate.optString("sourceRoot").startsWith("utterance:"),"Original record objective provenance lost");
        check(candidate.getJSONArray("generatedFiles").length()==6&&candidate.getJSONObject("androidCandidate").getJSONArray("generatedFiles").length()==6,"Ordinary Chat lost connected generated sources");
        check("inverted-index".equals(candidate.getJSONObject("nativeProspectiveAssessment").opt("selectedStrategy"))&&"list".equals(candidate.getJSONObject("contract").getJSONObject("interfacePlan").opt("layout"))&&candidate.getJSONObject("contract").getJSONObject("requirementsInference").getBoolean("fieldSchemaInferredFromSearchRoles")&&candidate.getJSONObject("contract").getJSONObject("requirementsInference").getBoolean("editableRecordOperationsInferredAsImplementation"),"Original record strategy, inferred schema or information structure not derived");
        check(!candidate.getBoolean("publicationAuthorized")&&!candidate.getBoolean("externalEffectsAuthorized")&&!result.getBoolean("objectiveComplete"),"Original record candidate overqualified or overauthorized");
        check("owned-native-strategy-observation-retained".equals(answers.getJSONObject("selfLearning").opt("state"))&&!answers.getJSONObject("selfLearning").getBoolean("activationAuthorized"),"Actual source strategy evidence was not retained honestly");
        check(ControlCognitivePresentation.interaction(result).text().contains("Android workspace source files"),"Original Chat source result not presented");
        JSONObject task=tasks(runtime).task(id);check(ControlNativeCognition.OPERATION.equals(task.getJSONObject("request").opt("operation")),"A different special Work mode was substituted for ordinary Chat");
        String output=System.getenv("CONTROL_JNI_RECORD_INDEX_CHAT_OUTPUT");if(output!=null)Files.writeString(java.nio.file.Path.of(output),candidate.toString());
    }
    private static void verifyOriginalChatConstruction(ControlCognitionRuntime runtime,String project)throws Exception{
        String conversation="ordinary-idea-to-source",objective="Create a dependency graph. Every route has a weight and inputs. A route's score equals its weight plus (maximum of score among its inputs times 2) minus sum of score among its inputs. If there are no inputs, use zero for the aggregate. Reject missing references and cyclic dependencies. Only recalculate affected routes after updates, and retain state across restarts.";
        boolean implicit="1".equals(System.getenv("CONTROL_JNI_CHAT_BOUND"));
        if(implicit)objective="Create an incremental dependency graph. Each work has duration and prerequisites. The start must be at least every finish among prerequisites. Choose the smallest valid start. If there are no prerequisites use zero for the start. The finish equals start plus duration. Reject missing references and cyclic dependencies. Recompute affected work after changes. Retain state across restarts.";
        String id="direct-original-chat-construction";
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId",id).put("requestId",id).put("conversation_id",conversation).put("text",objective);
        JSONObject result=runtime.converse(request,()->false);
        JSONObject answers=result.getJSONObject("answers");check("original-native-source-constructed".equals(answers.opt("status")),"Original ordinary chat objective did not enter actual native construction: "+answers.opt("status")+" / "+result.opt("blocker"));
        JSONObject candidate=answers.getJSONObject("candidate");
        check("native-incremental-graph-source-proposed".equals(candidate.opt("state"))&&objective.equals(candidate.opt("originalObjective"))&&candidate.optString("sourceRoot").startsWith("utterance:")&&candidate.getJSONArray("generatedFiles").length()==4&&candidate.getJSONObject("interfaceCandidate").getJSONObject("androidCandidate").getJSONArray("generatedFiles").length()==7,"Ordinary chat lost exact original candidate source");
        check((implicit?"work":"route").equals(candidate.getJSONObject("contract").opt("entity"))&&candidate.getJSONObject("contract").getJSONArray("aggregateKinds").length()==(implicit?1:2)&&!result.getBoolean("objectiveComplete")&&!candidate.getBoolean("publicationAuthorized")&&!candidate.getBoolean("externalEffectsAuthorized"),"Source candidate was overqualified or formula binding lost");
        check(ControlCognitivePresentation.interaction(result).text().contains("isolated source files"),"Actual Chat source-construction result was not presented");
        JSONObject task=tasks(runtime).task(id);
        check(ControlNativeCognition.OPERATION.equals(task.getJSONObject("request").opt("operation")),"A different special Work mode was substituted for ordinary Chat");
        JSONObject context=result.getJSONObject("context");JSONObject metadata=context.getJSONObject("discourse").getJSONObject("lastOriginalConstruction");
        check(candidate.optString("mechanismDigest").equals(metadata.opt("mechanismDigest"))&&id.equals(metadata.opt("taskId")),"Retained original construction identity missing");
        if("1".equals(System.getenv("CONTROL_JNI_CHAT_SELF_ACQUIRE"))){
            JSONObject learning=answers.getJSONObject("selfLearning");
            check("acquired".equals(learning.opt("state"))&&learning.getInt("closedCompositeSubplansAcquired")>0&&!learning.getBoolean("activationAuthorized"),"Actual Chat did not learn reusable source subplans");
            int firstCount=learning.getInt("retainedProductionCount");
            String nextGoal="Create a dependency graph. Each station has fee and inputs. Derive price as fee plus sum of price over inputs minus maximum of price over inputs with empty zero. Reject missing references and cyclic dependencies. Recompute affected stations after changes. Retain state across restarts.";
            JSONObject next=runtime.converse(new JSONObject(request.toString()).put("objectiveId","second-original-chat-acquisition").put("requestId","second-original-chat-acquisition").put("text",nextGoal),()->false);
            JSONObject second=next.getJSONObject("answers").getJSONObject("selfLearning");
            check("acquired".equals(second.opt("state"))&&second.getJSONArray("sourceDependencies").length()==2&&second.getInt("retainedProductionCount")>=firstCount&&!second.getBoolean("activationAuthorized"),"Second exact original construction did not extend retained learning provenance");
            JSONObject retained=next.getJSONObject("context").getJSONObject("discourse").getJSONObject("originalConstructionAcquisition").getJSONObject("body");
            check(retained.getJSONArray("sourceDependencies").length()==2&&!retained.getBoolean("independentQualification"),"Learned candidate grammar was not retained or was incorrectly qualified");
        }
        String invalid="Create a dependency graph. Each route has weight and inputs. Derive score as weight plus maximum of missing over inputs with empty zero. Reject missing references and cyclic dependencies. Recompute affected routes after updates. Retain state across restarts.";
        JSONObject rejected=runtime.converse(new JSONObject(request.toString()).put("objectiveId","direct-original-chat-unresolved").put("requestId","direct-original-chat-unresolved").put("text",invalid),()->false);
        check("original-native-construction-unresolved".equals(rejected.getJSONObject("answers").opt("status"))&&!rejected.getJSONObject("answers").has("candidate"),"Unresolved original requirement generated an unsupported source candidate");
        if(implicit)check(candidate.getJSONObject("contract").getJSONObject("inferredOptimalDependencyBounds").length()==1,"Original Chat did not derive the missing optimal dependency operator");
        String output=System.getenv("CONTROL_JNI_ORIGINAL_CHAT_CONSTRUCTION_OUTPUT");if(output!=null)Files.writeString(java.nio.file.Path.of(output),new JSONObject().put("mechanisms",new JSONArray().put(candidate)).toString());
    }
    private static void verifyInferredResourceChat(ControlCognitionRuntime runtime,String project)throws Exception{
        String id="ordinary-inferred-resource-application";
        String objective="Build a media cache application that retrieves resources from multiple HTTP URLs and saves them to local files. Run resources concurrently in the background. Preserve a durable resource queue and event history across restart. Allow retry after failure and cancel waiting or in-progress resources.";
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("language","en").put("objectiveId",id).put("requestId",id).put("conversation_id","ordinary-inferred-resource-chat").put("text",objective);
        JSONObject result=runtime.converse(request,()->false);JSONObject answers=result.getJSONObject("answers");
        check("original-native-source-constructed".equals(answers.opt("status")),"Original high-level resource objective did not enter ordinary native Chat construction: "+answers.opt("status")+" / "+result.opt("blocker"));
        JSONObject candidate=answers.getJSONObject("candidate"),contract=candidate.getJSONObject("contract"),app=candidate.getJSONObject("interfaceCandidate").getJSONObject("androidCandidate");
        check("native-lifecycle-source-proposed".equals(candidate.opt("state"))&&objective.equals(candidate.opt("originalObjective"))&&"inferred-typed-effect-lifecycle".equals(contract.opt("graphDerivation"))&&!candidate.getJSONObject("provenance").getBoolean("originalGraphDerivedFromExplicitOwnerClauses"),"Native Chat did not derive its own resource lifecycle graph");
        check(candidate.getJSONArray("generatedFiles").length()==5&&app.getJSONArray("generatedFiles").length()==9&&candidate.getString("mechanismDigest").equals(app.getString("originalMechanismDigest")),"Ordinary Chat did not retain connected original Android source");
        check(!candidate.getBoolean("externalEffectsAuthorized")&&!candidate.getBoolean("publicationAuthorized")&&!app.getBoolean("externalEffectsAuthorized")&&!result.getBoolean("objectiveComplete"),"Original proposed source exceeded actual authorization or qualification");
        check(ControlCognitivePresentation.interaction(result).text().contains("Android workspace source files"),"Actual Chat source result was not presented as Android workspace source");
        JSONObject task=tasks(runtime).task(id);check(ControlNativeCognition.OPERATION.equals(task.getJSONObject("request").opt("operation")),"A different special Work mode was substituted for ordinary Chat");
        String output=System.getenv("CONTROL_JNI_INFERRED_RESOURCE_CHAT_OUTPUT");if(output!=null)Files.writeString(java.nio.file.Path.of(output),new JSONObject().put("mechanisms",new JSONArray().put(candidate)).put("interfaces",new JSONArray().put(app)).toString());
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual Rust JNI library unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        Context context=new Context(Files.createTempDirectory("native-project-knowledge-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();
        String project="Native project knowledge";
        if("1".equals(System.getenv("CONTROL_JNI_CONVERSATION_PARAPHRASE_ONLY"))){
            String chat="ordinary-wording-feedback";
            java.util.function.Function<String,JSONObject> ask=text->{String id=java.util.UUID.randomUUID().toString();try{
                java.util.concurrent.CompletableFuture<JSONObject> running=java.util.concurrent.CompletableFuture.supplyAsync(()->{try{return runtime.converse(new JSONObject().put("objectiveId",id).put("project",project).put("conversation_id",chat).put("language","en").put("text",text),()->false);}catch(Exception e){throw new RuntimeException(e);}});
                long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(90),blockedSince=0;JSONObject observed=null;
                while(!running.isDone()&&System.nanoTime()<until){
                    try{observed=tasks(runtime).task(id);}catch(Exception notRegistered){Thread.sleep(100);continue;}
                    JSONObject admission=observed.optJSONObject("automaticResources");boolean waiting="blocked".equals(observed.opt("status"))&&admission!=null&&java.util.Set.of("waiting-physical","waiting-telemetry").contains(admission.optString("state"));
                    if(waiting){if(blockedSince==0)blockedSince=System.nanoTime();if(System.nanoTime()-blockedSince>TimeUnit.SECONDS.toNanos(15))break;}else blockedSince=0;
                    Thread.sleep(100);
                }
                if(!running.isDone())throw new AssertionError("Retained ordinary Chat did not settle on: "+text+" / "+observed);
                JSONObject result=running.get();System.err.println("Verified fixture turn: "+text+" -> "+result.opt("phase")+" / "+result.opt("taskState"));return result;
            }catch(Exception e){throw new RuntimeException(e);}};
            JSONObject retained=ask.apply("Control uses Knowledge.");
            check(retained.optJSONObject("context")!=null&&!retained.optString("contextRecordId").isBlank(),"Original independent conversation retention was not published");
            String confirmRoot="";
            for(String[] pair:new String[][]{{"Utilize Nexus.","Use Nexus."},{"Utilize source.","Use source."},{"Inspect Knowledge.","Read Knowledge."},{"Utilize Knowledge.","Use Knowledge."}}){
                JSONObject unresolved=ask.apply(pair[0]);check(unresolved.isNull("meaning"),"Unknown wording acquired an unsupported original meaning: "+unresolved.opt("meaning"));
                JSONObject known=ask.apply(pair[1]),offer=known.optJSONObject("paraphraseFeedbackOffer");
                check(offer!=null&&pair[0].equals(offer.opt("earlierText"))&&pair[1].equals(offer.opt("verifiedText"))&&ControlCognitivePresentation.interaction(known).text().contains("remember equivalent wording"),"Native offer did not surface through retained ordinary chat: "+known.opt("blocker"));
                retained=ask.apply("remember equivalent wording");JSONObject feedback=retained.optJSONObject("paraphraseFeedback");
                check(feedback!=null&&Boolean.FALSE.equals(feedback.opt("candidateActivationAuthorized"))&&!retained.optString("contextRecordId").isBlank(),"Owner feedback did not retain an independently scoped candidate example");
                if(confirmRoot.isEmpty())confirmRoot=retained.getJSONObject("grounding").getString("utteranceSource");
            }
            check("candidate-assessed".equals(retained.getJSONObject("paraphraseFeedback").opt("state"))&&ControlCognitivePresentation.interaction(retained).text().contains("not activated"),"Actual conversational learning did not establish the candidate: "+retained.opt("blocker")+" / "+retained.opt("paraphraseFeedback"));
            JSONObject proposed=ask.apply("Utilize Control.");
            check("paraphrase-goal-confirmation".equals(proposed.getJSONObject("answers").opt("status"))&&proposed.isNull("meaning")&&ControlCognitivePresentation.interaction(proposed).text().contains("confirm learned meaning"),"Actual unknown owner objective did not enter the assessed candidate confirmation route");
            JSONObject confirmed=ask.apply("confirm learned meaning");
            check("goal".equals(confirmed.getJSONObject("meaning").opt("act"))&&!confirmed.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Confirmed local candidate goal missing or gained external effect authority");
            runtime.execute(new JSONObject().put("operation","source.delete").put("id",confirmRoot));
            JSONObject revoked=ask.apply("Utilize Control.");
            check(!"paraphrase-goal-confirmation".equals(revoked.optJSONObject("answers")==null?"":revoked.getJSONObject("answers").optString("status")),"Deleted original owner evidence left learned candidate serving");
            System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary retained conversation feedback, independent native candidate assessment, scoped goal confirmation and source revocation"));return;
        }
        if("1".equals(System.getenv("CONTROL_JNI_REPLICA_CHAT_ONLY"))){verifyOriginalReplicaChat(runtime,project);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary replica Chat, actual native algebra strategy and retained Elysium Work source"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_RECORD_INDEX_CHAT_ONLY"))){verifyOriginalRecordIndexChat(runtime,project);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary original record architecture objective, actual native strategy selection and connected source export"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_INFERRED_RESOURCE_CHAT_ONLY"))){verifyInferredResourceChat(runtime,project);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary high-level resource application objective to inferred graph and connected Android source"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_ORIGINAL_CHAT_CONSTRUCTION_ONLY"))){verifyOriginalChatConstruction(runtime,project);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary retained Chat native original software construction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_ROUTED_VISUAL_ONLY"))){verifyRoutedVisual(runtime,project);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","source-measured routed visual connectors and large supplied diagram"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_VISUAL_ONLY"))){verifyVisualRecognition(runtime,project);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","actual generated raster reading and compact image source evidence").put("generalVisualQualified",false));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SEMANTIC_CHOICE_ONLY"))){
            JSONObject bootstrap=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.language.bootstrap")).getJSONObject("model");
            JSONObject lexical=new JSONObject().put("sourceWork","actual-choice-polysemy").put("sourceRoots",new JSONArray().put("original-choice-sense")).put("text","Control refers to the project here.").put("lexicalSpan",new JSONArray().put(0).put(7)).put("lexeme","en:entity:control").put("lemma","Control").put("category","entity").put("language","en").put("features",new JSONObject().put("language","en")).put("meaning","control-project");
            JSONObject model=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.language.extend_lexicon").put("model",bootstrap).put("observations",new JSONArray().put(lexical))).getJSONObject("model");
            JSONArray facts=new JSONArray();
            for(String[] pair:new String[][]{{"control","knowledge"},{"control-project","nexus"}})facts.put(new JSONObject().put("id",pair[0]).put("atom",new JSONObject().put("predicate","use").put("arguments",new JSONArray().put(pair[0]).put(pair[1])).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put("original:"+pair[0])));
            JSONObject grant=new JSONObject().put("work",20000).put("transitions",32).put("memoryBytes",268435456);
            JSONObject request=new JSONObject().put("operation","cognition.interact").put("model",model).put("text","What does Control use?").put("sourceId","utterance:actual-choice-question").put("language","en").put("objectiveId","actual-choice-question").put("facts",facts).put("grant",grant);
            JSONObject first=NativeControlKernel.callAuthenticatedContinuation(request);
            while("suspended".equals(first.opt("state")))first=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.interact").put("checkpoint",first.getJSONObject("checkpoint")).put("grant",grant));
            JSONArray options=first.getJSONObject("answers").getJSONArray("options");
            String presented=ControlCognitivePresentation.interaction(first).text();
            check(options.length()==2&&!first.getBoolean("objectiveComplete")&&presented.contains("control-project")&&presented.contains("option number"),"Ordinary Chat did not surface independently replayed ambiguous meanings");
            int selected=0;for(int i=0;i<options.length();i++)if(options.getJSONObject(i).getString("label").contains("control-project"))selected=options.getJSONObject(i).getInt("option");
            check(selected>0,"Original ambiguity choice identity lost");
            JSONObject prior=first.getJSONObject("context");
            JSONObject follow=new JSONObject().put("operation","cognition.interact").put("model",model).put("text","option "+selected).put("sourceId","utterance:actual-choice-selection").put("language","en").put("objectiveId","actual-choice-selection").put("knowledge",prior.getJSONObject("knowledge")).put("discourse",prior.getJSONObject("discourse")).put("grant",grant);
            JSONObject answer=NativeControlKernel.callAuthenticatedContinuation(follow);
            while("suspended".equals(answer.opt("state")))answer=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.interact").put("checkpoint",answer.getJSONObject("checkpoint")).put("grant",grant));
            check(answer.getBoolean("objectiveComplete")&&"nexus".equals(answer.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object"))&&!answer.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Owner selection failed actual native meaning resolution or manufactured effects");
            System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","host fixture exact acquired semantic ambiguity and native presentation"));return;
        }
        if("1".equals(System.getenv("CONTROL_JNI_COMPOUND_ONLY"))){
            String chat="compound-comprehension";
            for(String text:new String[]{"Control uses Knowledge.","Nexus preserves source."}){
                JSONObject stored=runtime.converse(new JSONObject().put("objectiveId",java.util.UUID.randomUUID().toString()).put("project",project).put("conversation_id",chat).put("language","en").put("text",text),()->false);
                check(stored.getBoolean("objectiveComplete"),"Actual independent owner statement did not settle: "+stored.opt("answer"));
            }
            JSONObject answer=runtime.converse(new JSONObject().put("objectiveId","compound-question").put("project",project).put("conversation_id",chat).put("language","en").put("text","What does Control use? What does Nexus preserve?"),()->false);
            JSONArray clauses=answer.getJSONObject("answers").getJSONArray("clauses");
            check(answer.getBoolean("objectiveComplete")&&"compound-answered".equals(answer.getJSONObject("answers").opt("status"))&&clauses.length()==2,"Actual native Chat lost a compound independent inquiry");
            check("knowledge".equals(clauses.getJSONObject(0).getJSONObject("answer").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object"))&&"source".equals(clauses.getJSONObject(1).getJSONObject("answer").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object")),"Actual native Chat conflated independent query bindings");
            String presented=ControlCognitivePresentation.interaction(answer).text();
            check(presented.contains("Control uses Knowledge")&&presented.contains("Nexus preserves source"),"Ordinary Chat presentation discarded verified independent clause answers: "+presented);
            JSONObject partial=runtime.converse(new JSONObject().put("objectiveId","compound-partial").put("project",project).put("conversation_id",chat).put("language","en").put("text","What does Control use? Xqzx zqv claim."),()->false);
            check(!partial.getBoolean("objectiveComplete")&&"compound-comprehension-partial".equals(partial.getJSONObject("answers").opt("status"))&&partial.optString("answer").contains("Xqzx zqv claim."),"Actual native Chat discarded an unrecognized clause");
            check(ControlCognitivePresentation.interaction(partial).text().contains("Xqzx zqv claim."),"Ordinary Chat presentation hid the unknown clause");
            JSONObject objectives=runtime.converse(new JSONObject().put("objectiveId","compound-goal-meaning").put("project",project).put("conversation_id",chat).put("language","en").put("text","Use Nexus. Use Knowledge."),()->false);
            check("goal".equals(objectives.getJSONObject("meaning").opt("act"))&&objectives.getJSONObject("meaning").getJSONArray("atoms").length()==2&&!objectives.getBoolean("objectiveComplete")&&!objectives.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Ordinary Chat did not preserve both acquired requested objectives or implied execution");
            System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","acquired compound comprehension and source-bound independent query answers"));return;
        }
        String contextProject="Native contextual retrieval",contextChat="retrieval-pronoun";
        JSONObject asserted=runtime.converse(new JSONObject().put("objectiveId","context-retrieval-focus")
            .put("project",contextProject).put("conversation_id",contextChat).put("language","en").put("text","Nexus is ready."),()->false);
        check(asserted.getBoolean("objectiveComplete"),"Actual prior owner copular statement did not settle");
        JSONObject beforeProbe=cognition(runtime).reviewedContext(contextProject,contextChat);
        String contextualHint=runtime.contextualLocalRetrievalQuery(contextProject,contextChat,"What does it preserve?","en",()->false);
        check(contextualHint.toLowerCase(java.util.Locale.ROOT).contains("nexus")&&contextualHint.toLowerCase(java.util.Locale.ROOT).contains("preserve"),
            "The actual native contextual gap did not recover its prior referent: "+contextualHint);
        JSONObject afterProbe=cognition(runtime).reviewedContext(contextProject,contextChat);
        check(beforeProbe.getString("reviewedCanonicalDigest").equals(afterProbe.getString("reviewedCanonicalDigest")),
            "An optional local retrieval probe changed the canonical conversation");
        String screenText="Control preserves source.";
        String screenSha=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(screenText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        String screenRoot="reviewed-screen:"+screenSha;
        JSONObject screenRequest=new JSONObject().put("project","Control").put("conversation_id","screen-dialogue:fixture")
            .put("objectiveId","screen-current-model").put("requestId","screen-current-model").put("language","en").put("text","Is Nexus ready?")
            .put("reviewedSources",new JSONArray().put(new JSONObject().put("sourceRoot",screenRoot).put("sourceRevision",screenSha)
                .put("sourceSha256",screenSha).put("kind","document").put("text",screenText)));
        java.util.concurrent.atomic.AtomicBoolean reuseModel=new java.util.concurrent.atomic.AtomicBoolean(true);
        var screenScope=new ControlCognitionRuntime.ScreenLanguageScope(contextProject,contextChat,reuseModel::get);
        JSONObject screenAnswer=runtime.answerScreenTextJob(screenRequest,null,()->false,screenScope);
        JSONObject screenContext=screenAnswer.getJSONObject("context"),languagePin=screenContext.getJSONObject("screenLanguagePin");
        boolean privateFact=false;JSONArray screenFacts=screenContext.getJSONObject("knowledge").getJSONArray("bases");
        for(int i=0;i<screenFacts.length();i++){
            JSONObject atom=screenFacts.getJSONObject(i).getJSONObject("atom");
            if("be".equals(atom.opt("predicate"))&&atom.getJSONArray("arguments").toString().toLowerCase(java.util.Locale.ROOT).contains("nexus"))privateFact=true;
        }
        check(languagePin.getString("revision").equals(beforeProbe.getString("modelRevision"))&&!privateFact&&
            ControlNativeCognition.validScreenDialogueContext(screenContext,screenRoot),
            "Native Elysium screen model was not current or copied private conversation facts");
        JSONObject continuedScreen=runtime.answerScreenTextJob(new JSONObject(screenRequest.toString()).put("objectiveId","screen-model-followup")
            .put("requestId","screen-model-followup").put("text","What does Control preserve?"),screenContext,()->false,screenScope);
        check("conditional".equals(continuedScreen.getJSONObject("answers").opt("status"))&&
            languagePin.getString("modelDigest").equals(continuedScreen.getJSONObject("context").getJSONObject("screenLanguagePin").opt("modelDigest")),
            "Screen continuation lost the pinned language model or original selected sample");
        reuseModel.set(false);
        boolean retiredModel=false;
        try{runtime.answerScreenTextJob(screenRequest,screenContext,()->false,screenScope);}catch(SecurityException expected){retiredModel=true;}
        check(retiredModel,"Screen dialogue reused a retained model after history reuse authorization was withdrawn");

        JSONObject volatileTurn=runtime.converseTransient(new JSONObject().put("operation",ControlNativeCognition.OPERATION)
            .put("project",contextProject).put("conversation_id",contextChat).put("objectiveId","volatile-focus")
            .put("requestId","volatile-focus").put("language","en").put("text","Control is ready."),null,()->false);
        check(volatileTurn.getBoolean("objectiveComplete"),"Actual volatile owner focus was not established");
        String liveHint=runtime.projectRetrievalQuery(contextProject,contextChat,"What does it preserve?","en",
            volatileTurn.getJSONObject("context"),false,()->false);
        check(liveHint.toLowerCase(java.util.Locale.ROOT).contains("control")&&liveHint.toLowerCase(java.util.Locale.ROOT).contains("preserve")&&
            !liveHint.toLowerCase(java.util.Locale.ROOT).contains("nexus"),"History-disabled retrieval used the older saved conversation instead of the current live turn: "+liveHint);
        check(beforeProbe.getString("reviewedCanonicalDigest").equals(cognition(runtime).reviewedContext(contextProject,contextChat).getString("reviewedCanonicalDigest")),
            "A volatile retrieval probe overwrote saved canonical context");
        JSONObject reviewedFocus=runtime.converseReviewedEvidence(new JSONObject().put("operation",ControlNativeCognition.OPERATION)
            .put("project",contextProject).put("conversation_id",contextChat).put("objectiveId","reviewed-current-focus")
            .put("requestId","reviewed-current-focus").put("language","en").put("text","Control is ready."),
            beforeProbe,new JSONArray(),()->true,false,()->false);
        JSONObject reviewedFocusContext=reviewedFocus.getJSONObject("context");
        check(runtime.reviewedResearchContextCurrent(contextProject,contextChat,reviewedFocusContext),
            "Actual current reviewed context could not be revalidated for retrieval");
        String reviewedHint=runtime.projectRetrievalQuery(contextProject,contextChat,"What does it preserve?","en",reviewedFocusContext,false,()->false);
        check(reviewedHint.toLowerCase(java.util.Locale.ROOT).contains("control")&&!reviewedHint.toLowerCase(java.util.Locale.ROOT).contains("nexus"),
            "The reviewed current model/discourse was overridden by unrelated canonical retrieval: "+reviewedHint);



        JSONObject transport=new JSONObject().put("network","wifi").put("network_observation_available",true)
            .put("validated",true).put("connected",true).put("local_agent_ready",true)
            .put("phone_native_local_operations_require_pc",false).put("windows_worker_status","online")
            .put("direct_mcp",new JSONObject().put("connected",true).put("heartbeat_recent",true).put("token","private"));
        ControlConnectionEvidence.Lease connection=ControlConnectionEvidence.observe(project,"local-connection-chat",()->transport,123L);
        JSONObject connectionRow=connection.evidence(),connectionState=connection.snapshot().getJSONObject("state");
        check(connection.stateCurrent()&&connectionState.getBoolean("authenticated_gateway_connected")
            &&"not_measured".equals(connectionState.getString("windows_worker_status"))&&!connectionRow.toString().contains("private")
            &&!connectionState.getBoolean("phone_native_local_operations_require_pc"),"Local snapshot conflated gateway and worker or admitted secret data");
        String connectionAlias="connection-"+connection.revision().substring(0,12);
        JSONObject connectionQuestion=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project)
            .put("conversation_id","local-connection-chat").put("objectiveId","local-connection-observation").put("requestId","local-connection-observation")
            .put("language","fr").put("text","Quels objets observe "+connectionAlias+" ?");
        JSONObject proposedConnection=runtime.converseReviewedEvidence(connectionQuestion,null,new JSONArray().put(connectionRow),
            ()->true,false,()->false);
        JSONArray connectionOptions=proposedConnection.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int selectedConnection=0;
        for(int i=0;i<connectionOptions.length();i++){
            JSONObject option=connectionOptions.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);relation|="predicate".equals(ref.opt("semanticRole"))&&"windows_worker_status".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&connection.root().equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){selectedConnection=option.getInt("option");break;}
        }
        check(selectedConnection>0,"A real native contextual query could not select the local observation relation");
        JSONObject connectionAnswer=runtime.converseReviewedEvidence(new JSONObject(connectionQuestion.toString())
            .put("objectiveId","local-connection-selected").put("requestId","local-connection-selected")
            .put("language","auto").put("text","Option "+selectedConnection),proposedConnection.getJSONObject("context"),
            new JSONArray().put(connectionRow),()->true,false,()->false);
        check("supported".equals(connectionAnswer.getJSONObject("answers").opt("status"))&&
            ControlCognitivePresentation.interaction(connectionAnswer).text().contains("not_measured")&&!connectionAnswer.getBoolean("externalEffectsAuthorized"),
            "Native Chat failed to distinguish observed gateway state from unmeasured Windows readiness");
        JSONObject noConnectionPins=new JSONObject().put("project",new JSONArray()).put("work",new JSONArray())
            .put("repositories",new JSONArray()).put("backing",new JSONArray());
        check(ControlReviewedContinuation.create(project,"local-connection-chat","old-connection",connectionAnswer.getJSONObject("context"),noConnectionPins)==null,
            "Transient connection observation was retained as durable current state");

        transport.getJSONObject("direct_mcp").put("connected",false);
        check(!connection.stateCurrent()&&connection.snapshot().getJSONObject("state").getBoolean("authenticated_gateway_connected"),
            "A changed gateway was treated as the same current observation");

        // Exact settled Work recall from an actual original source execution,
        // not an invented result or a plan. The native acquired question
        // gates read-only recall and cannot start another Work task.
        String workProject="Native settled Work recall",workChat="work-recall-chat";
        JSONObject workSource=runtime.execute(new JSONObject().put("operation","source.acquire").put("project",workProject)
            .put("content","def use(name):\n    return name\n").put("title","control.py").put("uri","fixture:control.py").put("retention","project"));
        String workSourceId=workSource.getString("source_id");
        JSONObject workMeta=runtime.snapshot().getJSONObject("sources").getJSONObject(workSourceId);
        String workIndexId=runtime.submitRetainedRepository(workProject,"fixture/work-recall","original",java.util.List.of(
            new ControlRepositoryAcquisition.Selection(workSourceId,workMeta.getString("revision"),workMeta.getString("sha256"),"control.py","control")));
        JSONObject workIndex=terminal(tasks(runtime),workIndexId).getJSONObject("result");
        String executionId=runtime.submitRepositoryExecution(workIndexId,workIndex.getString("snapshotDigest"),
            new JSONObject().put("module","control").put("symbol","use"),
            new JSONObject().put("name","memory"));
        JSONObject execution=terminal(tasks(runtime),executionId).getJSONObject("result");
        check("repository-computed".equals(execution.opt("state"))&&"memory".equals(execution.opt("result")),
            "The original repository Work fixture did not actually compute its result");
        ControlCognitionRuntime.AutomaticWorkRecall recalled=runtime.automaticWorkRecall(workProject,workChat,"What does Control use?","en",()->false);
        check(recalled.sources().size()==1&&!recalled.partial()&&executionId.equals(recalled.sources().get(0).admission().lease().id()),
            "Actual acquired query failed to recall the exact settled Work receipt");
        ControlWorkEvidence.Admission workAdmission=recalled.sources().get(0).admission();
        boolean exactValue=false;JSONArray workFacts=workAdmission.evidence().getJSONArray("facts");
        for(int i=0;i<workFacts.length();i++){
            JSONObject row=workFacts.getJSONObject(i),atom=row.getJSONObject("atom");
            if("work_native_computed_value".equals(atom.opt("predicate"))&&"memory".equals(atom.getJSONArray("arguments").optString(1)))exactValue=true;
        }
        check(exactValue&&"typed-observation".equals(workAdmission.evidence().opt("kind"))&&workAdmission.lease().current(),
            "Work recall substituted an unverified outcome or acquired authority");
        check(runtime.automaticWorkRecall(workProject,workChat,"Use Knowledge.","en",()->false).sources().isEmpty()&&
            runtime.automaticWorkRecall("Foreign Work project",workChat,"What does Control use?","en",()->false).sources().isEmpty(),
            "A goal or other project crossed the automatic read-only Work retrieval boundary");
        String unfamiliarWork="Can you report what the control use Work returned?";
        check(runtime.projectRetrievalQuery(workProject,workChat,unfamiliarWork,"en",()->false).isBlank()&&
            runtime.automaticWorkRecall(workProject,workChat,unfamiliarWork,"en",()->false).sources().stream().anyMatch(row->executionId.equals(row.admission().lease().id())),
            "Unfamiliar wording failed to retrieve inert exact Work reference evidence");
        String workRoot=workAdmission.evidence().getString("sourceRoot"),workAlias="work-"+workRoot.substring("reviewed-work:".length(),"reviewed-work:".length()+12);
        JSONObject workQuestion=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",workProject)
            .put("conversation_id",workChat).put("objectiveId","work-reference-query").put("requestId","work-reference-query")
            .put("language","fr").put("text","Quels objets observe "+workAlias+" ?");
        JSONObject proposedWork=runtime.converseReviewedEvidence(workQuestion,null,new JSONArray().put(workAdmission.evidence()),workAdmission.lease()::current,false,()->false);
        JSONArray workOptions=proposedWork.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int selectedWork=0;
        for(int i=0;i<workOptions.length();i++){
            JSONObject option=workOptions.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);
                relation|="predicate".equals(ref.opt("semanticRole"))&&"work_native_computed_value".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&workRoot.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){selectedWork=option.getInt("option");break;}
        }
        check(selectedWork>0&&ControlCognitivePresentation.interaction(proposedWork).text().contains("Run original control"),
            "Exact settled Work reference was unavailable as a readable native contextual query choice");
        JSONObject workAnswer=runtime.converseReviewedEvidence(new JSONObject(workQuestion.toString()).put("objectiveId","work-reference-selected")
            .put("requestId","work-reference-selected").put("language","auto").put("text","Option "+selectedWork),
            proposedWork.getJSONObject("context"),new JSONArray().put(workAdmission.evidence()),workAdmission.lease()::current,false,()->false);
        check("supported".equals(workAnswer.getJSONObject("answers").opt("status"))&&
            ControlCognitivePresentation.interaction(workAnswer).text().contains("memory")&&!workAnswer.getBoolean("externalEffectsAuthorized"),
            "The actual Work result could not be queried through its source-bound native meaning without effect authority");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",workSourceId));
        boolean workRevoked=false;try{runtime.reviewedAutomaticWork(workProject,workChat,executionId,workAdmission.lease().digest());}
        catch(SecurityException|IllegalArgumentException expected){workRevoked=true;}
        check(workRevoked&&!workAdmission.lease().current(),"Automatic Work recall remained valid after original source withdrawal");
        // The actual owner scheduler is deliberately unavailable in this
        // isolated fixture, leaving one genuine pending Work task. Status
        // references expose only its actual observed state, not completion.
        String statusProject="Native active Work status",statusChat="status-chat";
        String pendingTask;
        ControlWorkEvidence.StatusAdmission statusAdmission;
        JSONObject statusSnapshot;
        // Hold the real scheduler monitor across this exact comparison.
        // Native host admission remains available; only concurrent mutation
        // of the scheduler observation is excluded during this assertion.
        synchronized(tasks(runtime)){
            tasks(runtime).setExecutionAvailable(false);
            pendingTask=runtime.submit(new JSONObject().put("objective","Control Knowledge work status fixture")
                .put("request",new JSONObject().put("operation","cognition.language.bootstrap").put("project",statusProject).put("conversation_id",statusChat)));
            JSONObject pendingRow=tasks(runtime).task(pendingTask);
            ControlCognitionRuntime.AutomaticWorkRecall statusRecall=runtime.automaticWorkRecall(statusProject,statusChat,"What is the current Work task status?","en",()->false);
            check(statusRecall.sources().isEmpty()&&statusRecall.statuses().size()==1,"Pending Work was treated as a completed result or not retrieved");
            statusAdmission=statusRecall.statuses().get(0);
            statusSnapshot=statusAdmission.lease().snapshot();
            JSONObject actualPending=tasks(runtime).task(pendingTask);
            check(pendingTask.equals(statusSnapshot.opt("taskId"))&&actualPending.getString("status").equals(statusSnapshot.opt("state"))&&
                !statusSnapshot.getBoolean("objectiveComplete")&&statusAdmission.lease().current()&&statusAdmission.lease().stateCurrent(),
                "Live Work snapshot did not match current scheduler state; initially "+pendingRow.opt("status")+", now "+actualPending.opt("status")+", observed "+statusSnapshot);
        }
        String statusRoot=statusAdmission.evidence().getString("sourceRoot");
        String statusAlias="status-"+statusRoot.substring("reviewed-work-status:".length(),"reviewed-work-status:".length()+12);
        JSONObject statusQuestion=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",statusProject)
            .put("conversation_id",statusChat).put("objectiveId","status-reference").put("requestId","status-reference")
            .put("language","fr").put("text","Quels objets observe "+statusAlias+" ?");
        JSONObject proposedStatus=runtime.converseReviewedEvidence(statusQuestion,null,new JSONArray().put(statusAdmission.evidence()),
            statusAdmission.lease()::current,false,()->false);
        JSONArray statusOptions=proposedStatus.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int selectedStatus=0;
        for(int i=0;i<statusOptions.length();i++){
            JSONObject option=statusOptions.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);relation|="predicate".equals(ref.opt("semanticRole"))&&"work_status_state".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&statusRoot.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){selectedStatus=option.getInt("option");break;}
        }
        check(selectedStatus>0,"Live observed Work state was not accessible as a contextual native query");
        JSONObject statusAnswer=runtime.converseReviewedEvidence(new JSONObject(statusQuestion.toString()).put("objectiveId","status-selected")
            .put("requestId","status-selected").put("language","auto").put("text","Option "+selectedStatus),
            proposedStatus.getJSONObject("context"),new JSONArray().put(statusAdmission.evidence()),statusAdmission.lease()::current,false,()->false);
        check("supported".equals(statusAnswer.getJSONObject("answers").opt("status"))&&
            ControlCognitivePresentation.interaction(statusAnswer).text().contains(statusSnapshot.getString("state"))&&!statusAnswer.getBoolean("externalEffectsAuthorized"),
            "The original observed task state was not returned in native contextual Chat");
        JSONObject emptyStatusPins=new JSONObject().put("project",new JSONArray()).put("work",new JSONArray())
            .put("repositories",new JSONArray()).put("backing",new JSONArray());
        check(ControlReviewedContinuation.create(statusProject,statusChat,"old-status",statusAnswer.getJSONObject("context"),emptyStatusPins)==null,
            "Live task-state observation was allowed to resurrect from history as current");
        tasks(runtime).cancel(pendingTask);tasks(runtime).setExecutionAvailable(true);
        check(!statusAdmission.lease().stateCurrent(),"The live task state was incorrectly treated as current after cancellation");
        tasks(runtime).discardConversation(statusChat);
        check(!statusAdmission.lease().current(),"The historical exact status observation survived withdrawal of its original task");


        // An actual separately indexed two-file repository is brought into
        // ordinary Chat. The user can choose the precise conditional relation
        // without learning an unsupported fact or enabling execution.
        String dependencyProject="Native reviewed repository question";
        java.util.ArrayList<ControlRepositoryAcquisition.Selection> dependencyFiles=new java.util.ArrayList<>();
        for(String[] fixture:new String[][]{
            {"pkg/app.py","pkg.app","from .service import compute\ndef compose(name):\n    return compute(name)\n"},
            {"pkg/service.py","pkg.service","from .core import normalize\ndef compute(name):\n    return normalize(name)\n"},
            {"pkg/core.py","pkg.core","def normalize(name):\n    return name\n"}}){
            JSONObject acquiredSource=runtime.execute(new JSONObject().put("operation","source.acquire").put("project",dependencyProject)
                .put("content",fixture[2]).put("title",fixture[0]).put("uri","fixture:"+fixture[0]).put("retention","project"));
            String sourceId=acquiredSource.getString("source_id");
            JSONObject meta=runtime.snapshot().getJSONObject("sources").getJSONObject(sourceId);
            dependencyFiles.add(new ControlRepositoryAcquisition.Selection(sourceId,meta.getString("revision"),meta.getString("sha256"),fixture[0],fixture[1]));
        }
        String dependencyTask=runtime.submitRetainedRepository(dependencyProject,"owner/conditional-dependency","original",dependencyFiles);
        JSONObject dependencyIndex=terminal(tasks(runtime),dependencyTask).getJSONObject("result");
        check("indexed".equals(dependencyIndex.opt("state"))&&dependencyIndex.getBoolean("complete"),"Actual dependency source index was not completed");
        ControlRepositoryEvidence.Admission dependencyAdmission=runtime.reviewedRepository(dependencyProject,dependencyTask,dependencyIndex.getString("snapshotDigest"));
        String caller="";
        for(int i=0;i<dependencyAdmission.evidence().length();i++){
            JSONObject row=dependencyAdmission.evidence().getJSONObject(i);JSONArray facts=row.getJSONArray("facts");
            for(int j=0;j<facts.length();j++){
                JSONObject atom=facts.getJSONObject(j).getJSONObject("atom");
                if("file_path".equals(atom.opt("predicate"))&&"pkg/app.py".equals(atom.getJSONArray("arguments").optString(1)))caller=row.getString("sourceRoot");
            }
        }
        check(!caller.isBlank(),"Original file entity missing from the actual reviewed source");
        String alias="file-"+caller.substring("reviewed-repository:".length(),"reviewed-repository:".length()+12),dependencyChat="native-dependency-dialogue";
        JSONObject dependencyQuestion=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",dependencyProject)
            .put("conversation_id",dependencyChat).put("objectiveId",dependencyChat).put("requestId",dependencyChat).put("language","fr")
            .put("text","Quels objets observe "+alias+" ?");
        JSONObject proposedDependency=runtime.converseReviewedEvidence(dependencyQuestion,null,dependencyAdmission.evidence(),dependencyAdmission.lease()::current,false,()->false);
        JSONArray dependencyOptions=proposedDependency.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int selectedDependency=0;
        for(int i=0;i<dependencyOptions.length();i++){
            JSONObject option=dependencyOptions.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);
                relation|="predicate".equals(ref.opt("semanticRole"))&&"candidate_depends_on".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&caller.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity&&option.optBoolean("conditionalReadOnly")){selectedDependency=option.getInt("option");break;}
        }
        check(selectedDependency>0&&ControlCognitivePresentation.interaction(proposedDependency).text().contains("Option "+selectedDependency+":"),
            "The exact conditional dependency reading was not offered as an actionable numbered choice");
        JSONObject selectedQuestion=new JSONObject(dependencyQuestion.toString()).put("objectiveId","dependency-reference-choice")
            .put("requestId","dependency-reference-choice").put("language","auto").put("text","Option "+selectedDependency);
        JSONObject dependencyAnswer=runtime.converseReviewedEvidence(selectedQuestion,proposedDependency.getJSONObject("context"),
            dependencyAdmission.evidence(),dependencyAdmission.lease()::current,false,()->false);
        String dependencyText=ControlCognitivePresentation.interaction(dependencyAnswer).text();
        check("conditional".equals(dependencyAnswer.getJSONObject("answers").opt("status"))&&!dependencyAnswer.getBoolean("objectiveComplete")&&
            !dependencyAnswer.getBoolean("externalEffectsAuthorized")&&dependencyText.contains("pkg/service.py")&&dependencyText.contains("not independently verified"),
            "A practical ordinary source question did not produce the correctly attributed candidate dependency: "+dependencyText);
        JSONObject pathQuestion=new JSONObject(dependencyQuestion.toString()).put("objectiveId","dependency-path-question")
            .put("requestId","dependency-path-question");
        JSONObject proposedPath=runtime.converseReviewedEvidence(pathQuestion,dependencyAnswer.getJSONObject("context"),
            dependencyAdmission.evidence(),dependencyAdmission.lease()::current,false,()->false);
        JSONArray pathOptions=proposedPath.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int selectedPath=0;
        for(int i=0;i<pathOptions.length();i++){
            JSONObject option=pathOptions.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);
                relation|="predicate".equals(ref.opt("semanticRole"))&&"candidate_dependency_path".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&caller.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity&&option.optBoolean("conditionalReadOnly")){selectedPath=option.getInt("option");break;}
        }
        check(selectedPath>0,"A possible dependency path was not available as a separately reviewed read-only meaning");
        JSONObject pathAnswer=runtime.converseReviewedEvidence(new JSONObject(pathQuestion.toString()).put("objectiveId","dependency-path-choice")
            .put("requestId","dependency-path-choice").put("language","auto").put("text","Option "+selectedPath),
            proposedPath.getJSONObject("context"),dependencyAdmission.evidence(),dependencyAdmission.lease()::current,false,()->false);
        String pathText=ControlCognitivePresentation.interaction(pathAnswer).text();
        check("conditional".equals(pathAnswer.getJSONObject("answers").opt("status"))&&!pathAnswer.getBoolean("objectiveComplete")&&
            pathText.contains("pkg/service.py")&&pathText.contains("pkg/core.py")&&
            pathAnswer.getJSONObject("reviewedEvidence").getJSONObject("reviewedRepositoryDependencyPaths").getInt("conditionalPathRules")>0,
            "The genuine two-edge candidate path failed to reach the original downstream source: "+pathText);
        JSONObject pathWhy=runtime.converseReviewedEvidence(new JSONObject(pathQuestion.toString()).put("objectiveId","dependency-path-why")
            .put("requestId","dependency-path-why").put("language","en").put("text","How do you know that?"),
            pathAnswer.getJSONObject("context"),dependencyAdmission.evidence(),dependencyAdmission.lease()::current,false,()->false);
        String pathWhyText=ControlCognitivePresentation.interaction(pathWhy).text();
        check(pathWhyText.contains("How the source claims support this answer")&&pathWhyText.contains("From ")&&
            pathWhyText.contains("pkg/core.py")&&!pathWhy.getBoolean("objectiveComplete"),
            "The existing native proof engine could not reconstruct the actual multistep source dependency witness: "+pathWhyText);
        JSONArray confirmed=dependencyAnswer.getJSONObject("context").getJSONObject("discourse").optJSONArray("confirmedContextualReferences");
        check(confirmed==null||confirmed.length()==0,"Conditional reading created persistent confirmed lexical meanings");
        JSONObject withdrawnDependency=runtime.converseReviewedEvidence(new JSONObject(selectedQuestion.toString()).put("objectiveId","dependency-source-withdrawn").put("requestId","dependency-source-withdrawn"),
            proposedDependency.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        check(!withdrawnDependency.getBoolean("objectiveComplete")&&!"conditional".equals(withdrawnDependency.optJSONObject("answers")==null?"":withdrawnDependency.getJSONObject("answers").opt("status")),
            "An absent original indexed source was accepted as current conditional reference");

        String mixedRead=runtime.verifiedMixedRetrievalQuery(project,"mixed-query-gate","Quels objets lit Nexus ?","fr",()->false);
        check(mixedRead!=null&&mixedRead.contains("read")&&mixedRead.toLowerCase(java.util.Locale.ROOT).contains("nexus"),
            "A verified acquired query could not join independently reviewed memory with selected sources");
        check(runtime.verifiedMixedRetrievalQuery(project,"mixed-query-gate","Utilise Knowledge.","fr",()->false)==null&&
            runtime.verifiedMixedRetrievalQuery(project,"mixed-query-gate","florping azzle zzzz","en",()->false)==null,
            "An unverified or non-query objective could unexpectedly change explicit source admission");
        String frenchHint=runtime.projectRetrievalQuery(project,"semantic-retrieval","Quels objets lit Nexus ?","fr",()->false);
        check(frenchHint.contains("read")&&frenchHint.contains("nexus")&&!frenchHint.contains("object"),
            "The actual replayed acquired French query did not yield canonical source-search terms: "+frenchHint);
        check(runtime.projectRetrievalQuery(project,"semantic-retrieval","Utilise Knowledge.","fr",()->false).isEmpty(),
            "A native goal or unproved interpretation was treated as a read-only query retrieval hint");

        JSONObject imported=runtime.execute(new JSONObject().put("operation","source.acquire").put("project",project)
            .put("content","Nexus reads source.").put("title","Original specification.txt").put("uri","fixture:specification")
            .put("retention","project"));
        String root=imported.getString("source_id"),taskId=imported.getString("analysis_task_id");
        JSONObject acquired=terminal(tasks(runtime),taskId).getJSONObject("result");
        check(Boolean.TRUE.equals(acquired.opt("conditionalClaimsRetained")),"Original conditional document claims not retained");
        String record=acquired.getString("conditionalRecordId");
        JSONObject first=question(runtime,project,"knowledge-one");
        check(claims(first,root)>0&&Boolean.FALSE.equals(first.opt("objectiveComplete")),"Ordinary project question failed conditional evidence boundary");
        check(first.getJSONObject("context").getJSONArray("projectKnowledgePins").length()==1,"Exact project evidence pin not retained");
        JSONObject second=question(runtime,project,"knowledge-two");
        check(claims(second,root)==claims(first,root),"A new same-project conversation did not reuse native Knowledge");
        var scopedStoreField=ControlCognitionRuntime.class.getDeclaredField("cognition");scopedStoreField.setAccessible(true);
        ControlCognitiveStore scopedStore=(ControlCognitiveStore)scopedStoreField.get(runtime);
        JSONObject scopedContext=scopedStore.scopedConversationContextMetadata(project,"knowledge-one");
        JSONObject scopedRecords=scopedContext.getJSONObject("records"),scopedSources=scopedContext.getJSONObject("sources");
        boolean matchingHead=false,foreignHead=false;
        for(java.util.Iterator<String> it=scopedRecords.keys();it.hasNext();){
            JSONObject row=scopedRecords.getJSONObject(it.next());
            if("native_semantic_context".equals(row.opt("predicate"))){
                matchingHead|="knowledge-one".equals(row.opt("subject"));
                foreignHead|=!"knowledge-one".equals(row.opt("subject"));
            }
        }
        check(matchingHead&&!foreignHead&&scopedRecords.has(record)&&scopedSources.has(root)&&
            !scopedSources.getJSONObject(root).has("text"),"Exact context metadata copied unrelated history, lost a proof pin, or opened original source text");
        JSONObject reopened=cognition(runtime).reviewedContext(project,"knowledge-one");
        check(reopened!=null&&reopened.getJSONArray("projectKnowledgePins").length()==1,"Scoped current context could not reopen exact project Knowledge");
        cognition(runtime).validateReviewedContextPin(reopened,project,"knowledge-one");
        JSONObject incomingClaims=scopedStore.scopedProjectKnowledgeMetadata(project,reopened.getString("modelRevision"),reopened.getJSONArray("projectKnowledgePins"),false);
        check(incomingClaims.getJSONObject("records").length()==1&&incomingClaims.getJSONObject("records").has(record)&&
            incomingClaims.getJSONObject("sources").has(root)&&!incomingClaims.getJSONObject("sources").getJSONObject(root).has("text"),
            "Project claim revalidation materialized unrelated metadata or source text");
        JSONObject noNewClaims=scopedStore.scopedProjectKnowledgeMetadata(project,reopened.getString("modelRevision"),new JSONArray(),false);
        check(noNewClaims.getJSONObject("records").length()==0&&noNewClaims.getJSONObject("sources").length()==0,
            "An exact-pin-only read discovered unselected project Knowledge");


        JSONObject repeated=question(runtime,project,"knowledge-one");
        check(claims(repeated,root)==claims(first,root),"Repeated same-project query duplicated source claims");
        check("conditional".equals(first.getJSONObject("answers").opt("status"))&&
            "conditional".equals(repeated.getJSONObject("answers").opt("status"))&&
            repeated.getJSONObject("reviewedEvidence").optInt("sourcesIntegrated")==1,
            "Ordinary saved project continuation lost its exact source attribution");
        JSONObject foreign=question(runtime,"Separate project","knowledge-foreign");
        check(claims(foreign,root)==0,"Project knowledge crossed scope");
        JSONObject mixedRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project)
            .put("conversation_id","reviewed-project-new").put("objectiveId","reviewed-project-new").put("requestId","reviewed-project-new")
            .put("language","en").put("text","What does Nexus read?");
        JSONObject mixed=runtime.converseReviewedEvidence(mixedRequest,null,new JSONArray(),()->true,true,()->false);
        check(claims(mixed,root)==claims(first,root)&&mixed.optInt("reviewedProjectClaimCount")==1&&
            !mixed.getBoolean("externalEffectsAuthorized"),"New reviewed conversation disconnected exact project Knowledge");
        check("conditional".equals(mixed.getJSONObject("answers").opt("status"))&&
            Boolean.FALSE.equals(mixed.opt("objectiveComplete")),"Reviewed project evidence did not answer an ordinary query conditionally");
        ControlCognitivePresentation.Reply conditionalReply=ControlCognitivePresentation.interaction(mixed);
        check("unresolved".equals(conditionalReply.state())&&conditionalReply.text().contains("reviewed source")&&
            conditionalReply.text().contains("source")&&conditionalReply.text().contains("not independently verified"),
            "Conditional actual JNI findings were lost or promoted in Chat: "+conditionalReply);
        // An exact independently retrieved passage has its own source root
        // and body digest, while the full original revision remains the
        // revocation owner. The kernel must not promote it to observed truth.
        String passageProject="Automatic document scope",passageChat="ordinary-project-passage",passageId="selected-original";
        String excerpt="Nexus reads source.",full="Original introduction. "+excerpt+" Original ending.";
        java.util.function.Function<String,String> shaText=value->{
            try{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(value.getBytes(java.nio.charset.StandardCharsets.UTF_8)));}
            catch(Exception unavailable){throw new IllegalStateException(unavailable);}
        };
        String originalDigest=shaText.apply(full),excerptDigest=shaText.apply(excerpt);
        int start=full.indexOf(excerpt),end=start+excerpt.length();
        String originalRoot="reviewed-project:"+shaText.apply(passageProject+"\n"+passageId+"\n"+originalDigest);
        String passageRoot="reviewed-project:"+shaText.apply(passageProject+"\n"+passageId+"\n"+originalDigest+"\n1\n"+start+"\n"+end+"\n"+excerptDigest);
        JSONObject passageSource=new JSONObject().put("sourceRoot",passageRoot).put("sourceRevision",originalDigest)
            .put("sourceSha256",excerptDigest).put("kind","document").put("text",excerpt).put("label","exact original passage");
        JSONObject passageRequest=new JSONObject(mixedRequest.toString()).put("project",passageProject).put("conversation_id",passageChat)
            .put("objectiveId",passageChat).put("requestId",passageChat);
        JSONObject passageResult=runtime.converseReviewedEvidence(passageRequest,null,new JSONArray().put(passageSource),()->true,true,()->false);
        check(claims(passageResult,passageRoot)>0&&"conditional".equals(passageResult.getJSONObject("answers").opt("status"))&&
            !passageResult.getBoolean("externalEffectsAuthorized")&&!passageResult.getBoolean("objectiveComplete"),
            "The exact retrieved original passage did not remain conditional in the native ordinary question");
        JSONObject passageContext=passageResult.getJSONObject("context");
        check(passageContext.getJSONObject("discourse").getJSONObject("lastConditionalQuery").getJSONArray("sourceRoots").toString().contains(passageRoot),
            "Conditional answer did not retain a separate exact source-bound explanation focus");
        JSONObject whyRequest=new JSONObject(passageRequest.toString()).put("objectiveId","passage-explain").put("requestId","passage-explain")
            .put("text","How do you know that?");
        JSONObject why=runtime.converseReviewedEvidence(whyRequest,passageContext,new JSONArray().put(passageSource),()->true,true,()->false);
        String whyText=ControlCognitivePresentation.interaction(why).text();
        check("conditional".equals(why.getJSONObject("answers").opt("status"))&&why.optJSONArray("explanationSteps")!=null&&
            why.getJSONArray("explanationSteps").length()>0&&!why.getBoolean("objectiveComplete")&&
            whyText.contains("How the source claims support this answer")&&whyText.contains("Conditional premise")&&
            whyText.contains("not independently verified"),"A source-grounded follow-up did not reconstruct its exact conditional proof: "+whyText);
        JSONObject alteredProof=new JSONObject(why.toString());
        alteredProof.getJSONArray("explanationSteps").getJSONObject(0).put("belief","unrelated");
        check(!ControlCognitivePresentation.interaction(alteredProof).text().contains("How the source claims support this answer"),
            "A tampered explanation witness was accepted");
        JSONObject without=runtime.converseReviewedEvidence(new JSONObject(whyRequest.toString()).put("objectiveId","passage-explain-without-source")
            .put("requestId","passage-explain-without-source"),passageContext,new JSONArray(),()->true,true,()->false);
        check(!ControlCognitivePresentation.interaction(without).text().contains("How the source claims support this answer")&&
            !without.getBoolean("objectiveComplete"),"A missing original source was silently substituted by another remembered focus");
        JSONObject passagePin=new JSONObject().put("project",passageProject).put("id",passageId).put("sha256",originalDigest)
            .put("sourceRoot",passageRoot).put("ordinal",1).put("start",start).put("end",end).put("passageDigest",excerptDigest).put("originalRoot",originalRoot);
        JSONObject passagePins=new JSONObject().put("project",new JSONArray().put(passagePin)).put("work",new JSONArray())
            .put("repositories",new JSONArray()).put("backing",new JSONArray());
        JSONObject passageHistory=ControlReviewedContinuation.create(passageProject,passageChat,"delivered-passage",passageResult.getJSONObject("context"),passagePins,passageResult);
        check(passageHistory!=null&&ControlReviewedContinuation.dependencies(passageHistory).contains(passageRoot)&&
            ControlReviewedContinuation.dependencies(passageHistory).contains(originalRoot)&&
            ControlReviewedContinuation.validate(passageHistory,passageProject,passageChat,"delivered-passage")!=null,
            "The exact original document withdrawal would not invalidate retained passage evidence");
        JSONObject mixedPrior=mixed.getJSONObject("context");
        JSONObject mixedAgain=runtime.converseReviewedEvidence(new JSONObject(mixedRequest.toString()).put("objectiveId","reviewed-project-next")
            .put("requestId","reviewed-project-next"),mixedPrior,new JSONArray(),()->true,true,()->false);
        check(claims(mixedAgain,root)==claims(first,root),"Reviewed project follow-up duplicated or lost conditional claims");
        check("conditional".equals(mixedAgain.getJSONObject("answers").opt("status"))&&
            mixedAgain.getJSONObject("reviewedEvidence").optInt("sourcesIntegrated")==1,
            "Reviewed follow-up treated existing live source knowledge as an unattributed guess");
        JSONObject extra=runtime.execute(new JSONObject().put("operation","source.acquire").put("project",project)
            .put("content","Nexus reads Knowledge.").put("title","New specification.txt").put("uri","fixture:new-specification").put("retention","project"));
        String extraRoot=extra.getString("source_id");
        JSONObject extraAcquired=terminal(tasks(runtime),extra.getString("analysis_task_id")).getJSONObject("result");
        check(extraAcquired.optBoolean("conditionalClaimsRetained"),"History-off comparison did not have a new eligible source");
        JSONObject historyOff=runtime.converseReviewedEvidence(new JSONObject(mixedRequest.toString()).put("objectiveId","reviewed-history-off")
            .put("requestId","reviewed-history-off"),mixedPrior,new JSONArray(),()->true,false,()->false);
        check("conditional".equals(historyOff.getJSONObject("answers").opt("status"))&&claims(historyOff,root)==claims(first,root)&&
            claims(historyOff,extraRoot)==0&&historyOff.getJSONObject("reviewedEvidence").optInt("sourcesIntegrated")==1,
            "History-off source continuation either lost live attribution or opened a new saved source");
        JSONObject savedAgain=runtime.converseReviewedEvidence(new JSONObject(mixedRequest.toString()).put("objectiveId","reviewed-saved-new")
            .put("requestId","reviewed-saved-new"),mixedPrior,new JSONArray(),()->true,true,()->false);
        check(claims(savedAgain,extraRoot)>0&&savedAgain.getJSONObject("reviewedEvidence").optInt("sourcesIntegrated")==2,
            "The same new source was not admitted when authorized history was enabled");
        JSONObject pinned=cognition(runtime).reviewedContext(project,"knowledge-one");
        check(pinned!=null&&pinned.has("reviewedCanonicalRecord"),"Reviewed canonical context did not retain an exact lease");
        boolean refused=false;try{
            runtime.execute(new JSONObject().put("operation","memory.put").put("payload",new JSONObject()
                .put("project",project).put("predicate","native_document_claims").put("subject","forged").put("value",new JSONObject())));
        }catch(SecurityException expected){refused=true;}
        check(refused,"Public memory put could counterfeit retained native claims");
        runtime.execute(new JSONObject().put("operation","memory.forget").put("id",record));
        check(runtime.snapshot().getJSONObject("sources").has(root),"Forgetting inferred claims deleted the original source");
        refused=false;try{cognition(runtime).validateReviewedContextPin(pinned,project,"knowledge-one");}
        catch(SecurityException expected){refused=true;}
        check(refused,"Revocation left a prior reviewed context lease valid");
        refused=false;try{runtime.converseReviewedEvidence(new JSONObject(mixedRequest.toString()).put("objectiveId","reviewed-project-after-forget")
            .put("requestId","reviewed-project-after-forget"),mixedPrior,new JSONArray(),()->true,true,()->false);}
        catch(SecurityException expected){refused=true;}
        check(refused,"Revoked project knowledge remained usable in previously reviewed shared context");
        JSONObject after=question(runtime,project,"knowledge-after-forget");
        check(claims(after,root)==0,"Forgotten conditional claims were silently reacquired from stale context");
        // Original owner assertions through the actual durable native path;
        // the next reviewed turn has an unfamiliar French reference, and the
        // owner's short clarification must recheck the same original query.
        String referenceConversation="contextual-reference-chat";
        for(String statement:java.util.List.of("Control reads source.","Nexus reads Knowledge.","Control preserves Knowledge.","Nexus preserves source.")){
            JSONObject assertion=runtime.converse(new JSONObject().put("objectiveId","reference-assert:"+java.util.UUID.randomUUID())
                .put("conversation_id",referenceConversation).put("project",project).put("language","en").put("text",statement),()->false);
            check(assertion.optBoolean("objectiveComplete"),"Original native owner assertion did not become available");
        }
        JSONObject referenceRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project)
            .put("conversation_id",referenceConversation).put("objectiveId","contextual-reference-unknown").put("requestId","contextual-reference-unknown")
            .put("language","fr").put("text","Quels objets lit Nova ?");
        JSONObject proposedReference=runtime.converseReviewedEvidence(referenceRequest,null,new JSONArray(),()->true,true,()->false);
        JSONArray referenceChoices=proposedReference.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        boolean controlChoice=false;for(int i=0;i<referenceChoices.length();i++)controlChoice|="control".equalsIgnoreCase(referenceChoices.getJSONObject(i).optString("label"));
        check(controlChoice&&!proposedReference.getBoolean("objectiveComplete"),"Ordinary native source context could not offer the original unknown reference");
        JSONObject selectedReference=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","contextual-reference-owner-selection")
            .put("requestId","contextual-reference-owner-selection").put("language","auto").put("text","Control"),
            proposedReference.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        check("owner-selected-contextual-reference".equals(selectedReference.getJSONObject("contextInterpretation").opt("basis"))&&
            "supported".equals(selectedReference.getJSONObject("answers").opt("status"))&&!selectedReference.getBoolean("externalEffectsAuthorized")&&
            selectedReference.getJSONObject("context").optString("modelRevision").equals(proposedReference.getJSONObject("context").optString("modelRevision")),
            "An actual short owner clarification failed to recheck the original native source-backed question");
        ControlCognitivePresentation.Reply referenceReply=ControlCognitivePresentation.interaction(selectedReference);
        check(referenceReply.text().contains("selected reference")&&referenceReply.text().contains("source")&&
            !selectedReference.getBoolean("objectiveComplete"),"Actual source-grounded temporary interpretation was not accurately presented to Chat");
        JSONObject reusedReference=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","contextual-reference-reused")
            .put("requestId","contextual-reference-reused").put("language","fr").put("text","Quels objets préserve Nova ?"),
            selectedReference.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        check("owner-confirmed-contextual-alias".equals(reusedReference.getJSONObject("contextInterpretation").opt("basis"))&&
            "supported".equals(reusedReference.getJSONObject("answers").opt("status"))&&!reusedReference.getBoolean("externalEffectsAuthorized")&&
            reusedReference.getJSONObject("context").optString("modelRevision").equals(selectedReference.getJSONObject("context").optString("modelRevision")),
            "Actual later Chat question did not reuse the owner's scoped source-backed clarification");
        ControlCognitivePresentation.Reply reusedReply=ControlCognitivePresentation.interaction(reusedReference);
        check(reusedReply.text().contains("reused the reference")&&reusedReply.text().toLowerCase(java.util.Locale.ROOT).contains("knowledge")&&
            !reusedReference.getBoolean("objectiveComplete"),
            "Actual reused context was not distinguished from general acquired language in Chat");

        JSONObject relationQuestion=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","contextual-relation-unknown")
            .put("requestId","contextual-relation-unknown").put("language","fr").put("text","Quels objets observe Control ?"),
            reusedReference.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        JSONArray relationChoices=relationQuestion.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int relationChoice=0;
        for(int i=0;i<relationChoices.length();i++){
            JSONObject choice=relationChoices.getJSONObject(i);
            if("preserve".equals(choice.optString("label"))&&"query".equals(choice.optString("kind"))){relationChoice=choice.getInt("option");break;}
        }
        check(relationChoice>0&&!relationQuestion.getBoolean("objectiveComplete"),"Observed relationships did not become selectable contextual interpretations");
        JSONObject selectedRelation=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","contextual-relation-confirmed")
            .put("requestId","contextual-relation-confirmed").put("language","auto").put("text","Option "+relationChoice),
            relationQuestion.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        String originalRelationshipSha=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(
            "Quels objets observe Control ?".getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        check(originalRelationshipSha.equals(selectedRelation.getJSONObject("meaning").getJSONObject("clarifiedBy").opt("originalQuestionTextSha256")),
            "The original exact question identity was lost during short owner clarification");
        check("owner-selected-contextual-reference".equals(selectedRelation.getJSONObject("contextInterpretation").opt("basis"))&&
            "supported".equals(selectedRelation.getJSONObject("answers").opt("status"))&&!selectedRelation.getBoolean("externalEffectsAuthorized"),
            "The original unknown relationship was not resolved using the actual owner selection");
        JSONObject relationReused=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","contextual-relation-reused")
            .put("requestId","contextual-relation-reused").put("language","fr").put("text","Quels objets observe Nexus ?"),
            selectedRelation.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        check("owner-confirmed-contextual-alias".equals(relationReused.getJSONObject("contextInterpretation").opt("basis"))&&
            "supported".equals(relationReused.getJSONObject("answers").opt("status"))&&!relationReused.getBoolean("externalEffectsAuthorized")&&
            relationReused.getJSONObject("context").optString("modelRevision").equals(relationQuestion.getJSONObject("context").optString("modelRevision")),
            "The confirmed relationship was not used with a different actual source entity without mutating the model");
        JSONObject unavailableAnswer=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","contextual-relation-unknown-answer")
            .put("requestId","contextual-relation-unknown-answer").put("language","fr").put("text","Quels objets observe Knowledge ?"),
            relationReused.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        check("owner-confirmed-contextual-alias".equals(unavailableAnswer.getJSONObject("contextInterpretation").opt("basis"))&&
            "unknown".equals(unavailableAnswer.getJSONObject("answers").opt("status"))&&
            !unavailableAnswer.getJSONObject("contextInterpretation").getBoolean("symbolicallyVerified")&&!unavailableAnswer.getBoolean("objectiveComplete"),
            "The authentic established relationship was incorrectly forgotten merely because a different entity had no answer evidence");
        String unavailableText=ControlCognitivePresentation.interaction(unavailableAnswer).text();
        check(unavailableText.contains("reused the reference")&&unavailableText.contains("don’t have a verified answer"),
            "Chat did not distinguish an established reading from unknown answer evidence");
        String questionSha=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(
            "Quels objets observe Knowledge ?".getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        check(questionSha.equals(ControlCognitivePresentation.nativeResearchQuestionSha256(unavailableAnswer)),
            "Actual native acquisition did not retain the exact original wording digest");
        JSONObject emptyPins=new JSONObject().put("project",new JSONArray()).put("work",new JSONArray()).put("repositories",new JSONArray()).put("backing",new JSONArray());
        JSONObject researchHistory=ControlReviewedContinuation.create(project,referenceConversation,"research-reply",unavailableAnswer.getJSONObject("context"),emptyPins,unavailableAnswer);
        check(researchHistory!=null&&questionSha.equals(ControlReviewedContinuation.validate(researchHistory,project,referenceConversation,"research-reply").opt("researchQuestionSha256")),
            "The exact question digest could not survive the encrypted-history record format");
        String contextualSearch=ControlCognitivePresentation.nativeResearchQuery(unavailableAnswer);
        check(contextualSearch!=null&&contextualSearch.equals(ControlCognitivePresentation.nativeLocalEvidenceGapQuery(unavailableAnswer)),
            "Verified contextual evidence gap could not guide read-only local retrieval");

        check(contextualSearch!=null&&contextualSearch.toLowerCase(java.util.Locale.ROOT).contains("preserve")&&
            contextualSearch.toLowerCase(java.util.Locale.ROOT).contains("knowledge")&&unavailableText.contains("review the proposed search"),
            "A confirmed reading with unknown answer did not become an owner-reviewable genuine research objective");
        JSONObject substituted=new JSONObject(unavailableAnswer.toString());
        substituted.getJSONObject("answers").getJSONObject("evidenceGap").getJSONObject("candidateObservationScope")
            .getJSONObject("contextualInterpretation").put("exactQuestionAtoms",new JSONArray());
        check(ControlCognitivePresentation.nativeLocalEvidenceGapQuery(substituted)==null,
            "A substituted native question could guide local evidence retrieval");
        check(ControlCognitivePresentation.nativeResearchQuery(substituted)==null,
            "The original reviewed question could be replaced in the proposed acquisition");
        JSONObject changedObservation=new JSONObject(unavailableAnswer.toString());
        changedObservation.getJSONObject("answers").getJSONObject("evidenceGap").getJSONObject("candidateObservation").put("predicate","read");
        check(ControlCognitivePresentation.nativeResearchQuery(changedObservation)==null,
            "The proposed observation could diverge from the original question");
        String returnedDoc="Knowledge preserves source.";
        String returnedPin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(returnedDoc.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        JSONObject returnedSource=new JSONObject().put("sourceRoot","reviewed/returned-context-research").put("sourceRevision","1")
            .put("sourceSha256",returnedPin).put("kind","document").put("text",returnedDoc);
        JSONObject returnedAnswer=runtime.converseReviewedEvidence(new JSONObject(referenceRequest.toString()).put("objectiveId","returned-contextual-research")
            .put("requestId","returned-contextual-research").put("language","fr").put("text","Quels objets observe Knowledge ?"),
            unavailableAnswer.getJSONObject("context"),new JSONArray().put(returnedSource),()->true,false,()->false);
        check("owner-confirmed-contextual-alias".equals(returnedAnswer.getJSONObject("contextInterpretation").opt("basis"))&&
            "conditional".equals(returnedAnswer.getJSONObject("answers").opt("status"))&&
            !returnedAnswer.getJSONObject("contextInterpretation").getBoolean("symbolicallyVerified")&&!returnedAnswer.getBoolean("objectiveComplete")&&
            !returnedAnswer.getJSONObject("answers").getJSONObject("reviewedSourceQuery").getBoolean("sourceTruthIndependentlyEstablished"),
            "The original confirmed question did not integrate newly returned reviewed claims without asserting them");
        String returnedReply=ControlCognitivePresentation.interaction(returnedAnswer).text();
        check(returnedReply.contains("reused the reference")&&returnedReply.contains("reviewed sources suggest")&&
            returnedReply.toLowerCase(java.util.Locale.ROOT).contains("source")&&returnedReply.contains("not independently verified"),
            "Ordinary Chat did not render the actual conditional answer under the established reading");
        // A source-bound structured value remains a value, including its
        // nested array contents. The native proof and Chat rendering share
        // exact JSON semantics rather than reducing a result to a string.
        String collectionRoot="reviewed/actual-source-collection",collectionEntity="source-collection:verified";
        JSONArray actualPaths=new JSONArray().put("src/old.py").put("src/shared.py");
        String collectionText=actualPaths.toString(),collectionSha=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(collectionText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        JSONArray collectionFacts=new JSONArray().put(new JSONObject().put("id","actual-collection-alias").put("epistemic","observed").put("sources",new JSONArray().put(collectionRoot))
            .put("atom",new JSONObject().put("predicate","alias_of").put("arguments",new JSONArray().put("collection").put(collectionEntity)).put("negative",false)))
            .put(new JSONObject().put("id","actual-collection-paths").put("epistemic","observed").put("sources",new JSONArray().put(collectionRoot))
            .put("atom",new JSONObject().put("predicate","source_paths").put("arguments",new JSONArray().put(collectionEntity).put(actualPaths)).put("negative",false)));
        JSONObject collectionSource=new JSONObject().put("sourceRoot",collectionRoot).put("sourceRevision","1").put("sourceSha256",collectionSha)
            .put("kind","typed-observation").put("text",collectionText).put("facts",collectionFacts);
        JSONObject collectionRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project)
            .put("conversation_id","structured-source-query").put("objectiveId","structured-source-question").put("requestId","structured-source-question")
            .put("language","fr").put("text","Quels objets observe Collection ?");
        JSONObject proposedCollection=runtime.converseReviewedEvidence(collectionRequest,null,new JSONArray().put(collectionSource),()->true,false,()->false);
        JSONArray collectionChoices=proposedCollection.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int pathsOption=0;
        for(int i=0;i<collectionChoices.length();i++){
            JSONObject option=collectionChoices.getJSONObject(i);JSONArray refs=option.getJSONArray("references");
            for(int j=0;j<refs.length();j++)if("predicate".equals(refs.getJSONObject(j).opt("semanticRole"))&&"source_paths".equals(refs.getJSONObject(j).opt("candidateMeaning")))pathsOption=option.getInt("option");
        }
        check(pathsOption>0,"The actual structured source observation was not available to the native question");
        JSONObject collectionAnswer=runtime.converseReviewedEvidence(new JSONObject(collectionRequest.toString()).put("objectiveId","structured-source-owner-choice")
            .put("requestId","structured-source-owner-choice").put("language","auto").put("text","Option "+pathsOption),
            proposedCollection.getJSONObject("context"),new JSONArray().put(collectionSource),()->true,false,()->false);
        check("supported".equals(collectionAnswer.getJSONObject("answers").opt("status"))&&
            "owner-selected-contextual-reference".equals(collectionAnswer.getJSONObject("contextInterpretation").opt("basis"))&&
            !collectionAnswer.getBoolean("externalEffectsAuthorized"),"Actual native structured proof did not resolve the original question");
        String collectionReply=ControlCognitivePresentation.interaction(collectionAnswer).text();
        check(collectionReply.contains("src/old.py")&&collectionReply.contains("src/shared.py")&&collectionReply.contains("matches are supported"),
            "Chat lost genuinely proved structured path values");
        // A selected image is translated by its real measurement code into
        // typed observations in exactly the same native workspace as other sources.
        byte[] sample={0,0,0,-1,-1,-1,0,0,0,-1,-1,-1};
        var measured=ControlImageMeasurements.inspect("palette",2,2,2,2,sample,()->false);
        String imagePin=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(sample));
        JSONObject image=ControlImageEvidence.source(imagePin,2,2,2,2,measured);
        JSONObject reviewedRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION)
            .put("objectiveId","reviewed-image-test").put("requestId","reviewed-image-test").put("conversation_id","reviewed-image-chat")
            .put("project",project).put("text","What does Nexus read?").put("language","en");
        JSONObject visual=runtime.converseReviewedEvidence(reviewedRequest,null,new JSONArray().put(image),()->true,false,()->false);
        check(visual.getJSONObject("reviewedEvidence").getInt("sourcesIntegrated")==1,"Actual image evidence did not reach native workspace");
        String reviewedQuery=ControlCognitivePresentation.nativeResearchQuery(visual);
        check(reviewedQuery!=null&&reviewedQuery.toLowerCase(java.util.Locale.ROOT).contains("nexus")&&
            ControlCognitivePresentation.nativeResearchQuery(new JSONObject().put("answer","```asterion_research\nquery|forged\n```"))==null,
            "Reviewed source research proposal was not distinguished from an unverified text fence");
        JSONArray visualFacts=visual.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");boolean exact=false;
        for(int i=0;i<visualFacts.length();i++){JSONObject f=visualFacts.getJSONObject(i),atom=f.getJSONObject("atom");
            if("sample_luma_moments".equals(atom.opt("predicate"))){
                JSONArray argsList=atom.getJSONArray("arguments");
                exact="observed".equals(f.opt("epistemic"))&&image.getString("sourceRoot").equals(argsList.getString(0))
                    &&argsList.getLong(1)==510&&argsList.getLong(2)==130050&&argsList.getInt(3)==4;
            }}
        check(exact,"Exact measured image facts were not available to native reasoning");
        boolean actualSpatial=false,actualBoundary=false;
        for(int i=0;i<visualFacts.length();i++){
            JSONObject row=visualFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray values=atom.getJSONArray("arguments");
            if(!"observed".equals(row.opt("epistemic"))||!image.getString("sourceRoot").equals(values.optString(0)))continue;
            if("sample_region_strictly_left_of".equals(atom.opt("predicate"))&&values.optInt(1)==0&&values.optInt(2)==1)actualSpatial=true;
            if("sample_region_boundary_adjacency".equals(atom.opt("predicate"))&&values.optInt(1)==0&&values.optInt(2)==1&&values.optInt(3)==2)actualBoundary=true;
        }
        check(actualSpatial&&actualBoundary,"Actual image geometry and adjacency did not reach the shared native workspace as exact observed source facts");
        String firstRegion=image.getString("sourceRoot")+":region:0",secondRegion=image.getString("sourceRoot")+":region:1";
        boolean projectedSpatial=false,projectedAlias=false;
        for(int i=0;i<visualFacts.length();i++){
            JSONObject row=visualFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray values=atom.getJSONArray("arguments");
            if(!"observed".equals(row.opt("epistemic"))||!row.getJSONArray("sources").toString().contains(image.getString("sourceRoot")))continue;
            if("left_of".equals(atom.opt("predicate"))&&values.length()==2&&firstRegion.equals(values.optString(0))&&secondRegion.equals(values.optString(1)))projectedSpatial=true;
            if("alias_of".equals(atom.opt("predicate"))&&"region-1".equals(values.optString(0))&&firstRegion.equals(values.optString(1)))projectedAlias=true;
        }
        check(projectedSpatial&&projectedAlias,"The actual scene graph could not expose ordinary source-scoped binary relations and region references to shared reasoning");


        JSONObject follow=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("objectiveId","reviewed-image-followup").put("requestId","reviewed-image-followup"),
            visual.getJSONObject("context"),new JSONArray(),()->true,false,()->false);
        check(follow.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases").toString().contains("sample_luma_moments"),
            "Image observations did not survive the scoped follow-up");
        check(!follow.getBoolean("externalEffectsAuthorized"),"Measured evidence gained external action authority");
        verifyVisualRecognition(runtime,project);
        String negativeText="Nexus does not read source.";
        String negativeDigest=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(negativeText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        JSONObject negativeSource=new JSONObject().put("sourceRoot","reviewed/negative-claim").put("sourceRevision","1")
            .put("sourceSha256",negativeDigest).put("kind","document").put("text",negativeText);
        JSONObject negativeRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project)
            .put("objectiveId","reviewed-negative").put("requestId","reviewed-negative").put("conversation_id","reviewed-negative")
            .put("language","en").put("text","Does Nexus read source?");
        JSONObject negative=runtime.converseReviewedEvidence(negativeRequest,null,new JSONArray().put(negativeSource),()->true,false,()->false);
        ControlCognitivePresentation.Reply negativeReply=ControlCognitivePresentation.interaction(negative);
        check(negative.getJSONObject("answers").getJSONArray("conditionalRefutations").length()==1&&!negative.getBoolean("objectiveComplete")&&
            "unresolved".equals(negativeReply.state())&&negativeReply.text().contains("dispute")&&negativeReply.text().contains("not independently verified"),
            "Contrary original source claim was lost or treated as established world refutation: "+negativeReply);
        String identifierText="Original observed identifier Nova.";
        String identifierDigest=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(identifierText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        String identifierRoot="reviewed/actual-nova";
        JSONObject identifier=new JSONObject().put("sourceRoot",identifierRoot).put("sourceRevision","1").put("sourceSha256",identifierDigest)
            .put("kind","typed-observation").put("text",identifierText)
            .put("facts",new JSONArray().put(new JSONObject().put("id","nova-original-observation").put("epistemic","observed")
                .put("sources",new JSONArray().put(identifierRoot)).put("atom",new JSONObject().put("predicate","read")
                    .put("arguments",new JSONArray().put("Nova").put("source")).put("negative",false))));
        JSONObject exactRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("objectiveId","exact-reference-test")
            .put("requestId","exact-reference-test").put("conversation_id","exact-reference-chat")
            .put("project",project).put("text","Quels objets lit Nova ?").put("language","fr");
        JSONObject exactReference=runtime.converseReviewedEvidence(exactRequest,null,new JSONArray().put(identifier),()->true,false,()->false);
        check("exact-source-reference".equals(exactReference.getJSONObject("contextInterpretation").opt("basis"))&&
            exactReference.getJSONObject("contextInterpretation").getBoolean("symbolicallyVerified")&&!exactReference.getBoolean("objectiveComplete"),
            "Native exact source referent did not remain a conditional interpretation");
        ControlCognitivePresentation.Reply shown=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,exactReference);
        check(shown.text().contains("actual source evidence")&&shown.text().contains("source")&&"unresolved".equals(shown.state()),
            "Actual source-bound conditional answer did not reach the conservative presentation");
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
