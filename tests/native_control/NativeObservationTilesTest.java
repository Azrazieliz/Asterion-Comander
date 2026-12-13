package com.asterion.control;
import java.util.ArrayList;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host transport checks; native geometric extraction has separate Rust tests. */
public final class NativeObservationTilesTest {
    private static int assertions;
    private static void check(boolean yes,String why){assertions++;if(!yes)throw new AssertionError(why);}
    private static JSONObject echo(JSONObject request)throws Exception{
        JSONObject source=new JSONObject(request.getJSONObject("source").toString());JSONArray rgb=request.getJSONArray("rgb");
        int[] pixels=new int[rgb.length()];for(int i=0;i<pixels.length;i++)pixels[i]=rgb.getInt(i);
        source.put("pixelSha256",NativeObservationTransport.pixelDigest(source.getInt("width"),source.getInt("height"),pixels));
        source.put("ageMs",source.getLong("nowElapsedMs")-source.getLong("capturedElapsedMs"));
        return new JSONObject().put("schema","asterion.control.visual-tile/1").put("source",source)
            .put("tile",new JSONObject(request.getJSONObject("tile").toString())).put("regions",new JSONArray());
    }
    public static void main(String[] args)throws Exception{
        var source=new NativeObservationTransport.Source("frame-original",4,1000,513,257,1026,514);
        AtomicBoolean valid=new AtomicBoolean(true);AtomicLong now=new AtomicLong(1001);
        ArrayList<int[]> borrowed=new ArrayList<>();ArrayList<JSONObject> requests=new ArrayList<>();
        NativeObservationTransport.TileReader reader=(x,y,w,h)->{int[] pixels=new int[w*h*3];java.util.Arrays.fill(pixels,123);borrowed.add(pixels);return pixels;};
        JSONObject result=NativeObservationTransport.observeTiles(source,reader,valid::get,now::get,q->{requests.add(q);return echo(q);},64L<<20);
        check(result.getBoolean("complete"),"full frame coverage");check(result.getLong("processedPixels")==513L*257,"exact coverage");
        check(result.getInt("processedTiles")==6,"odd raster tiles");
        for(int[] pixels:borrowed)for(int value:pixels)if(value!=0)throw new AssertionError("tile bytes retained");assertions++;
        for(JSONObject q:requests)check(!q.has("rgb"),"request retains RGB");
        check(!result.getBoolean("actionsAuthorized"),"transport became action authority");
        borrowed.clear();requests.clear();
        result=NativeObservationTransport.observeTiles(source,reader,valid::get,now::get,q->{valid.set(false);return echo(q);},64L<<20);
        check(!result.getBoolean("available"),"revoked tile became observation");check(result.getString("reason").contains("revoked"),"revocation reason");
        valid.set(true);now.set(1001);
        result=NativeObservationTransport.observeTiles(source,reader,valid::get,now::get,q->{now.set(4000);return echo(q);},64L<<20);
        check(!result.getBoolean("available"),"stale native result published");
        now.set(1001);
        result=NativeObservationTransport.observeTiles(source,reader,valid::get,now::get,q->{JSONObject r=echo(q);r.getJSONObject("tile").put("left",99);return r;},64L<<20);
        check(!result.getBoolean("complete")&&result.getInt("processedTiles")==0,"repositioned native tile accepted");
        System.out.println("Native tiled observation transport assertions passed: "+assertions);
    }
}
