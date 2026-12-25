package com.asterion.control;
import org.json.*;import java.nio.file.*;import java.awt.image.BufferedImage;import javax.imageio.ImageIO;
/** Actual frozen and later independently rendered raster previews, same
 * production Elysium lease and shared native perception and cognition.
 * No physical screen, Android device execution or external effect. */
public class TemporalScreenHarness{
 public static void main(String[] args)throws Exception{
    Path first=Path.of(args[0]),second=first.resolveSibling("original-frame-1.png"),out=Path.of(args[1]);BufferedImage a=ImageIO.read(first.toFile()),b=ImageIO.read(second.toFile());
    if(a.getWidth()!=b.getWidth()||a.getHeight()!=b.getHeight())throw new AssertionError("independent preview extents");
    CaptureService.publish(Files.readAllBytes(first),a.getWidth(),a.getHeight());var lease=ElysiumScreenUnderstanding.capture(new android.content.Context());if(lease==null)throw new AssertionError("consented initial preview");
    CaptureService.advance(Files.readAllBytes(second),b.getWidth(),b.getHeight());
    final JSONObject[] source={null};final boolean[] shared={false};
    JSONObject result=lease.ask("What changed between earlier and current screen previews?",()->false,(q,c)->{
        if(c.getAsBoolean())throw new InterruptedException();shared[0]=true;
        if(!"cognition.interact".equals(q.optString("operation"))||q.has("integrationCatalog")||!q.getString("conversation_id").startsWith("elysium-screen:"))throw new AssertionError("same native cognition scope");
        JSONArray sources=q.getJSONArray("reviewedSources");source[0]=sources.getJSONObject(0);
        if(!"local-preview-temporal-measurement".equals(source[0].optString("kind"))||!source[0].getString("sourceRoot").startsWith("reviewed-preview:"))throw new AssertionError(source[0]);
        return ScreenEvidenceHarness.kernel(q);
    });
    if(!shared[0]||result==null||!"answered".equals(result.optString("state")))throw new AssertionError(result);
    JSONObject answer=result.getJSONObject("answers");String root=source[0].getString("sourceRoot");
    if(!"visual-context-evidence-answered".equals(answer.optString("status"))||answer.optBoolean("worldTruthEstablished")||!answer.getJSONArray("sourceRoots").toString().contains(root))throw new AssertionError(answer);
    JSONArray facts=source[0].getJSONArray("facts");boolean changed=false,alignment=false,motion=false;for(int i=0;i<facts.length();i++){
        JSONObject f=facts.getJSONObject(i),atom=f.getJSONObject("atom");String p=atom.getString("predicate");
        if("preview_changed_comparable_cells".equals(p)){changed=atom.getJSONArray("arguments").getLong(1)>0&&"observed".equals(f.getString("epistemic"));}
        if("preview_raster_alignment_hypothesis".equals(p))alignment="hypothesis".equals(f.getString("epistemic"));
        if("preview_local_motion_hypothesis".equals(p))motion="hypothesis".equals(f.getString("epistemic"));
    }if(!changed||!alignment||!motion)throw new AssertionError(facts);
    CaptureService.revoke();try{lease.ask("Compare the current screen to the previous preview.",()->false,(q,c)->{throw new AssertionError("invoked revoked source");});throw new AssertionError("revoked comparison admitted");}catch(InterruptedException expected){}
    lease.close();if(lease.current())throw new AssertionError("retired screen lease still current");
    Files.writeString(out,new JSONObject().put("schema","asterion.control.elysium-shared-native-temporal-context-assessment/1").put("actualReviewedTemporalSource",source[0]).put("nativeActualSharedAnswer",result).put("sameConsentSession",true).put("revokedComparisonRejected",true).put("closedLeaseRejected",true).put("physicalAndroidExecution",false).put("worldTruthEstablished",false).toString(2));System.out.println("actual Elysium same-consent two-preview temporal evidence -> shared native Control cognition; revocation blocks later comparisons");
 }
}
