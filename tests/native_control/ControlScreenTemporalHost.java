package com.asterion.control;
import org.json.*;
import java.util.function.BooleanSupplier;
public final class ControlScreenTemporalHost {
  static void check(boolean v,String m){if(!v)throw new AssertionError(m);}
  static JSONObject row(int x)throws Exception{return new JSONObject().put("text","Target").put("description","").put("bounds",new JSONArray().put(x).put(20).put(x+20).put(40));}
  static JSONObject sample(long t,int x,boolean duplicate)throws Exception{
    JSONArray rows=new JSONArray().put(row(x)); if(duplicate)rows.put(row(x+30));
    return new JSONObject().put("text_regions",rows).put("accessibility",new JSONObject().put("available",true).put("truncated",false))
      .put("pixels",new JSONObject().put("native_width",100).put("native_height",100).put("elapsed_ms",t));
  }
  static class Worker implements ControlScreenTemporal.Worker {
    int calls; boolean bad; JSONObject previous;
    public JSONObject run(JSONObject q,BooleanSupplier stopped)throws Exception{
      calls++; long rev=q.getLong("expectedRevision")+1, frame=q.getLong("frameId"), time=q.getLong("timeMs");
      check(q.getString("operation").equals("cognition.vision.temporal.observe"),"operation");
      check((rev==1&&!q.has("checkpoint"))||(rev>1&&q.getJSONObject("checkpoint").similar(previous)),"checkpoint chain");
      JSONArray box=q.getJSONArray("observations").getJSONObject(0).getJSONArray("bbox");
      check(box.getDouble(0)>=0&&box.getDouble(2)<=1,"normalized bounds");
      JSONObject value=new JSONObject().put("streamId",q.getString("streamId")).put("revision",rev).put("frameId",frame).put("timeMs",time);
      previous=new JSONObject().put("digest","test-only").put("value",value);
      JSONObject event=new JSONObject().put("kind",rev==1?"started":"associated").put("trackId",1).put("observationIndex",0).put("moved",rev>1);
      return new JSONObject().put("revision",bad?rev+1:rev).put("frameId",frame).put("checkpoint",previous)
        .put("events",new JSONArray().put(event)).put("sceneTruthEstablished",false).put("requiresHostSerialization",true);
    }
  }
  public static void main(String[] args)throws Exception{
    BooleanSupplier live=()->false; Worker w=new Worker(); ControlScreenTemporal t=new ControlScreenTemporal();
    t.accept(sample(100,10,false),"Target",w,live); check(w.calls==1&&t.motionText().isEmpty(),"first observation");
    t.accept(sample(200,12,false),"Target",w,live); check(w.calls==2&&!t.motionText().isEmpty(),"associated movement");
    t.accept(sample(300,13,true),"Target",w,live); check(t.motionText().isEmpty(),"ambiguous target");
    t.restart(); t.accept(sample(400,10,false),"Target",w,live); check(w.calls==4&&t.motionText().isEmpty(),"scroll reset");
    w.bad=true; t.accept(sample(500,12,false),"Target",w,live); int n=w.calls;
    t.accept(sample(600,14,false),"Target",w,live); check(w.calls==n&&t.motionText().isEmpty(),"bad revision retired");
    Worker w2=new Worker(); ControlScreenTemporal u=new ControlScreenTemporal(); JSONObject truncated=sample(100,10,false);
    truncated.getJSONObject("accessibility").put("truncated",true); u.accept(truncated,"Target",w2,live);
    u.accept(sample(200,10,false),"Target",w2,live); check(w2.calls==0,"truncated sample retired");
    ControlScreenTemporal c=new ControlScreenTemporal(); java.util.concurrent.atomic.AtomicBoolean stop=new java.util.concurrent.atomic.AtomicBoolean();
    Worker w3=new Worker(); boolean interrupted=false;
    try{c.accept(sample(100,10,false),"Target",(q,s)->{JSONObject out=w3.run(q,s); stop.set(true); return out;},stop::get);}
    catch(InterruptedException expected){interrupted=true;} check(interrupted&&c.motionText().isEmpty(),"cancellation after worker");
    stop.set(false); c.accept(sample(200,10,false),"Target",w3,stop::get); check(w3.calls==1,"cancelled state retired");
    System.out.println("Temporal host contract passed");
  }
}