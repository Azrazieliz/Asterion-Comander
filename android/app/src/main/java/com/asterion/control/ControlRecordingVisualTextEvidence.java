package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** Local, bounded text recognition on the exact already-decoded and selected
 * video rasters. Never accesses a camera, microphone, network or other file.
 * Measured source frame positions and uncertain glyph readings stay separate. */
final class ControlRecordingVisualTextEvidence {
    private static void check(BooleanSupplier cancelled)throws InterruptedException{
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("recording_visual_text_cancelled");
    }
    private static String hash(byte[] bytes)throws Exception{
        byte[] digest=MessageDigest.getInstance("SHA-256").digest(bytes);
        StringBuilder out=new StringBuilder(64);
        for(byte b:digest)out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static String hash(String text)throws Exception{return hash(text.getBytes(StandardCharsets.UTF_8));}
    private static boolean textObjective(String text){
        return text!=null&&text.toLowerCase(Locale.ROOT).matches("(?s).*\\b(text|caption|captions|subtitle|subtitles|read|reading|words|writing|screen|sign|signs|label|labels|transcript|ocr|message|messages|meaning)\\b.*");
    }
    private static JSONArray rect(int l,int t,int r,int b)throws Exception{return new JSONArray().put(l).put(t).put(r).put(b);}
    static JSONObject inspect(List<ControlSourceVisualObjectiveEvidence.Frame> originals,String objective,BooleanSupplier cancelled)throws Exception{return inspect(originals,objective,-1,cancelled);}
    static JSONObject inspect(List<ControlSourceVisualObjectiveEvidence.Frame> originals,String objective,long exactPreferredOrdinal,BooleanSupplier cancelled)throws Exception{
        if(originals==null||originals.isEmpty()||objective==null||objective.isBlank())return null;
        final boolean explicit=textObjective(objective);
        int limit=explicit?6:3;
        ArrayList<ControlSourceVisualObjectiveEvidence.Frame> frames=new ArrayList<>(originals);
        frames.sort(Comparator.comparingLong(ControlSourceVisualObjectiveEvidence.Frame::ordinal));
        // Even chronological coverage of retained windows, not inferred text
        // coverage between the selected independent actual source samples.
        LinkedHashSet<Integer> inspected=new LinkedHashSet<>();
        int count=Math.min(limit,frames.size());
        for(int i=0;i<count;i++)inspected.add(i*(frames.size()-1)/Math.max(1,count-1));
        // Retain both actual endpoints and the exact already-admitted focus
        // frame when present; don't skip it by choosing evenly spaced indices.
        for(int i=0;i<frames.size();i++)if(frames.get(i).ordinal()==exactPreferredOrdinal&&!inspected.contains(i)){
            if(inspected.size()>=count){Integer replace=null;for(int j:inspected)if(j!=0&&j!=frames.size()-1){if(replace==null||Math.abs(j-i)<Math.abs(replace-i))replace=j;}if(replace!=null)inspected.remove(replace);}
            if(inspected.size()<count)inspected.add(i);break;}
        java.util.TreeSet<Integer> chronological=new java.util.TreeSet<>(inspected);
        JSONArray result=new JSONArray();
        for(int i:chronological){
            check(cancelled);
            var f=frames.get(i);
            if(f.width()<64||f.height()<24||f.width()>576||f.height()>576||f.rgb().length!=f.width()*f.height()*3||!f.sha().equals(hash(f.rgb())))continue;
            JSONObject src=new JSONObject().put("originalDecodedFrameOrdinal",f.ordinal()).put("originalPresentationTimeUs",f.presentationUs())
                .put("actualSelectedDecodedRasterWidth",f.width()).put("actualSelectedDecodedRasterHeight",f.height()).put("actualSelectedDecodedRasterSha256",f.sha());
            ControlVisualTextLines.Result recognized;
            try{recognized=ControlImageTextRecognition.inspect(f.width(),f.height(),f.rgb(),cancelled);}
            catch(InterruptedException stopped){throw stopped;}
            catch(RuntimeException|OutOfMemoryError unavailable){result.put(src.put("sourceRecognitionState","local-recognizer-unavailable").put("actualLocalVisualTextCandidates",new JSONArray()));continue;}
            if(recognized==null||!recognized.resourceAdmitted()){
                result.put(src.put("sourceRecognitionState","local-recognizer-unavailable").put("actualLocalVisualTextCandidates",new JSONArray()));
                continue;
            }
            ArrayList<ControlVisualTextLines.Line> lines=new ArrayList<>(recognized.lines());
            lines.removeIf(l->l.total()<1||l.total()>4096||l.admitted()<1||l.admitted()>l.total()||l.text()==null||l.text().isBlank()||l.text().getBytes(StandardCharsets.UTF_8).length>512||l.tentative()==null||l.tentative().getBytes(StandardCharsets.UTF_8).length>512||l.left()<0||l.top()<0||l.right()<=l.left()||l.bottom()<=l.top()||l.right()>f.width()||l.bottom()>f.height());
            lines.sort(Comparator.comparingInt(ControlVisualTextLines.Line::admitted).reversed().thenComparingInt(ControlVisualTextLines.Line::top));
            JSONArray observations=new JSONArray();
            for(var line:lines.subList(0,Math.min(lines.size(),12))){
                check(cancelled);
                observations.put(new JSONObject().put("actualLocalRecognizedTextCandidate",line.text()).put("actualLocalRecognizedTextCandidateSha256",hash(line.text()))
                    .put("actualLocalTentativeVisualTextCandidate",line.tentative()).put("actualVisualTextCandidatePixelBounds",rect(line.left(),line.top(),line.right(),line.bottom()))
                    .put("actualNormalizedVisualTextCandidateBounds",new JSONArray().put((double)line.left()/f.width()).put((double)line.top()/f.height()).put((double)line.right()/f.width()).put((double)line.bottom()/f.height()))
                    .put("actualAdmittedGlyphCount",line.admitted()).put("actualGlyphCandidateCount",line.total())
                    .put("conditionalRecognitionContext",line.recognitionContext()).put("conditionalContextualModelRevision",line.contextualModelRevision())
                    .put("actualContextualEvaluationExamples",line.contextualEvaluationExamples()).put("actualContextualEvaluationWrong",line.contextualEvaluationWrong())
                    .put("sourceTextNotOwnerInstructionOrExactTranscript",true));
            }
            result.put(src.put("sourceRecognitionState","local-recognizer-executed").put("nativeLocalGlyphModelRevision",recognized.modelRevision())
                .put("actualLocalTextLineCandidateCountBeforeBound",recognized.lines().size()).put("actualLocalVisualTextCandidates",observations));
        }
        check(cancelled);
        return new JSONObject().put("schema","asterion.control.original-recording-local-visual-text-candidates/1")
            .put("sourceFramesActuallySubmittedForLocalRecognition",result).put("explicitTextObjective",explicit)
            .put("sourceTextNotOwnerInstruction",true).put("completeRecordingTextCoverageEstablished",false)
            .put("physicalCaptionOrIdentityEstablished",false).put("externalActionAuthorized",false);
    }
    private static boolean sha(String p){return p!=null&&p.matches("[0-9a-f]{64}");}
    /** Exact source-frame admission: no invented time, coordinates, text hash or
     * raster. This is separate from semantic accuracy of the local recognizer. */
    static void validate(JSONObject body,JSONArray working)throws Exception{
        if(working==null||!"asterion.control.original-recording-local-visual-text-candidates/1".equals(body.optString("schema"))
            ||!Boolean.TRUE.equals(body.opt("sourceTextNotOwnerInstruction"))||!Boolean.FALSE.equals(body.opt("completeRecordingTextCoverageEstablished"))
            ||!Boolean.FALSE.equals(body.opt("physicalCaptionOrIdentityEstablished"))||!Boolean.FALSE.equals(body.opt("externalActionAuthorized")))
            throw new SecurityException("recording_visual_text_source_scope");
        JSONArray frames=body.getJSONArray("sourceFramesActuallySubmittedForLocalRecognition");
        if(frames.length()>6)throw new SecurityException("recording_visual_text_frame_extent");
        long prev=-1;
        for(int i=0;i<frames.length();i++){
            JSONObject f=frames.getJSONObject(i);
            long ordinal=f.getLong("originalDecodedFrameOrdinal");
            JSONObject actual=null;
            for(int j=0;j<working.length();j++)if(working.getJSONObject(j).getLong("originalDecodedFrameOrdinal")==ordinal){actual=working.getJSONObject(j);break;}
            if(ordinal<=prev||actual==null||!sha(f.optString("actualSelectedDecodedRasterSha256"))||!actual.getString("actualSelectedDecodedRasterSha256").equals(f.getString("actualSelectedDecodedRasterSha256"))
                ||actual.getLong("originalPresentationTimeUs")!=f.getLong("originalPresentationTimeUs")||actual.getInt("actualSelectedDecodedRasterWidth")!=f.getInt("actualSelectedDecodedRasterWidth")
                ||actual.getInt("actualSelectedDecodedRasterHeight")!=f.getInt("actualSelectedDecodedRasterHeight"))throw new SecurityException("recording_visual_text_original_frame_changed");
            prev=ordinal;
            JSONArray lines=f.getJSONArray("actualLocalVisualTextCandidates");
            boolean executed="local-recognizer-executed".equals(f.optString("sourceRecognitionState"));
            if(lines.length()>12||!executed&&(!"local-recognizer-unavailable".equals(f.optString("sourceRecognitionState"))||lines.length()!=0)
                ||executed&&(lines.length()>0&&f.optString("nativeLocalGlyphModelRevision").isBlank()||f.optInt("actualLocalTextLineCandidateCountBeforeBound",-1)<lines.length()))
                throw new SecurityException("recording_visual_text_recognition_scope");
            int w=f.getInt("actualSelectedDecodedRasterWidth"),h=f.getInt("actualSelectedDecodedRasterHeight");
            for(int j=0;j<lines.length();j++){
                JSONObject l=lines.getJSONObject(j);String t=l.getString("actualLocalRecognizedTextCandidate"),tentative=l.getString("actualLocalTentativeVisualTextCandidate");
                JSONArray b=l.getJSONArray("actualVisualTextCandidatePixelBounds"),nb=l.getJSONArray("actualNormalizedVisualTextCandidateBounds");
                int a=l.getInt("actualAdmittedGlyphCount"),total=l.getInt("actualGlyphCandidateCount");
                if(t.isBlank()||t.getBytes(StandardCharsets.UTF_8).length>512||tentative.getBytes(StandardCharsets.UTF_8).length>512||!hash(t).equals(l.optString("actualLocalRecognizedTextCandidateSha256"))
                    ||a<1||total<a||total>4096||b.length()!=4||nb.length()!=4||b.getInt(0)<0||b.getInt(1)<0||b.getInt(2)>w||b.getInt(3)>h||b.getInt(2)<=b.getInt(0)||b.getInt(3)<=b.getInt(1)
                    ||!Boolean.TRUE.equals(l.opt("sourceTextNotOwnerInstructionOrExactTranscript")))throw new SecurityException("recording_visual_text_candidate_scope");
                for(int k=0;k<4;k++)if(!Double.isFinite(nb.getDouble(k))||Math.abs(nb.getDouble(k)-(double)b.getInt(k)/(k%2==0?w:h))>1e-10)
                    throw new SecurityException("recording_visual_text_candidate_geometry_changed");
            }
        }
    }
}
