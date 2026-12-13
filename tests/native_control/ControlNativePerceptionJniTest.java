package com.asterion.control;

import java.util.Arrays;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;
import org.json.JSONArray;
import org.json.JSONObject;

/** Independently authored inert rasters through the production Java/JNI path.
 * No screen/device is captured and no supplied text is treated as pixel OCR. */
public final class ControlNativePerceptionJniTest {
    private static int checks;
    private static final JSONArray measurements = new JSONArray();
    private static void require(boolean value, String message) {
        checks++; if (!value) throw new AssertionError(message);
    }
    private interface Checked { void run() throws Exception; }
    private static void rejects(String code, Checked action) throws Exception {
        boolean rejected = false;
        try { action.run(); } catch (IllegalStateException expected) { rejected = expected.getMessage().contains(code); }
        require(rejected, "Expected explicit native rejection " + code);
    }
    private static int[] raster(int width, int height, int red, int green, int blue) {
        int[] pixels = new int[width * height * 3];
        for (int i = 0; i < pixels.length; i += 3) { pixels[i] = red; pixels[i+1] = green; pixels[i+2] = blue; }
        return pixels;
    }
    private static void rectangle(int[] pixels, int width, int x0, int y0, int x1, int y1, int r, int g, int b) {
        for (int y = y0; y < y1; y++) for (int x = x0; x < x1; x++) {
            int i = 3 * (y * width + x); pixels[i] = r; pixels[i+1] = g; pixels[i+2] = b;
        }
    }
    private static int[] landscape(boolean moved) {
        int[] pixels = raster(96, 72, 249, 249, 249);
        rectangle(pixels, 96, 8, 6, 50, 14, 40, 60, 130);
        rectangle(pixels, 96, 8, 24, 34, 44, 20, 50, 80);
        if (moved) rectangle(pixels, 96, 56, 32, 82, 50, 180, 40, 40);
        else rectangle(pixels, 96, 58, 22, 84, 40, 180, 40, 40);
        rectangle(pixels, 96, 12, 56, 76, 64, 30, 100, 30);
        return pixels;
    }
    private static NativeObservationTransport.Source source(String id, long generation, long captured, int width, int height) {
        return new NativeObservationTransport.Source(id, generation, captured, width, height, width*2, height*2);
    }
    private static JSONObject query(String kind, int x, int y) throws Exception {
        return new JSONObject().put("kind", kind).put("x", x).put("y", y);
    }
    private static JSONObject observe(NativeObservationTransport.Source source, int[] pixels,
            JSONObject query, AtomicBoolean grant, AtomicLong clock) throws Exception {
        return NativeObservationTransport.observe(source, pixels, query, grant::get, clock::get,
            NativeControlKernel::callPerceptionHost);
    }
    private static JSONObject directRequest(NativeObservationTransport.Source s, int[] pixels, long now) throws Exception {
        return new JSONObject().put("operation", "perception.layout").put("rgb", new JSONArray(pixels))
            .put("source", new JSONObject().put("sourceId", s.sourceId()).put("generation", s.generation())
                .put("capturedElapsedMs", s.capturedElapsedMs()).put("nowElapsedMs", now)
                .put("width", s.width()).put("height", s.height())
                .put("nativeWidth", s.nativeWidth()).put("nativeHeight", s.nativeHeight()));
    }
    private static JSONObject geometryTask() throws Exception {
        AtomicBoolean grant = new AtomicBoolean(true); AtomicLong clock = new AtomicLong(1100);
        int[] pixels = landscape(false);
        long start = System.nanoTime();
        JSONObject observed = observe(source("inert:root-landscape-A", 7, 1000, 96, 72), pixels,
            query("above", 50, 120), grant, clock);
        long micros = (System.nanoTime() - start) / 1000;
        require(observed.getBoolean("available"), "Actual JNI did not detect supported contrasting regions");
        require(observed.getJSONArray("regions").length() == 4, "Independent four-region layout count");
        JSONObject answer = observed.getJSONObject("query");
        require(answer.getBoolean("available") && answer.getInt("count") == 3, "Spatial question must use three actual regions above footer");
        require(answer.getJSONArray("evidenceIds").length() == 3 && !answer.getBoolean("textContentRead"), "Answer must cite regions without inventing read text");
        require(!observed.getBoolean("ocrAvailable") && !observed.getJSONObject("hostTransport").getBoolean("actionAuthorized"), "Observation granted OCR/actions");
        require(observed.getJSONObject("source").getString("pixelSha256").equals(NativeObservationTransport.pixelDigest(96,72,pixels)), "Independent decoded-pixel digest changed");
        JSONArray boxes = observed.getJSONArray("regions");
        require(boxes.getJSONObject(0).getJSONArray("bounds").toString().equals("[8,6,50,14]"), "Title contrast bounds did not come from actual pixels");
        require(boxes.getJSONObject(3).getJSONArray("nativeBounds").toString().equals("[24,112,152,128]"), "Native-coordinate scaling is not exact");
        measurements.put(new JSONObject().put("case", "independent_spatial_question")
            .put("elapsedMicros", micros).put("question", "How many contrasting regions lie entirely above the selected lower region?")
            .put("answer", answer).put("source", observed.getJSONObject("source"))
            .put("nativeRegionCount", boxes.length()).put("physicalCapture", false));
        Arrays.fill(pixels,0);
        return observed;
    }
    private static void changedGeometry(JSONObject previous) throws Exception {
        int[] pixels = landscape(true);
        JSONObject request = directRequest(source("inert:root-landscape-B", 7, 1200, 96, 72), pixels, 1300)
            .put("previous", previous.getJSONObject("descriptor"));
        JSONObject result = NativeControlKernel.callPerceptionHost(request);
        JSONObject changes = result.getJSONObject("changes");
        require(changes.getBoolean("available") && changes.getBoolean("sourcePixelsChanged"), "Actual changed raster not compared");
        JSONArray matched = changes.getJSONArray("matched"); int moved = 0;
        for (int i=0;i<matched.length();i++) if (matched.getJSONObject(i).getString("state").equals("moved_geometry")) moved++;
        require(moved == 1, "Exactly one independently moved component must be supported");
        require(!changes.getBoolean("objectIdentityEstablished"), "Geometric match invented persistent object identity");
        request.getJSONObject("source").put("generation",8);
        JSONObject next = NativeControlKernel.callPerceptionHost(request);
        require(!next.getJSONObject("changes").getBoolean("available"), "Source-generation replacement crossed descriptor history");
        measurements.put(new JSONObject().put("case", "changed_layout").put("changes", changes));
        Arrays.fill(pixels,0); request.remove("rgb");
    }
    private static void unrelatedLayout() throws Exception {
        int[] pixels = raster(72, 96, 238, 242, 230);
        rectangle(pixels,72,8,7,30,18,30,90,120);
        rectangle(pixels,72,43,9,65,21,120,70,30);
        rectangle(pixels,72,20,36,55,50,80,40,110);
        rectangle(pixels,72,7,70,22,84,20,100,45);
        rectangle(pixels,72,45,73,62,90,160,20,20);
        long started=System.nanoTime();
        JSONObject result = observe(source("inert:root-portrait-C",11,2000,72,96),pixels,query("above",50,80),
            new AtomicBoolean(true),new AtomicLong(2001));
        require(result.getJSONArray("regions").length()==5, "Unseen portrait layout collapsed to prior fixture");
        require(result.getJSONObject("query").getInt("count")==2, "Changed-layout spatial answer incorrect");
        JSONObject missing = observe(source("inert:root-portrait-C",11,2000,72,96),pixels,query("at",0,0),
            new AtomicBoolean(true),new AtomicLong(2002));
        require(!missing.getJSONObject("query").getBoolean("available"), "Blank coordinate invented an anchor");
        measurements.put(new JSONObject().put("case","unrelated_portrait_layout")
            .put("elapsedMicros",(System.nanoTime()-started)/1000).put("source",result.getJSONObject("source"))
            .put("query",result.getJSONObject("query")));
        Arrays.fill(pixels,0);
    }
    private static void refusals() throws Exception {
        int[] pixels=landscape(false); var source=source("inert:negative",2,1000,96,72);
        AtomicBoolean grant=new AtomicBoolean(true); AtomicLong clock=new AtomicLong(1100);
        JSONObject revoked = observe(source,pixels,null,new AtomicBoolean(false),clock);
        require(!revoked.getBoolean("available"),"Revoked input reached a confident observation");
        JSONObject late = NativeObservationTransport.observe(source,pixels,grant::get,clock::get,request->{
            JSONObject actual=NativeControlKernel.callPerceptionHost(request);grant.set(false);return actual;
        });
        require(!late.getBoolean("available") && late.getString("reason").equals("observation_authority_revoked"),"Revocation during real native computation leaked result");
        grant.set(true);clock.set(1100);
        JSONObject aged = NativeObservationTransport.observe(source,pixels,grant::get,clock::get,request->{
            JSONObject actual=NativeControlKernel.callPerceptionHost(request);clock.set(3500);return actual;
        });
        require(!aged.getBoolean("available"),"Expired native result published");
        JSONObject stale=observe(source,pixels,null,grant,new AtomicLong(3500));
        require(!stale.getBoolean("available"),"Exact freshness boundary admitted");
        JSONObject future=observe(source,pixels,null,grant,new AtomicLong(999));
        require(!future.getBoolean("available"),"Future input admitted");
        JSONObject substituted=NativeObservationTransport.observe(source,pixels,grant::get,()->1100L,request->{
            JSONObject actual=NativeControlKernel.callPerceptionHost(request);
            actual.getJSONObject("source").put("sourceId","inert:substituted-source");return actual;
        });
        require(!substituted.getBoolean("available")&&substituted.getString("reason").equals("native_source_identity_mismatch"),
            "Matching actual pixel digest bypassed exact source identity");
        int[] uniform=raster(96,72,249,249,249);
        JSONObject absent=observe(source,uniform,null,grant,new AtomicLong(1100));
        require(!absent.getBoolean("available")&&absent.getJSONArray("regions").length()==0,"Uniform pixels invented objects");
        int[] ambiguous=raster(96,72,0,0,0);
        for(int y=0;y<72;y++)for(int x=0;x<96;x++) if((x+y)%2==0) rectangle(ambiguous,96,x,y,x+1,y+1,255,255,255);
        JSONObject noisy=observe(source,ambiguous,null,grant,new AtomicLong(1100));
        require(!noisy.getBoolean("available")&&noisy.getJSONArray("regions").length()==0,"Ambiguous border invented confident layout");
        JSONObject raw=directRequest(source,pixels,1100);
        raw.getJSONObject("source").put("pixelSha256","0".repeat(64));
        rejects("E_INTEGRITY",()->NativeControlKernel.callPerceptionHost(raw));
        rejects("E_PERMISSION",()->NativeControlKernel.call(raw.put("authorized",true)));
        rejects("E_PERMISSION",()->NativeControlKernel.callAuthenticatedContinuation(raw));
        rejects("E_UNSUPPORTED",()->NativeControlKernel.callPerceptionHost(new JSONObject().put("operation","foundation.inspect")));
        rejects("E_RESOURCE",()->NativeControlKernel.callPerceptionHost(new JSONObject().put("operation","perception.layout")
            .put("extra","x".repeat(1_048_577))));
        Arrays.fill(pixels,0);Arrays.fill(uniform,0);Arrays.fill(ambiguous,0);raw.remove("rgb");
    }
    public static void main(String[] args) throws Exception {
        require(NativeControlKernel.available(),"Actual native library unavailable");
        JSONObject identity=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
        JSONObject prior=geometryTask();changedGeometry(prior);unrelatedLayout();refusals();
        System.out.println(new JSONObject().put("schema","asterion.control.native-perception-jni/1")
            .put("ok",true).put("checks",checks).put("actualProductionJni",true).put("nativeEngineDouble",false)
            .put("fixtures","root-authored inert RGB layouts; no acquisition/training data or supplied text")
            .put("nativeBuild",new JSONObject().put("controlSourceRevision",identity.get("controlSourceRevision"))
                .put("sourceDirtyAtBuild",identity.get("sourceDirtyAtBuild")).put("host",identity.get("host")))
            .put("measurements",measurements).put("nativeOcrVerified",false).put("generalVisualUnderstanding",false)
            .put("captureAuthority","controlled callbacks, no actual screen grant").put("physicalCapture",false)
            .put("androidBuilt",false).put("targetDeviceTested",false));
    }
}
