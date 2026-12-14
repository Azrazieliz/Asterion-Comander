package com.asterion.control;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import org.json.JSONArray;
import org.json.JSONObject;

/** Controlled native responses test the actual Java transport, never native semantics. */
public final class EH01ObservationPublicationTest {
    private static int cases;
    private static void require(boolean valid,String message){if(!valid)throw new AssertionError(message);}
    private static final NativeObservationTransport.Source FRAME =
        new NativeObservationTransport.Source("development-tile",1,1000,4,4,8,8);
    private static final long MEMORY=4L<<20;
    private static final class Fixture {
        final ArrayList<int[]> buffers=new ArrayList<>();
        final ArrayList<JSONArray> arrays=new ArrayList<>();
        final ArrayList<JSONObject> requests=new ArrayList<>();
        int[] read(int x,int y,int w,int h){int[] rgb=new int[w*h*3];Arrays.fill(rgb,123);buffers.add(rgb);return rgb;}
        JSONObject echo(JSONObject request)throws Exception{
            requests.add(request);JSONArray rgb=request.getJSONArray("rgb");arrays.add(rgb);
            JSONObject source=new JSONObject(request.getJSONObject("source").toString());
            int[] values=new int[rgb.length()];for(int i=0;i<values.length;i++)values[i]=rgb.getInt(i);
            source.put("pixelSha256",NativeObservationTransport.pixelDigest(source.getInt("width"),source.getInt("height"),values))
                .put("ageMs",source.getLong("nowElapsedMs")-source.getLong("capturedElapsedMs"));
            return new JSONObject().put("schema","asterion.control.visual-tile/1").put("source",source)
                .put("tile",new JSONObject(request.getJSONObject("tile").toString())).put("regions",new JSONArray())
                .put("rawPixelsRetained",false).put("ocrAvailable",false).put("actionsAuthorized",false);
        }
        void cleared(){
            for(int[] b:buffers)for(int v:b)require(v==0,"Tile buffer retained");
            for(JSONArray a:arrays)require(a.length()==0,"Tile array retained");
            for(JSONObject q:requests)require(!q.has("rgb"),"Tile request retained raw RGB");
        }
    }
    private static void freshPublication()throws Exception{
        Fixture f=new Fixture();AtomicBoolean nativeDone=new AtomicBoolean();AtomicInteger after=new AtomicInteger();
        JSONObject r=NativeObservationTransport.observeTiles(FRAME,f::read,()->true,
            ()->nativeDone.get()&&after.incrementAndGet()>2?3500:1100,
            q->{JSONObject result=f.echo(q);nativeDone.set(true);return result;},MEMORY);
        require(!r.getBoolean("available")||r.getJSONObject("source").getLong("nowElapsedMs")<3500,
            "Published tiled observation after final freshness check with stale timestamp");
        f.cleared();cases++;
    }
    private static void revokeBeforeNative()throws Exception{
        Fixture f=new Fixture();AtomicInteger checks=new AtomicInteger();
        JSONObject r=NativeObservationTransport.observeTiles(FRAME,f::read,()->checks.incrementAndGet()<4,()->1100,f::echo,MEMORY);
        require(!r.getBoolean("available")&&f.requests.isEmpty(),"Revocation at final dispatch gate reached native call");
        f.cleared();cases++;
    }
    private static void mutableGeometry()throws Exception{
        Fixture f=new Fixture();JSONObject r=NativeObservationTransport.observeTiles(FRAME,f::read,()->true,()->1100,
            q->{q.getJSONObject("tile").put("left",99);return f.echo(q);},MEMORY);
        require(!r.getBoolean("available")&&r.getInt("processedTiles")==0,"Mutated request became geometry authority");
        f.cleared();cases++;
    }
    private static void invalidSources()throws Exception{
        for(var invalid:new NativeObservationTransport.Source[]{
            new NativeObservationTransport.Source("",1,1000,4,4,8,8),
            new NativeObservationTransport.Source("invalid",0,1000,4,4,8,8),
            new NativeObservationTransport.Source("invalid",1,-1,4,4,8,8)}){
            Fixture f=new Fixture();boolean rejected=false;
            try{NativeObservationTransport.observeTiles(invalid,f::read,()->true,()->1100,f::echo,MEMORY);}
            catch(IllegalArgumentException expected){rejected=true;}
            require(rejected&&f.buffers.isEmpty(),"Invalid source read pixels");cases++;
        }
    }
    private static void unsupportedClaims()throws Exception{
        for(String field:new String[]{"actionsAuthorized","ocrAvailable","rawPixelsRetained"}){
            Fixture f=new Fixture();JSONObject r=NativeObservationTransport.observeTiles(FRAME,f::read,()->true,()->1100,
                q->f.echo(q).put(field,true),MEMORY);
            require(!r.getBoolean("available")&&r.getInt("processedTiles")==0,"Unsupported tile claim accepted: "+field);
            f.cleared();cases++;
        }
        Fixture f=new Fixture();JSONObject r=NativeObservationTransport.observeTiles(FRAME,f::read,()->true,()->1100,
            q->f.echo(q).put("rgb",new JSONArray().put(123)),MEMORY);
        require(!r.getBoolean("available")&&r.getInt("processedTiles")==0,"Raw RGB result was retained");
        f.cleared();cases++;
    }
    public static void main(String[] args)throws Exception{
        freshPublication();revokeBeforeNative();mutableGeometry();invalidSources();unsupportedClaims();
        System.out.println("EH01 tiled observation publication checks passed: "+cases+"; native_semantics=controlled_double; sensors=false; Android=false");
    }
}
