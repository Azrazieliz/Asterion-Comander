"""Exercise the production transient visual bridge and exact host lease methods.

Generated JPEGs, real org.json and production screen/transport code; Android and
JNI are explicit host doubles. No device, APK or perceptual qualification.
"""
import ast
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"


def block(source, marker):
    start = source.index(marker)
    brace = source.index("{", start)
    depth = 1
    at = brace + 1
    while depth:
        depth += (source[at] == "{") - (source[at] == "}")
        at += 1
    return source[start:at]


def run_host(out):
    java = os.environ.get("JAVA") or shutil.which("java")
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        raise RuntimeError("JDK compiler module and real CONTROL_JSON_JAR required")
    # Reuse the retained JPEG/accessibility doubles without requiring pytest
    # merely to run this standalone focused host gate.
    tree = ast.parse(Path(__file__).with_name("test_control_screen_context.py").read_text())
    doubles = next(ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign)
                   and any(isinstance(t, ast.Name) and t.id == "HOST" for t in n.targets))
    doubles["android/os/SystemClock.java"] = """package android.os;
public final class SystemClock {public static volatile long now;public static long elapsedRealtime(){return now;}}"""
    doubles["android/graphics/Bitmap.java"] = doubles["android/graphics/Bitmap.java"].replace(
        "public final class Bitmap{", "public final class Bitmap{public static Runnable beforePixels=()->{};").replace(
        "image.getRGB(x,y,w,h,buf,offset,stride);", "beforePixels.run();image.getRGB(x,y,w,h,buf,offset,stride);")
    capture = (SRC / "CaptureService.java").read_text()
    methods = "\n".join(block(capture, marker) for marker in (
        "static final class Frame {", "static ControlScreenContext.Session observationSession(",
        "static final class ObservationLease {", "static ObservationLease observationLease(",
        "static Frame currentFrame(", "static boolean currentCaptureGeneration("))
    doubles["com/asterion/control/CaptureService.java"] = """package com.asterion.control;
final class CaptureService {
 static final Object FRAME_LOCK=new Object();static volatile Frame published;
 static CaptureService captureOwner;static long captureGeneration,captureSession,visibleAfter=-1;
 static ControlScreenContext.Session observation;static boolean active;
 static void start(Frame frame){synchronized(FRAME_LOCK){active=true;captureOwner=new CaptureService();
  captureGeneration=frame.generation;captureSession++;visibleAfter=-1;published=frame;
  observation=new ControlScreenContext.Session(frame.generation);}}
 // Synthetic original raster intentionally differs from encoded preview.
 static int[] copyObservationRaster(Frame frame,long grant){
  if(frame!=published||observationSession(frame)==null||(long)frame.nativeWidth*frame.nativeHeight>grant/4)return null;
  int[] pixels=new int[frame.nativeWidth*frame.nativeHeight];java.util.Arrays.fill(pixels,0xff123456);return pixels;
 }
 static int[] copyObservationTile(Frame frame,int x,int y,int w,int h){
  if(frame!=published||observationSession(frame)==null)throw new IllegalStateException("E_NATIVE_FRAME_REPLACED");
  int[] pixels=new int[w*h];java.util.Arrays.fill(pixels,0xff123456);return pixels;
 }
""" + methods + "\n}"
    doubles["com/asterion/control/NativeControlKernel.java"] = """package com.asterion.control;
import org.json.*;import java.util.concurrent.*;
final class NativeControlKernel {
 interface Hook {void run()throws Exception;}
 static int prepared,recognized,released,perceived;static boolean perceptionUnavailable;static JSONObject lastRequest,lastScene;
 static volatile CountDownLatch cancelled;static Hook preparing=()->{},recognizing=()->{};
 static java.util.function.Consumer<JSONObject> measuring=request->{};
 static java.util.function.Consumer<JSONObject> mutate=result->{};
 static void reset(){prepared=recognized=released=perceived=0;perceptionUnavailable=false;lastRequest=lastScene=null;
  cancelled=new CountDownLatch(1);preparing=()->{};recognizing=()->{};mutate=result->{};measuring=request->{};}
 static JSONObject call(JSONObject request)throws Exception{
  switch(request.getString("operation")){
   case "foundation.prepare":prepared++;preparing.run();return new JSONObject();
   case "foundation.cancel":cancelled.countDown();return new JSONObject().put("signalled",true);
   case "foundation.release":released++;return new JSONObject();
   case "cognition.visual.recognize":
    recognized++;lastRequest=request;lastScene=request.getJSONObject("observation");recognizing.run();
    JSONObject result=new JSONObject().put("state","interpreted").put("schema","asterion.control.visual-interpretation/1")
     .put("modelRevision",request.getJSONObject("model").getString("revision"))
     .put("source",new JSONObject(lastScene.getJSONObject("source").toString()))
     .put("coverage",new JSONObject().put("complete",lastScene.optBoolean("complete")))
     .put("regions",new JSONArray().put(new JSONObject().put("state","ambiguous").put("candidateLabel",JSONObject.NULL)
       .put("alternatives",new JSONArray().put(new JSONObject().put("label","a")).put(new JSONObject().put("label","b")))))
     .put("actionsAuthorized",false).put("rawPixelsRetained",false).put("independentQualification",false)
     .put("generalVisualUnderstanding",false).put("semanticActionIdentityEstablished",false).put("digestEstablishesCaptureAuthority",false);
    mutate.accept(result);return result;
   case "cognition.visual.track":
    JSONObject old=request.getJSONObject("previous"),now=request.getJSONObject("current");
    return new JSONObject().put("schema","asterion.control.visual-temporal/1").put("state","compared")
     .put("previousSource",old.getJSONObject("source")).put("currentSource",now.getJSONObject("source"))
     .put("intervalMs",now.getJSONObject("source").getLong("capturedElapsedMs")-old.getJSONObject("source").getLong("capturedElapsedMs"))
     .put("correspondences",new JSONArray()).put("previousCoverage",new JSONObject()).put("currentCoverage",new JSONObject())
     .put("actionsAuthorized",false).put("rawPixelsRetained",false).put("missingRegionsAreAbsentObjects",false)
     .put("digestEstablishesCaptureAuthority",false);
   default:throw new AssertionError(request);
  }
 }
 static JSONObject callPerceptionHost(JSONObject request)throws Exception{
  perceived++;measuring.accept(request);if(perceptionUnavailable)throw new IllegalStateException("native source measurement unavailable");
  JSONObject source=new JSONObject(request.getJSONObject("source").toString());
  JSONArray rgb=request.getJSONArray("rgb");int[] bytes=new int[rgb.length()];for(int i=0;i<bytes.length;i++)bytes[i]=rgb.getInt(i);
  source.put("pixelSha256",NativeObservationTransport.pixelDigest(source.getInt("width"),source.getInt("height"),bytes))
   .put("ageMs",source.getLong("nowElapsedMs")-source.getLong("capturedElapsedMs"))
   .put("pixelDigestEncoding","sha256(le32(width)||le32(height)||row_major_rgb8)")
   .put("coordinateSpace","sampled_pixels").put("rawPixelsRetained",false);
  JSONObject result=new JSONObject().put("source",source).put("regions",new JSONArray()).put("ocrAvailable",false)
   .put("actionsAuthorized",false).put("rawPixelsRetained",false);
  if(request.getString("operation").equals("perception.scene.tile"))result.put("schema","asterion.control.visual-tile/1").put("tile",request.getJSONObject("tile"));
  else result.put("schema","asterion.control.pixel-layout/1");
  return result;
 }
}"""
    # Compile the exact runtime admission/delegation methods with only their
    # unrelated Android/store owners replaced. Routing itself is checked too.
    runtime = (SRC / "ControlCognitionRuntime.java").read_text()
    assert 'case SCREEN_INTERPRET:return interpretScreen(request);' in runtime
    assert 'requireDurableOperation(operation);' in block(runtime, "public String submit(")
    assert 'requireDurableOperation(operation);' in block(runtime, "private JSONObject runTask(")
    doubles["com/asterion/control/ControlCognitionRuntime.java"] = """package com.asterion.control;
import org.json.*;import java.util.function.BooleanSupplier;
final class ControlCognitionRuntime {
 static final String SCREEN_SAMPLE="perception.screen.sample",SCREEN_INTERPRET="perception.screen.interpret";
 final ThreadLocal<Object> currentExecution=new ThreadLocal<>();
 final ThreadLocal<BooleanSupplier> conversationalCancellation=new ThreadLocal<>();
 static void admit(String operation){requireDurableOperation(operation);}
 JSONObject transientCall(JSONObject request,BooleanSupplier stop)throws Exception{
  conversationalCancellation.set(stop);try{return interpretScreen(request);}finally{conversationalCancellation.remove();}}
""" + block(runtime, "private static void requireDurableOperation(") + "\n" + block(runtime, "private JSONObject interpretScreen(") + "\n}"
    files = []
    for path, code in doubles.items():
        dest = out / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(code, encoding="utf-8")
        files.append(str(dest))
    compiler = [javac] if javac else [java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    subprocess.run(compiler + ["-encoding", "UTF-8", "-cp", jar, "-d", str(out), *files,
        *[str(SRC / (name + ".java")) for name in ("ControlScreenContext", "NativeObservationTransport", "PhoneDisplayPolicy", "ControlVisualObservation", "ControlVisualLineLayout")],
        str(Path(__file__).with_name("ControlVisualObservationHost.java"))], check=True, timeout=60)
    subprocess.run([java, "-Djava.awt.headless=true", "-cp", str(out) + os.pathsep + jar,
                    "com.asterion.control.ControlVisualObservationHost"], check=True, timeout=60)


def test_transient_visual_observation(tmp_path):
    if not (os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")):
        import pytest
        pytest.skip("real org.json JAR required")
    run_host(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        run_host(Path(work))
