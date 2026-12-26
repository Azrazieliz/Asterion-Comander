package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;

/** Host projection of existing visible, separately consented aggregate pixel
 * tracking, never a new capture, recording, OCR, or external action. */
final class ControlScreenTrackingEvidence {
    private static String hash(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    private static boolean pin(String p){return p!=null&&p.matches("[a-f0-9]{64}");}
    static JSONObject source(JSONObject timeline,String originalRoot,long frozenElapsed)throws Exception{
        JSONObject body=new JSONObject(timeline.toString()).put("reviewedFrozenOriginalRasterRoot",originalRoot).put("actualFrozenPreviewElapsedMs",frozenElapsed);
        String text=body.toString(),revision=hash(text),root="reviewed-screen-tracker:"+revision;
        JSONObject fact=new JSONObject().put("id",root+":actual-consented-aggregate-timeline").put("atom",new JSONObject().put("predicate","preview_consented_aggregate_source_timeline").put("arguments",new JSONArray().put(root).put(body)).put("negative",false)).put("epistemic","observed").put("sources",new JSONArray().put(root));
        JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",revision).put("kind","local-preview-temporal-measurement").put("text",text).put("facts",new JSONArray().put(fact));
        if(!valid(source,originalRoot))throw new SecurityException("consented_aggregate_screen_timeline_source");return source;
    }
    static boolean valid(JSONObject source,String originalRoot)throws Exception{
        String root=source.getString("sourceRoot"),revision=source.getString("sourceRevision"),text=source.getString("text");if(!pin(revision)||!root.equals("reviewed-screen-tracker:"+revision)||!revision.equals(source.optString("sourceSha256"))||!revision.equals(hash(text))||!"local-preview-temporal-measurement".equals(source.optString("kind"))||source.has("rules")&&source.getJSONArray("rules").length()!=0||text.length()>65536)return false;
        JSONObject b=new JSONObject(text);if(!"asterion.control.consented-screen-aggregate-timeline/1".equals(b.optString("schema"))||!originalRoot.equals(b.optString("reviewedFrozenOriginalRasterRoot"))||!Boolean.FALSE.equals(b.opt("rawRasterOrAccessibilityHistoryRetained"))||!Boolean.FALSE.equals(b.opt("physicalWorldEventEstablished"))||!Boolean.FALSE.equals(b.opt("newCaptureOrExternalExecutionAuthorized"))||b.optInt("actualSampledGridColumns")!=8||b.optInt("actualSampledGridRows")!=8||b.optInt("actualNativeWidth",0)<1||b.optInt("actualNativeHeight",0)<1)return false;
        long started=b.getLong("actualTrackingStartedElapsedMs"),frozen=b.getLong("actualFrozenPreviewElapsedMs"),prior=-1,last=b.getLong("actualLastMeasuredElapsedMs"),reviewed=b.getLong("actualReviewedFrameElapsedMs");if(started<0||frozen<0||last<=started||reviewed<last||reviewed<frozen||b.getLong("captureGeneration")<0||b.getLong("actualTrackedSampleCount")<2||b.getLong("actualSourceGapCount")<0)return false;
        JSONArray intervals=b.getJSONArray("retainedAggregateIntervals");if(intervals.length()<1||intervals.length()>32)return false;
        for(int i=0;i<intervals.length();i++){JSONObject row=intervals.getJSONObject(i);long a=row.getLong("earlierElapsedMs"),z=row.getLong("laterElapsedMs");if(a<=started||z<=a||(prior!=-1&&a!=prior)||z>last||row.getLong("successfulExtractionWallNs")<0||i==0&&a!=b.getLong("actualFirstRetainedIntervalElapsedMs"))return false;prior=z;boolean comparable=row.getBoolean("actualComparableSampleInterval");if(comparable!=(z-a<ControlScreenContext.FRESH_MS))return false;
            JSONArray tiles=row.getJSONArray("changedTileIndices");if(tiles.length()!=row.getInt("actualChangedTileCount")||tiles.length()>64||!comparable&&tiles.length()!=0)return false;HashSet<Integer> seen=new HashSet<>();for(int j=0;j<tiles.length();j++){int tile=tiles.getInt(j);if(tile<0||tile>=64||!seen.add(tile))return false;}}
        if(prior!=last)return false;JSONArray facts=source.getJSONArray("facts");if(facts.length()!=1)return false;JSONObject f=facts.getJSONObject(0),atom=f.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments"),roots=f.getJSONArray("sources");return (root+":actual-consented-aggregate-timeline").equals(f.optString("id"))&&"observed".equals(f.optString("epistemic"))&&"preview_consented_aggregate_source_timeline".equals(atom.optString("predicate"))&&Boolean.FALSE.equals(atom.opt("negative"))&&args.length()==2&&root.equals(args.optString(0))&&ControlCognitiveTasks.requestSha256(b).equals(ControlCognitiveTasks.requestSha256(args.getJSONObject(1)))&&roots.length()==1&&root.equals(roots.optString(0));
    }
}
