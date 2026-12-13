package com.asterion.control;

import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host transport tests; native semantic results here are explicit controlled doubles. */
public final class NativeObservationTransportTest {
    private static int checks;
    private static void require(boolean value,String reason) {
        checks++;if(!value)throw new AssertionError(reason);
    }
    private static NativeObservationTransport.Source source() {
        return new NativeObservationTransport.Source("fixture:independent-layout",7,1000,2,2,200,200);
    }
    private static int[] rgb() {return new int[]{255,0,0,0,255,0,0,0,255,255,255,255};}
    private static final class NativeDouble implements NativeObservationTransport.NativeCall {
        int calls;
        JSONObject keptRequest;
        JSONArray keptPixels;
        java.util.function.Consumer<JSONObject> modify = result -> {};
        Runnable during = () -> {};
        boolean fail;
        @Override public JSONObject call(JSONObject request)throws Exception {
            calls++;keptRequest=request;keptPixels=request.getJSONArray("rgb");
            JSONObject src=new JSONObject(request.getJSONObject("source").toString());
            src.put("ageMs",src.getLong("nowElapsedMs")-src.getLong("capturedElapsedMs"))
                .put("pixelDigestEncoding","sha256(le32(width)||le32(height)||row_major_rgb8)");
            int[] values=new int[keptPixels.length()];
            for(int i=0;i<values.length;i++)values[i]=keptPixels.getInt(i);
            src.put("pixelSha256",NativeObservationTransport.pixelDigest(src.getInt("width"),src.getInt("height"),values));
            JSONObject result=new JSONObject().put("schema","asterion.control.pixel-layout/1")
                .put("available",true).put("source",src).put("ocrAvailable",false)
                .put("regions",new JSONArray().put(new JSONObject().put("id",1)))
                .put("relations",new JSONArray());
            during.run();modify.accept(result);
            if(fail)throw new IllegalStateException("controlled native failure");
            return result;
        }
    }
    private static void cleared(NativeDouble nativeCall) {
        require(!nativeCall.keptRequest.has("rgb")&&nativeCall.keptPixels.length()==0,
            "Native call retained raw RGB through diagnostic references");
    }
    private static void denied(JSONObject result,String reason) throws Exception {
        require(!result.getBoolean("available")&&result.getString("reason").equals(reason),"Wrong abstention: "+result);
        require(result.getJSONArray("regions").length()==0&&!result.getBoolean("ocrAvailable"),"Abstention returned confident facts");
    }
    private static void normalAndHash()throws Exception {
        int[] original=rgb();NativeDouble nativeCall=new NativeDouble();
        JSONObject result=NativeObservationTransport.observe(source(),original,()->true,()->1100,nativeCall);
        require(result.getBoolean("available")&&nativeCall.calls==1,"Authorized raster did not reach native transport");
        require(result.getJSONObject("source").getString("sourceId").equals(source().sourceId()),"Source identity changed");
        JSONObject transport=result.getJSONObject("hostTransport");
        require(transport.getBoolean("authorizationRechecked")&&!transport.getBoolean("rawPixelsRetained")
            &&!transport.getBoolean("actionAuthorized")&&transport.getString("textSource").equals("none"),"Transport authority/retention inflation");
        require(original[0]==255&&original[1]==0,"Borrowed input raster was changed");cleared(nativeCall);
        require(NativeObservationTransport.pixelDigest(1,1,new int[]{255,0,0}).equals(
            "6bc35aca88fed50309b5004d73488ebeeb5f2c852d6672bde2bc4e949896be3f"),"Pixel identity does not use LE32 width/height plus RGB8 bytes");
    }
    private static void revocationAndFreshness()throws Exception {
        NativeDouble nativeCall=new NativeDouble();
        denied(NativeObservationTransport.observe(source(),rgb(),()->false,()->1100,nativeCall),"observation_authority_revoked");
        require(nativeCall.calls==0,"Revoked source reached native computation");
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->3500,nativeCall),"stale_or_future_observation");
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->999,nativeCall),"stale_or_future_observation");
        require(nativeCall.calls==0,"Expired/future source reached native computation");
        AtomicBoolean permission=new AtomicBoolean(true);nativeCall.during=()->permission.set(false);
        denied(NativeObservationTransport.observe(source(),rgb(),permission::get,()->1100,nativeCall),"observation_authority_revoked");
        require(nativeCall.calls==1,"During-call revocation fixture did not run native call");cleared(nativeCall);
        NativeDouble slow=new NativeDouble();AtomicLong clock=new AtomicLong(1000);slow.during=()->clock.set(3500);
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,clock::get,slow),"stale_or_future_observation");cleared(slow);
        AtomicLong reads=new AtomicLong();NativeDouble publication=new NativeDouble();
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->reads.incrementAndGet()<4?1100:3500,publication),
            "stale_or_future_observation");cleared(publication);
        NativeDouble unknown=new NativeDouble();
        denied(NativeObservationTransport.observe(source(),rgb(),()->{throw new IllegalStateException();},()->1000,unknown),"observation_authority_unavailable");
        require(unknown.calls==0,"Unverified grant reached native computation");
    }
    private static void wrongIdentityAndFailure()throws Exception {
        for(String field:new String[]{"sourceId","generation","capturedElapsedMs","nowElapsedMs","ageMs","width","height","nativeWidth","nativeHeight","pixelSha256","pixelDigestEncoding"}) {
            NativeDouble changed=new NativeDouble();
            changed.modify=result->{try{
                JSONObject src=result.getJSONObject("source");Object old=src.get(field);
                src.put(field,old instanceof String?"different":((Number)old).longValue()+1);
            }catch(Exception e){throw new RuntimeException(e);}};
            denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->1100,changed),"native_source_identity_mismatch");
            cleared(changed);
        }
        NativeDouble malformed=new NativeDouble();
        malformed.modify=result->{try{result.getJSONObject("source").put("generation","7");}catch(Exception e){throw new RuntimeException(e);}};
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->1100,malformed),"native_source_identity_mismatch");cleared(malformed);
        NativeDouble schema=new NativeDouble();schema.modify=result->{try{result.put("schema","unknown-native-schema/999");}catch(Exception e){throw new RuntimeException(e);}};
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->1100,schema),"native_source_identity_mismatch");cleared(schema);
        NativeDouble ocr=new NativeDouble();ocr.modify=result->{try{result.put("ocrAvailable",true);}catch(Exception e){throw new RuntimeException(e);}};
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->1100,ocr),"unsupported_native_ocr_claim");cleared(ocr);
        NativeDouble failed=new NativeDouble();failed.fail=true;
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->1100,failed),"native_perception_unavailable");cleared(failed);
        NativeDouble ambiguous=new NativeDouble();ambiguous.modify=result->{try{
            result.put("available",false).put("reason","ambiguous_fixture").put("regions",new JSONArray());
        }catch(Exception e){throw new RuntimeException(e);}};
        denied(NativeObservationTransport.observe(source(),rgb(),()->true,()->1100,ambiguous),"ambiguous_fixture");cleared(ambiguous);
    }
    private static void invalidFramesAndQueries()throws Exception {
        NativeDouble nativeCall=new NativeDouble();
        for(int[] invalid:new int[][]{new int[0],new int[11],new int[13],new int[]{256,0,0,0,0,0,0,0,0,0,0,0},new int[]{-1,0,0,0,0,0,0,0,0,0,0,0}}) {
            boolean rejected=false;
            try{NativeObservationTransport.observe(source(),invalid,()->true,()->1100,nativeCall);}catch(IllegalArgumentException expected){rejected=true;}
            require(rejected,"Malformed RGB raster was admitted");
        }
        boolean oversize=false;
        try{NativeObservationTransport.observe(new NativeObservationTransport.Source("large",1,1000,257,256,257,256),
            new int[257*256*3],()->true,()->1100,nativeCall);}catch(IllegalArgumentException expected){oversize=true;}
        require(oversize&&nativeCall.calls==0,"Raster budget was exceeded");
        JSONObject query=new JSONObject().put("kind","at").put("x",12).put("y",17).put("unrelated_private","must not pass");
        NativeObservationTransport.observe(source(),rgb(),query,()->true,()->1100,nativeCall);
        JSONObject sent=nativeCall.keptRequest.getJSONObject("query");
        require(sent.length()==3&&sent.getInt("x")==12&&sent.getInt("y")==17,"Bounded query identity changed or leaked fields");
        cleared(nativeCall);
        for(JSONObject invalid:new JSONObject[]{new JSONObject().put("kind","shell"),new JSONObject().put("kind","at").put("x",1.5).put("y",2)}) {
            boolean rejected=false;
            try{NativeObservationTransport.observe(source(),rgb(),invalid,()->true,()->1100,nativeCall);}catch(IllegalArgumentException expected){rejected=true;}
            require(rejected,"Invalid observation query was forwarded");
        }
    }
    private static void priorDescriptorIsBoundedAndDetached()throws Exception {
        NativeDouble first=new NativeDouble();
        JSONObject original=NativeObservationTransport.observe(source(),rgb(),()->true,()->1000,first);
        JSONObject previous=new JSONObject().put("schema","asterion.control.pixel-layout-descriptor/1")
            .put("source",original.getJSONObject("source")).put("regions",original.getJSONArray("regions"))
            .put("rgb",new JSONArray().put(99));
        previous.getJSONObject("source").put("pixels",new JSONArray().put(88));
        previous.getJSONArray("regions").getJSONObject(0).put("raw_pixels",new JSONArray().put(77));
        NativeDouble next=new NativeDouble();
        NativeObservationTransport.Source current=new NativeObservationTransport.Source("fixture:next",7,1200,2,2,200,200);
        NativeObservationTransport.observe(current,rgb(),null,previous,()->true,()->1201,next);
        JSONObject sent=next.keptRequest.getJSONObject("previous");
        require(!sent.has("rgb")&&!sent.getJSONObject("source").has("pixels")
            &&!sent.getJSONArray("regions").getJSONObject(0).has("raw_pixels"),"Previous transport carried raw-history fields");
        require(sent.getJSONObject("source").getLong("capturedElapsedMs")==1000
            &&sent.getJSONObject("source").getLong("nowElapsedMs")==1000,"Previous descriptor clock was refreshed");
        sent.getJSONObject("source").put("sourceId","mutated native request");
        require(previous.getJSONObject("source").getString("sourceId").equals(source().sourceId()),"Native request changed retained descriptor");
        cleared(next);
    }
    public static void main(String[] args)throws Exception {
        normalAndHash();revocationAndFreshness();wrongIdentityAndFailure();invalidFramesAndQueries();priorDescriptorIsBoundedAndDetached();
        System.out.println("PASS native_observation_transport checks="+checks+"; native_semantics=controlled_double; sensors=false; Android=false");
    }
}
