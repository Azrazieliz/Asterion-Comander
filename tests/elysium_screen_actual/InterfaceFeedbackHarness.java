package com.asterion.control;
import org.json.*;
import java.nio.file.*;
import java.awt.image.BufferedImage;
import javax.imageio.ImageIO;
public final class InterfaceFeedbackHarness {
    public static void main(String[] args)throws Exception{
        Path raster=Path.of(args[0]),out=Path.of(args[1]);BufferedImage image=ImageIO.read(raster.toFile());
        CaptureService.publish(Files.readAllBytes(raster),image.getWidth(),image.getHeight());
        var lease=ElysiumScreenUnderstanding.capture(new android.content.Context());if(lease==null)throw new AssertionError("current consented image sample absent");
        final JSONObject[] source={null};
        JSONObject result=lease.ask("Review the interface readability and suggest contrast improvements.",()->false,(request,cancel)->{
            source[0]=request.getJSONArray("reviewedSources").getJSONObject(0);
            return ScreenEvidenceHarness.kernel(request);
        });
        if(result==null)throw new AssertionError("actual native interface result absent");
        JSONObject a=result.getJSONObject("answers");
        if(!"visual-interface-feedback".equals(a.optString("status")))throw new AssertionError("unexpected actual native interface result "+result.optString("answer"));
        if(!source[0].getString("sourceRoot").equals(a.getJSONArray("sourceRoots").getString(0)))throw new AssertionError("exact sample source identity");
        Files.writeString(out,new JSONObject().put("source",source[0]).put("answer",result.getString("answer")).put("answers",a).toString(2));
        lease.close();CaptureService.revoke();
        System.out.println(result.getString("answer"));
    }
}
