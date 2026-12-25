package com.asterion.control;
import org.json.*;
import java.nio.file.*;
import java.awt.image.BufferedImage;
import javax.imageio.ImageIO;
import java.io.*;
public final class ScreenEvidenceHarness {
    static JSONObject kernel(JSONObject q)throws Exception{
        Process p=new ProcessBuilder(System.getProperty("control.kernel"),"--host-continuation").start();
        try(var writer=new BufferedWriter(new OutputStreamWriter(p.getOutputStream()));var reader=new BufferedReader(new InputStreamReader(p.getInputStream()))){
            String op=q.getString("operation");
            if("cognition.interact".equals(op))q.put("sourceId","utterance:fixture-screen-observation").put("objectiveAnalysisAuthorized",true);
            JSONObject grant=new JSONObject().put("memoryBytes",768L<<20).put("steps",50000).put("work",50000).put("transitions",16);
            for(int i=0;i<200;i++){
                writer.write(("cognition.vision.temporal.compare".equals(op)&&q.has("grant")?q:q.put("grant",grant)).toString());writer.newLine();writer.flush();
                JSONObject response=new JSONObject(reader.readLine());if(!response.getBoolean("ok"))throw new IllegalStateException(response.toString());
                JSONObject d=response.getJSONObject("result");if(!"suspended".equals(d.optString("state"))&&!"in_progress".equals(d.optString("state")))return d;
                q=new JSONObject().put("operation",op).put("checkpoint",d.getJSONObject("checkpoint"));
            }
            throw new IllegalStateException("native fixture failed to settle");
        }finally{p.destroy();}
    }
    public static void main(String[] args)throws Exception{
        Path raster=Path.of(args[0]),out=Path.of(args[1]);BufferedImage image=ImageIO.read(raster.toFile());
        // Platform fixture supplies a real compressed raster, not synthetic
        // recognized labels or expected chart results. Same Elysium production
        // class performs decode, exact image identity, visual pipeline and query.
        CaptureService.publish(Files.readAllBytes(raster),image.getWidth(),image.getHeight());
        var lease=ElysiumScreenUnderstanding.capture(new android.content.Context());
        if(lease==null)throw new AssertionError("current consented preview missing");
        final JSONObject[] source={null};final boolean[] used={false};
        JSONObject result=lease.ask("Compare the trends of the line series.",()->false,(request,cancel)->{
            used[0]=true;if(cancel.getAsBoolean())throw new InterruptedException();
            source[0]=request.getJSONArray("reviewedSources").getJSONObject(0);
            if(!request.getString("conversation_id").startsWith("elysium-screen:")||request.has("integrationCatalog"))throw new AssertionError("screen transient scope");
            return kernel(request);
        });
        if(!used[0]||result==null||!"answered".equals(result.optString("state")))throw new AssertionError("no actual native answer "+result);
        JSONObject a=result.getJSONObject("answers");
        if(!"visual-trajectory-comparison".equals(a.optString("status"))||!source[0].getString("sourceRoot").equals(a.optString("sourceRoot"))||a.getJSONArray("series").length()!=3||a.getJSONArray("orderReversals").length()!=3)
            throw new AssertionError("actual shared visual source reasoning "+a);
        CaptureService.revoke();
        try{lease.ask("Analyze another frame",()->false,(r,c)->{throw new AssertionError("native called after revocation");});throw new AssertionError("revoked screen accepted");}catch(InterruptedException expected){}
        lease.close();if(lease.current())throw new AssertionError("closed screen current");
        JSONObject report=new JSONObject().put("schema","asterion.control.elysium-shared-screen-understanding-assessment/1")
            .put("actualNativeAnswer",result.getString("answer")).put("actualNativeAnswers",a).put("sourceRoot",source[0].getString("sourceRoot"))
            .put("actualDecodedSourceProduced",true).put("revokedCaptureRejected",true).put("closedLeaseRejected",true)
            .put("androidPlatformCaptureFixture",true).put("physicalAndroidExecution",false).put("externalEffectsAuthorized",false);
        Files.writeString(out,report.toString(2));System.out.println("verified actual Elysium screen raster -> shared visual evidence -> native reasoning; revocation blocks later invocation");
    }
}
