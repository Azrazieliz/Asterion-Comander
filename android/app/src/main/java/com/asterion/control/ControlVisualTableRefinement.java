package com.asterion.control;
import org.json.JSONArray;import org.json.JSONObject;
import java.util.ArrayList;import java.util.Arrays;import java.util.Comparator;import java.util.Locale;
import java.util.function.BooleanSupplier;
/** Native layout-directed re-observation of incomplete/absent OCR cells,
 * operating on original already-authorized raster bytes. Candidate text is
 * never generated from an inferred table; the original crop must be read. */
final class ControlVisualTableRefinement {
    private static void stop(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("visual_table_reobservation_cancelled");}
    static boolean applicable(String objective){String s=objective==null?"":objective.toLowerCase(Locale.ROOT);return s.contains("table")||s.contains("spreadsheet")||s.contains("column")||s.contains("rows")||s.contains("grid");}
    static ControlVisualTextLines.Result refine(int width,int height,byte[] rgb,ControlVisualTextLines.Result prior,ControlVisualTextLines.ModelProvider model,BooleanSupplier cancelled)throws Exception{
        return refine(width,height,rgb,prior,model,null,cancelled);
    }
    static ControlVisualTextLines.Result refine(int width,int height,byte[] rgb,ControlVisualTextLines.Result prior,ControlVisualTextLines.ModelProvider model,ControlVisualTextLines.ModelProvider numericModel,BooleanSupplier cancelled)throws Exception{
        if(prior==null||!prior.hasCandidates()||width<1||height<1||(long)width*height*3!=rgb.length)return prior;
        JSONArray cells=new JSONArray();int ordinal=0;
        for(var l:prior.lines())cells.put(new JSONObject().put("witness","raster-line-"+(++ordinal)).put("text",l.text()).put("tentativeText",l.tentative()).put("admitted",l.admitted()).put("total",l.total()).put("bounds",new JSONArray().put(l.left()).put(l.top()).put(l.right()).put(l.bottom())));
        JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.vision.table.reconstruct").put("objective","describe structured table").put("cells",cells));
        stop(cancelled);JSONObject grid=result.optJSONObject("grid");if(grid==null||!"reconstructed".equals(grid.opt("state"))||!Boolean.TRUE.equals(grid.opt("cellValuesAreConditionalOcrCandidates"))||!Boolean.FALSE.equals(grid.opt("documentTruthEstablished")))return prior;
        JSONArray regions=grid.optJSONArray("reobservationRegions");if(regions==null||regions.length()==0)return prior;
        var lines=new ArrayList<>(prior.lines());long totalPixels=0;
        for(int i=0;i<regions.length()&&i<96;i++){
            stop(cancelled);JSONObject region=regions.getJSONObject(i);if(!Boolean.TRUE.equals(region.opt("inferredCropNotObservedText")))continue;JSONArray b=region.optJSONArray("bounds");if(b==null||b.length()!=4)continue;
            int l=Math.max(0,(int)Math.floor(b.getDouble(0))),t=Math.max(0,(int)Math.floor(b.getDouble(1))),r=Math.min(width,(int)Math.ceil(b.getDouble(2))),bot=Math.min(height,(int)Math.ceil(b.getDouble(3)));
            int cw=r-l,ch=bot-t;if(cw<2||ch<2)continue;long n=(long)cw*ch;if(n>150_000||totalPixels+n>(long)width*height*2)break;totalPixels+=n;
            byte[] crop=new byte[cw*ch*3];try{for(int y=0;y<ch;y++)System.arraycopy(rgb,((y+t)*width+l)*3,crop,y*cw*3,cw*3);
                var local=ControlVisualTextLines.inspectInterior(cw,ch,crop,model,cancelled);if(local==null)continue;
                ControlVisualGlyphModel scoped=null;boolean contextual=false;
                if(numericModel!=null&&Boolean.TRUE.equals(region.opt("numericContextCandidate"))&&region.optJSONArray("numericContextWitnesses")!=null&&region.getJSONArray("numericContextWitnesses").length()>=3){
                    scoped=numericModel.load(cancelled);if(scoped!=null){var kval=scoped.calibration;
                        if(kval.classes()>=8&&kval.evaluationAccepted()>=10&&kval.evaluationWrong()*100L<=kval.evaluationExamples()){
                            final var scopedModel=scoped;var candidate=ControlVisualTextLines.inspectInterior(cw,ch,crop,stop->scopedModel,cancelled);
                            if(candidate!=null&&candidate.lines().size()==1){var only=candidate.lines().get(0);
                                if(only.admitted()==only.total()&&only.text().matches("[+-]?[0-9]+(?:\\.[0-9]+)?")&&local.lines().stream().noneMatch(v->v.admitted()==v.total()&&!v.text().equals(only.text()))){local=candidate;contextual=true;}
                            }
                        }
                    }
                }
                for(var line:local.lines()){
                    if(line.admitted()<2)continue;var observed=contextual?new ControlVisualTextLines.Line(line.text(),line.tentative(),line.left()+l,line.top()+t,line.right()+l,line.bottom()+t,line.admitted(),line.total(),"observed-column-context-conditioned-numeric",scoped.revision,scoped.calibration.evaluationExamples(),scoped.calibration.evaluationWrong()):new ControlVisualTextLines.Line(line.text(),line.tentative(),line.left()+l,line.top()+t,line.right()+l,line.bottom()+t,line.admitted(),line.total());
                    // Preserve existing exact full readings; prefer only a
                    // stronger original-raster recognition of the same span.
                    boolean found=false;for(int j=0;j<lines.size();j++){var old=lines.get(j);long overlap=(long)Math.max(0,Math.min(old.right(),observed.right())-Math.max(old.left(),observed.left()))*Math.max(0,Math.min(old.bottom(),observed.bottom())-Math.max(old.top(),observed.top()));long a=(long)(old.right()-old.left())*(old.bottom()-old.top()),bb=(long)(observed.right()-observed.left())*(observed.bottom()-observed.top());if(overlap*5<Math.min(a,bb)*4||Math.min(a,bb)*5<Math.max(a,bb)*3)continue;
                     found=true;if(old.admitted()!=old.total()&&observed.admitted()>old.admitted()&&(double)observed.admitted()/observed.total()>=(double)old.admitted()/old.total())lines.set(j,observed);break;
                    }if(!found)lines.add(observed);
                }
            }finally{Arrays.fill(crop,(byte)0);}
        }
        lines.sort(Comparator.comparingInt(ControlVisualTextLines.Line::top).thenComparingInt(ControlVisualTextLines.Line::left));
        return new ControlVisualTextLines.Result(lines,prior.calibration(),prior.modelRevision(),prior.resourceAdmitted(),prior.panels(),prior.interiorRegions());
    }
}
