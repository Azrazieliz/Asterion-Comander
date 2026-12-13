package com.asterion.control;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;
import org.json.JSONArray;
import org.json.JSONObject;

/** Execute independently supplied inert rasters through the real Java/JNI
 * observation path. Expected layouts are deliberately not passed to this JVM.
 * Output observations are evaluated by a separate checker, never by native code.
 */
public final class ControlDocumentJniProbe {
    private static int checks;
    private static void require(boolean value, String message) {
        checks++; if (!value) throw new AssertionError(message);
    }
    private static NativeObservationTransport.Source source(JSONObject request) {
        JSONObject s=request.getJSONObject("source");
        return new NativeObservationTransport.Source(s.getString("sourceId"),s.getLong("generation"),
            s.getLong("capturedElapsedMs"),s.getInt("width"),s.getInt("height"),
            s.getInt("nativeWidth"),s.getInt("nativeHeight"));
    }
    private static int[] pixels(JSONObject request) {
        JSONArray a=request.getJSONArray("rgb");int[] p=new int[a.length()];
        for(int i=0;i<p.length;i++)p[i]=a.getInt(i);
        return p;
    }
    private static void unavailableWithoutAnnotation(JSONObject result,String reason) {
        require(!result.getBoolean("available"),"A denied document observation became available");
        require(result.getString("reason").equals(reason),"Wrong lifecycle refusal: "+result);
        require(!result.has("query")&&!result.has("document"),"Late document annotation survived revocation");
    }
    private static void lifecycle(JSONObject request) throws Exception {
        var source=source(request);int[] p=pixels(request);
        var query=new JSONObject().put("kind","cell").put("row",1).put("column",1);
        var grant=new AtomicBoolean(true);var clock=new AtomicLong(request.getJSONObject("source").getLong("nowElapsedMs"));
        var revoked=NativeObservationTransport.observe(source,p,query,()->false,clock::get,q->{
            throw new AssertionError("Revoked raster reached JNI");
        });
        unavailableWithoutAnnotation(revoked,"observation_authority_revoked");
        var stale=NativeObservationTransport.observe(source,p,query,grant::get,()->source.capturedElapsedMs()+2500,q->{
            throw new AssertionError("Expired raster reached JNI");
        });
        unavailableWithoutAnnotation(stale,"stale_or_future_observation");
        var late=NativeObservationTransport.observe(source,p,query,grant::get,clock::get,q->{
            JSONObject actual=NativeControlKernel.callPerceptionHost(q);grant.set(false);return actual;
        });
        unavailableWithoutAnnotation(late,"observation_authority_revoked");
        grant.set(true);
        var expired=NativeObservationTransport.observe(source,p,query,grant::get,clock::get,q->{
            JSONObject actual=NativeControlKernel.callPerceptionHost(q);clock.set(source.capturedElapsedMs()+2500);return actual;
        });
        unavailableWithoutAnnotation(expired,"stale_or_future_observation");
        clock.set(source.capturedElapsedMs()+1);
        var substituted=NativeObservationTransport.observe(source,p,query,grant::get,clock::get,q->{
            JSONObject actual=NativeControlKernel.callPerceptionHost(q);
            actual.getJSONObject("source").put("generation",source.generation()+1);return actual;
        });
        unavailableWithoutAnnotation(substituted,"native_source_identity_mismatch");
        for (JSONObject bad:new JSONObject[]{
                new JSONObject().put("kind","cell").put("row",0).put("column",1),
                new JSONObject().put("kind","cell").put("row",1).put("column",1).put("tableIndex",-1),
                new JSONObject().put("kind","cell").put("row","1").put("column",1)}) {
            boolean rejected=false;
            try { NativeObservationTransport.observe(source,p,bad,grant::get,clock::get,q->{
                throw new AssertionError("Malformed query reached JNI");
            }); } catch(IllegalArgumentException expected) { rejected=true; }
            require(rejected,"Malformed document query was coerced");
        }
        Arrays.fill(p,0);
    }
    public static void main(String[] args) throws Exception {
        if(args.length!=1)throw new IllegalArgumentException("One independently authored inputs JSON is required");
        Path inputs=Path.of(args[0]);
        if(Files.size(inputs)>64L*1024*1024)throw new IllegalArgumentException("Fixture input exceeds bounded harness size");
        JSONObject fixture=new JSONObject(Files.readString(inputs));
        JSONArray cases=fixture.getJSONArray("cases");
        if(cases.isEmpty()||cases.length()>64)throw new IllegalArgumentException("1..64 independent input cases required");
        require(NativeControlKernel.available(),"Actual native shared library unavailable");
        JSONObject identity=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
        JSONArray observations=new JSONArray();JSONObject lifecycleInput=null;
        for(int i=0;i<cases.length();i++) {
            JSONObject row=cases.getJSONObject(i),request=row.getJSONObject("request");
            require(request.getString("operation").equals("perception.layout"),"Unexpected fixture operation");
            var source=source(request);int[] p=pixels(request);long now=request.getJSONObject("source").getLong("nowElapsedMs");
            var query=request.optJSONObject("query");
            if(query==null)query=new JSONObject().put("kind","table_summary");
            long start=System.nanoTime();
            JSONObject actual=NativeObservationTransport.observe(source,p,query,()->true,()->now,NativeControlKernel::callPerceptionHost);
            long elapsed=(System.nanoTime()-start)/1000;
            if(actual.has("source")) {
                require(actual.getJSONObject("source").getString("pixelSha256").equals(
                    NativeObservationTransport.pixelDigest(source.width(),source.height(),p)),"Native source bytes changed");
                require(!actual.getBoolean("ocrAvailable"),"Document structure claimed OCR");
                require(!actual.getJSONObject("hostTransport").getBoolean("actionAuthorized"),"Document inference granted action");
                if(actual.optJSONObject("document")!=null&&actual.getJSONObject("document").getBoolean("available")&&lifecycleInput==null)
                    lifecycleInput=request;
            }
            observations.put(new JSONObject().put("id",row.getString("id")).put("elapsedMicros",elapsed).put("result",actual));
            Arrays.fill(p,0);
        }
        require(lifecycleInput!=null,"At least one actual supported table is required to exercise late annotation rejection");
        lifecycle(lifecycleInput);
        System.out.println(new JSONObject().put("schema","asterion.control.document-jni-probe/1")
            .put("ok",true).put("transportChecks",checks).put("observations",observations)
            .put("actualProductionJni",true).put("nativeEngineDouble",false)
            .put("nativeBuild",new JSONObject().put("controlSourceRevision",identity.get("controlSourceRevision"))
                .put("sourceDirtyAtBuild",identity.get("sourceDirtyAtBuild")).put("host",identity.get("host")))
            .put("expectedLayoutsSuppliedToNative",false).put("independentLayoutEvaluation","separate checker required")
            .put("nativeOcrVerified",false).put("physicalCapture",false).put("targetDeviceTested",false)
            .put("captureAuthority","controlled callbacks over inert fixture rasters"));
    }
}
