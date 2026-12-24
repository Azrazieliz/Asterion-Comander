package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;
import java.util.function.BooleanSupplier;
/** Ephemeral hypotheses from authorized accessibility samples; never action authority. */
final class ControlScreenTemporal {
    interface Worker { JSONObject run(JSONObject request, BooleanSupplier stopped) throws Exception; }
    private String stream="screen-"+UUID.randomUUID();
    private JSONObject checkpoint;
    private long revision, frame, lastTime, targetTrack;
    private boolean enabled=true, targetMoved;
    void retire(){ checkpoint=null; enabled=false; targetMoved=false; }
    String motionText(){ return targetMoved ? "\nEarlier readings suggest the label shifted; scrolling or layout changes may explain it." : ""; }
    void accept(JSONObject receipt,String target,Worker worker,BooleanSupplier stopped)throws Exception {
        if(!enabled)return;
        if(stopped.getAsBoolean())throw new InterruptedException("screen_temporal_retired");
        try{
            JSONObject access=receipt.getJSONObject("accessibility"), pixels=receipt.getJSONObject("pixels");
            JSONArray rows=receipt.getJSONArray("text_regions");
            int w=pixels.getInt("native_width"), h=pixels.getInt("native_height");
            long now=pixels.getLong("elapsed_ms");
            if(!access.getBoolean("available")||access.getBoolean("truncated")||rows.length()>128||w<=0||h<=0||now<lastTime){retire();return;} if(now==lastTime)return;
            JSONArray observations=new JSONArray();
            int targetIndex=-1, targets=0;
            for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);
                String label=row.getString("text"); if(label.isEmpty())label=row.getString("description");
                JSONArray b=row.getJSONArray("bounds");
                if(label.isEmpty()||b.length()!=4){retire();return;}
                double x1=b.getDouble(0), y1=b.getDouble(1), x2=b.getDouble(2), y2=b.getDouble(3);
                if(!Double.isFinite(x1)||!Double.isFinite(y1)||!Double.isFinite(x2)||!Double.isFinite(y2)||x1<0||y1<0||x2>w||y2>h||x1>=x2||y1>=y2){retire();return;}
                if(label.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>256){retire();return;}
                if(label.equals(target)){targetIndex=i;targets++;}
                JSONArray box=new JSONArray().put(x1/w).put(y1/h).put(x2/w).put(y2/h);
                observations.put(new JSONObject().put("bbox",box).put("label",label).put("kind","accessibility"));
            }
            JSONObject request=new JSONObject().put("operation","cognition.vision.temporal.observe").put("streamId",stream)
                .put("frameId",frame+1).put("timeMs",now).put("expectedRevision",revision).put("observations",observations);
            if(checkpoint!=null)request.put("checkpoint",checkpoint);
            JSONObject result=worker.run(request,stopped);
            if(stopped.getAsBoolean())throw new InterruptedException("screen_temporal_retired");
            if(result==null||result.getLong("revision")!=revision+1||result.getLong("frameId")!=frame+1
                ||result.getBoolean("sceneTruthEstablished")||!result.getBoolean("requiresHostSerialization")){retire();return;}
            JSONObject cp=result.getJSONObject("checkpoint"), value=cp.getJSONObject("value");
            if(cp.getString("digest").isEmpty()||!stream.equals(value.getString("streamId"))||value.getLong("revision")!=revision+1
                ||value.getLong("frameId")!=frame+1||value.getLong("timeMs")!=now){retire();return;}
            JSONArray events=result.getJSONArray("events");
            long nextTrack=0; boolean moved=false; int found=0;
            for(int i=0;i<events.length();i++){
                JSONObject event=events.getJSONObject(i);
                if(targets!=1||event.optInt("observationIndex",-1)!=targetIndex)continue;
                String kind=event.getString("kind");
                if("started".equals(kind)||"associated".equals(kind)){
                    found++; nextTrack=event.getLong("trackId");
                    moved="associated".equals(kind)&&event.optBoolean("moved",false);
                }
            }
            if(found>1||nextTrack<0){retire();return;}
            if(nextTrack==0||targetTrack!=nextTrack)targetMoved=false;
            else if(moved)targetMoved=true;
            targetTrack=nextTrack; checkpoint=cp; revision++; frame++; lastTime=now;
        }catch(InterruptedException e){retire();throw e;}
        catch(Exception unavailable){retire();if(stopped.getAsBoolean())throw new InterruptedException("screen_temporal_retired");}
    }
    void restart(){checkpoint=null; revision=frame=lastTime=targetTrack=0; targetMoved=false; stream="screen-"+UUID.randomUUID();}
}