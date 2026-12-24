package com.asterion.control;
import org.json.*;import java.nio.file.*;import java.awt.image.BufferedImage;import javax.imageio.ImageIO;
/** Actual frozen and later independently rendered raster previews, same
 * production Elysium lease and shared native temporal observer. No physical
 * screen, Android device execution or external effect is claimed. */
public class TemporalScreenHarness{
 public static void main(String[] args)throws Exception{
    Path first=Path.of(args[0]),second=first.resolveSibling("original-frame-1.png"),out=Path.of(args[1]);BufferedImage a=ImageIO.read(first.toFile()),b=ImageIO.read(second.toFile());
    if(a.getWidth()!=b.getWidth()||a.getHeight()!=b.getHeight())throw new AssertionError("independent preview extents");
    CaptureService.publish(Files.readAllBytes(first),a.getWidth(),a.getHeight());var lease=ElysiumScreenUnderstanding.capture(new android.content.Context());if(lease==null)throw new AssertionError("consented initial preview");
    CaptureService.advance(Files.readAllBytes(second),b.getWidth(),b.getHeight());JSONObject result=lease.ask("Compare the current screen to the previous preview.",()->false,(q,c)->{throw new AssertionError("temporal source must use same native temporal observer, not unrelated route");});
    if(!"asterion.control.original-temporal-visual-evidence/1".equals(result.optString("schema"))||!"compared".equals(result.optString("state"))||!result.optBoolean("comparedConsentBoundPreviews")||result.optBoolean("semanticWorldEventEstablished")||result.optBoolean("externalEffectsAuthorized"))throw new AssertionError(result);
    var pair=result.getJSONArray("pairComparisons").getJSONObject(0);if(!pair.optBoolean("globalAlignmentEstablished")||pair.optLong("changedGridCells")<=0||pair.getJSONArray("localizedChangeComponents").length()==0)throw new AssertionError(pair);
    CaptureService.revoke();try{lease.ask("Compare the current screen to the previous preview.",()->false,(q,c)->{throw new AssertionError("invoked revoked source");});throw new AssertionError("revoked comparison admitted");}catch(InterruptedException expected){}
    lease.close();if(lease.current())throw new AssertionError("retired screen lease still current");
    Files.writeString(out,new JSONObject().put("nativeActualTemporalResult",result).put("sameConsentSession",true).put("revokedComparisonRejected",true).put("closedLeaseRejected",true).put("physicalAndroidExecution",false).toString(2));System.out.println("actual Elysium same-consent two-preview temporal native reasoning; revocation blocks later comparisons");
 }
}
