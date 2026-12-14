package com.asterion.control;

import android.os.SystemClock;
import java.awt.image.BufferedImage;
import java.io.ByteArrayOutputStream;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import javax.imageio.ImageIO;
import org.json.JSONArray;
import org.json.JSONObject;

public final class ControlVisualObservationHost {
    static int checks;
    static final String REV="a".repeat(64);
    interface Checked {void run()throws Exception;}
    static void check(boolean value,String why){checks++;if(!value)throw new AssertionError(why);}
    static void denied(Checked operation,String why)throws Exception{
        try{operation.run();throw new AssertionError("accepted: "+why);}
        catch(SecurityException|IllegalArgumentException|InterruptedException expected){checks++;}
    }
    static JSONObject request()throws Exception{
        return new JSONObject().put("operation","perception.screen.interpret").put("requestId","fixture-visual-owner")
            .put("model",new JSONObject().put("revision",REV).put("state",new JSONObject()
                .put("schema","asterion.control.visual-memory/1").put("generation",1).put("examples",new JSONArray())));
    }
    static void fresh()throws Exception{
        fresh(16);
    }
    static void fresh(int width)throws Exception{
        BufferedImage image=new BufferedImage(width,width,BufferedImage.TYPE_INT_RGB);
        for(int y=0;y<width;y++)for(int x=0;x<width;x++)image.setRGB(x,y,x>width/4&&x<width*3/4?0x204080:0xc0e0f0);
        ByteArrayOutputStream encoded=new ByteArrayOutputStream();ImageIO.write(image,"jpg",encoded);
        SystemClock.now=1000;
        CaptureService.start(new CaptureService.Frame(encoded.toByteArray(),101000,1000,width,width,width*2,width*2,7));
        ControlAccessibilityService.active=null;NativeControlKernel.reset();
        android.graphics.Bitmap.beforePixels=()->{};
        android.view.accessibility.AccessibilityNodeInfo.beforeChild=()->{};
        android.view.accessibility.AccessibilityNodeInfo.labels=0;
    }
    static JSONObject run(AtomicBoolean stop)throws Exception{
        return new ControlCognitionRuntime().transientCall(request(),stop::get);
    }
    static void awaitCancel()throws Exception{
        check(NativeControlKernel.cancelled.await(2,TimeUnit.SECONDS),"running native computation receives Stop/revocation");
    }
    static void layoutEvidence()throws Exception{
        JSONObject view=new JSONObject().put("coverage",new JSONObject().put("complete",true)).put("modelRevision",REV);
        JSONArray regions=new JSONArray();view.put("regions",regions);
        int y=0;
        for(String word:new String[]{"850ms","1s","7mm","1cm"}){
            for(int i=word.length()-1;i>=0;i--){
                regions.put(new JSONObject().put("state","acquired-match").put("candidateKind","glyph")
                    .put("region","part-"+regions.length()).put("candidateLabel",word.substring(i,i+1))
                    .put("acquisitionEligibleGeometry",true)
                    .put("nativeBounds",new JSONArray().put(i*8).put(y).put(i*8+7).put(y+13)));
            }
            y+=20;
        }
        JSONObject measured=ControlVisualObservation.layout(view,()->false);
        JSONArray relations=measured.getJSONArray("relations");check(relations.length()==2,"dimension separation");
        check("<".equals(relations.getJSONObject(0).getString("relation")),"exact milliseconds to seconds");
        check("850ms".equals(relations.getJSONObject(0).getString("upperCandidate")),"geometric reading order");
        check(!measured.getBoolean("actionsAuthorized")&&!measured.getBoolean("textEstablished"),"candidate authority");
        regions.getJSONObject(1).put("state","ambiguous");
        check(ControlVisualObservation.layout(view,()->false).getJSONArray("relations").length()==1,"ambiguous number abstention");
        denied(()->ControlVisualObservation.layout(view,()->true),"cancel before assembly");
        view.getJSONObject("coverage").put("complete",false);
        check(ControlVisualObservation.layout(view,()->false).getJSONArray("lines").length()==0,"no whole lines across missing tiles");
    }
    public static void main(String[] args)throws Exception{
        layoutEvidence();
        fresh();AtomicBoolean stop=new AtomicBoolean();JSONObject result=run(stop);
        check(result.getBoolean("ok")&&result.getJSONObject("pixels").getBoolean("available"),"measurements returned");
        check(NativeControlKernel.lastScene==result.getJSONObject("native_observation").getJSONObject("multiscaleScene"),"exact measured scene passed to recognizer");
        JSONObject scene=NativeControlKernel.lastScene;
        check(scene.getString("pixelSource").equals("capture_native_raster")&&scene.getJSONObject("source").getInt("width")==32
            &&scene.getJSONObject("source").getInt("height")==32,"detailed native extent, not JPEG dimensions");
        String expected=NativeObservationTransport.pixelDigest(32,32,java.util.stream.IntStream.range(0,32*32*3)
            .map(i->new int[]{0x12,0x34,0x56}[i%3]).toArray());
        check(scene.getJSONArray("tiles").getJSONObject(0).getJSONObject("source").getString("pixelSha256").equals(expected),
            "native tile received the distinct synthetic original raster rather than preview");
        check(NativeControlKernel.lastRequest.getJSONObject("model").getString("revision").equals(REV),"exact chosen model");
        check(NativeControlKernel.lastRequest.length()==5&&NativeControlKernel.lastRequest.getJSONObject("grant").getLong("memoryBytes")>0,"host chooses bounded grant");
        check(result.getJSONObject("visualInterpretation").getJSONArray("regions").getJSONObject(0).getJSONArray("alternatives").length()==2,"uncertain alternatives retained");
        check(!result.getBoolean("semantic_understanding")&&!result.getBoolean("translation_available"),"observation does not become general comprehension");
        check(NativeControlKernel.prepared==1&&NativeControlKernel.recognized==1&&NativeControlKernel.released==1,"one balanced native invocation");
        check(ControlVisualObservation.current(result)&&ControlVisualObservation.authorized(result),"real host receipt current");
        check(!ControlVisualObservation.current(new JSONObject(result.toString()))&&!ControlVisualObservation.authorized(new JSONObject(result.toString())),"JSON cannot mint capture authority");
        SystemClock.now=3500;
        check(!ControlVisualObservation.current(result)&&ControlVisualObservation.authorized(result),"timestamped read-only view outlives freshness without renewing it");
        stop.set(true);check(!ControlVisualObservation.authorized(result),"Stop retires displayed result");

        for(String field:new String[]{"observation","scene","checkpoint","authority","grant","source","memory_bytes"}){
            fresh();JSONObject injected=request().put(field,new JSONObject());
            denied(()->ControlVisualObservation.interpret(injected,()->false,NativeControlKernel::call),"caller field "+field);
            check(NativeControlKernel.perceived==0&&NativeControlKernel.prepared==0,"injected field rejected before capture/native work");
        }
        fresh();JSONObject injected=request();injected.getJSONObject("model").put("authority",true);
        final JSONObject badEnvelope=injected;
        denied(()->ControlVisualObservation.interpret(badEnvelope,()->false,NativeControlKernel::call),"model envelope authority");
        injected=request();injected.getJSONObject("model").getJSONObject("state").put("observation",new JSONObject());
        final JSONObject badState=injected;
        denied(()->ControlVisualObservation.interpret(badState,()->false,NativeControlKernel::call),"model state scene");
        injected=request();injected.getJSONObject("model").getJSONObject("state").getJSONArray("examples")
            .put(new JSONObject().put("partition","acquisition").put("shape",new JSONObject().put("schema","asterion.control.visual-shape/1").put("authority",true)));
        final JSONObject badShape=injected;
        denied(()->ControlVisualObservation.interpret(badShape,()->false,NativeControlKernel::call),"shape authority");
        check(NativeControlKernel.perceived==0,"nested authority rejected before capture");

        for(int mode=0;mode<5;mode++){
            fresh();JSONObject receipt=run(new AtomicBoolean());
            synchronized(CaptureService.FRAME_LOCK){
                switch(mode){
                    case 0:CaptureService.active=false;break;
                    case 1:CaptureService.captureOwner=new CaptureService();break;
                    case 2:CaptureService.captureSession++;break;
                    case 3:CaptureService.captureGeneration++;break;
                    case 4:CaptureService.observation=new ControlScreenContext.Session(7);break;
                }
            }
            check(!ControlVisualObservation.current(receipt)&&!ControlVisualObservation.authorized(receipt),"actual authority retirement "+mode);
        }
        fresh();result=run(new AtomicBoolean());CaptureService.visibleAfter=1000;
        check(!ControlVisualObservation.current(result)&&!ControlVisualObservation.authorized(result),"visibility consent boundary enforced");
        fresh();result=run(new AtomicBoolean());CaptureService.Frame old=CaptureService.published;
        CaptureService.published=new CaptureService.Frame(old.jpeg,101001,1001,16,16,32,32,7);SystemClock.now=1001;
        check(ControlVisualObservation.current(result),"newer publication in same authorized session does not rewrite original lease");
        JSONObject paired=run(new AtomicBoolean());
        check(paired.getJSONObject("visualTemporal").getString("state").equals("compared"),"actual host forwards two authorized native scenes");
        check(paired.getJSONObject("visualTemporal").getLong("intervalMs")==1,"actual previous source clock retained");
        CaptureService.visibleAfter=1000;
        check(!ControlVisualObservation.authorized(paired),"paired receipt retires if previous source visibility is withdrawn");
        fresh();SystemClock.now=999;denied(()->run(new AtomicBoolean()),"future frame");
        fresh();SystemClock.now=3500;denied(()->run(new AtomicBoolean()),"stale before capture");
        fresh();CaptureService.active=false;denied(()->run(new AtomicBoolean()),"no capture grant");

        fresh();AtomicBoolean extractionStop=new AtomicBoolean();android.graphics.Bitmap.beforePixels=()->extractionStop.set(true);
        denied(()->run(extractionStop),"Stop while extracting pixels");
        check(NativeControlKernel.perceived==0,"pixel extraction stops before native measurement admission");
        fresh();AtomicBoolean coarseStop=new AtomicBoolean();NativeControlKernel.measuring=q->coarseStop.set(true);
        denied(()->run(coarseStop),"Stop in coarse measurement");
        check(NativeControlKernel.perceived==1&&NativeControlKernel.prepared==0,"no tile/recognition after coarse Stop");
        fresh(512);AtomicBoolean tileStop=new AtomicBoolean();NativeControlKernel.measuring=q->{if(q.optString("operation").equals("perception.scene.tile"))tileStop.set(true);};
        denied(()->run(tileStop),"Stop in first tile of multiple tiles");
        check(NativeControlKernel.perceived==2&&NativeControlKernel.prepared==0,"no subsequent tile admitted after Stop");
        fresh();AtomicBoolean queuedStop=new AtomicBoolean();ControlAccessibilityService queued=new ControlAccessibilityService();
        queued.page=new JSONObject().put("root",new JSONObject().put("text","queued private source"));
        queued.main.beforeDispatch=()->queuedStop.set(true);ControlAccessibilityService.active=queued;
        denied(()->run(queuedStop),"Stop before queued accessibility read");
        check(queued.dumps==0,"queued read consults same owner Stop before touching a window");
        fresh();AtomicBoolean traversalStop=new AtomicBoolean();ControlAccessibilityService traversal=new ControlAccessibilityService();
        traversal.page=new JSONObject().put("root",new JSONObject().put("children",new JSONArray().put(new JSONObject().put("text","child source"))));
        ControlAccessibilityService.active=traversal;android.view.accessibility.AccessibilityNodeInfo.beforeChild=()->traversalStop.set(true);
        denied(()->run(traversalStop),"Stop during accessibility traversal");
        check(android.view.accessibility.AccessibilityNodeInfo.labels==0,"per-node Stop prevents later label extraction");

        fresh();AtomicBoolean racedStop=new AtomicBoolean();NativeControlKernel.preparing=()->racedStop.set(true);
        denied(()->run(racedStop),"Stop preceding late native prepare");
        check(NativeControlKernel.recognized==0&&NativeControlKernel.prepared==1&&NativeControlKernel.released==1,"late prepare cannot erase persistent Stop");
        fresh();AtomicBoolean runningStop=new AtomicBoolean();NativeControlKernel.recognizing=()->{runningStop.set(true);awaitCancel();};
        denied(()->run(runningStop),"Stop in native comparison");
        check(NativeControlKernel.released==1,"Stop cleans prepared signal");
        fresh();NativeControlKernel.recognizing=()->{synchronized(CaptureService.FRAME_LOCK){CaptureService.active=false;}awaitCancel();};
        denied(()->run(new AtomicBoolean()),"capture revoked during native call");
        fresh();NativeControlKernel.recognizing=()->{SystemClock.now=3500;awaitCancel();};
        denied(()->run(new AtomicBoolean()),"original source expires during native call");
        fresh();NativeControlKernel.mutate=value->value.put("modelRevision","b".repeat(64));
        denied(()->run(new AtomicBoolean()),"native model substitution");
        fresh();NativeControlKernel.mutate=value->value.getJSONObject("source").put("generation",8);
        denied(()->run(new AtomicBoolean()),"native source substitution");
        fresh();NativeControlKernel.mutate=value->value.put("actionsAuthorized",true);
        denied(()->run(new AtomicBoolean()),"native action authority escalation");
        fresh();NativeControlKernel.recognizing=()->{throw new IllegalStateException("E_RESOURCE: preserve all alternatives");};
        result=run(new AtomicBoolean());check(result.getJSONObject("visualInterpretation").getString("state").equals("unavailable")&&
            result.getJSONObject("visualInterpretation").getString("reason").startsWith("E_RESOURCE:"),"resource refusal remains explicit with measurements");
        fresh();NativeControlKernel.perceptionUnavailable=true;result=run(new AtomicBoolean());
        check(result.getBoolean("ok")&&result.getJSONObject("visualInterpretation").getString("state").equals("unavailable"),"unavailable native scene preserves explicit measurement-only result");
        check(NativeControlKernel.prepared==0&&NativeControlKernel.recognized==0,"missing measured scene cannot invoke recognition");

        fresh();ControlAccessibilityService access=new ControlAccessibilityService();access.page=new JSONObject().put("root",new JSONObject().put("text","Visible source"));
        ControlAccessibilityService.active=access;NativeControlKernel.recognizing=()->ControlAccessibilityService.active=null;
        result=run(new AtomicBoolean());check(result.getJSONArray("text_regions").length()==0&&!result.getJSONObject("accessibility").getBoolean("available"),"late accessibility revocation removes text");
        fresh();access=new ControlAccessibilityService();access.page=new JSONObject().put("root",new JSONObject().put("text","Visible source"));
        ControlAccessibilityService.active=access;result=run(new AtomicBoolean());ControlAccessibilityService.active=null;
        check(!ControlVisualObservation.authorized(result),"display source revocation retires accessibility-bearing receipt");
        denied(()->ControlCognitionRuntime.admit("perception.screen.interpret"),"durable visual capture task");
        denied(()->ControlCognitionRuntime.admit("perception.screen.sample"),"existing durable capture restriction preserved");
        ControlCognitionRuntime.admit("cognition.visual.recognize");checks++;
        ControlCognitionRuntime runtime=new ControlCognitionRuntime();runtime.currentExecution.set(new Object());
        denied(()->runtime.transientCall(request(),()->false),"already running durable execution");
        System.out.println("ControlVisualObservationHost: "+checks+" checks passed");
    }
}
