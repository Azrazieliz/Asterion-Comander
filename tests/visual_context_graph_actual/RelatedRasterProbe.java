package com.asterion.control;
import java.awt.*;import java.awt.image.BufferedImage;import java.nio.file.*;import javax.imageio.ImageIO;
/** Independent reviewed graphic. The common text is actual rendered pixels;
 * no graph edges or relationship labels are sent to native by this fixture. */
public class RelatedRasterProbe{
 public static void main(String[] args)throws Exception{
  Path out=Path.of(args[0]);Files.createDirectories(out);int w=900,h=520;
  var im=new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);Graphics2D g=im.createGraphics();g.setColor(Color.WHITE);g.fillRect(0,0,w,h);g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
  g.setColor(Color.BLACK);g.setFont(new Font("SansSerif",Font.PLAIN,36));g.drawString("ALPHA",40,100);g.drawString("STATUS",40,200);g.drawString("GAMMA",40,300);g.drawString("REVIEW",40,400);
  g.setColor(new Color(38,100,176));g.fillRect(350,70,315,38);g.fillRect(350,170,250,38);g.fillRect(350,270,380,38);g.fillRect(350,370,180,38);
  g.dispose();ImageIO.write(im,"PNG",out.resolve("related.png").toFile());byte[] rgb=ChartEvidenceProbe.raster(im);
  var glyph=ControlVisualGlyphModel.learn(ChartEvidenceProbe.samples(new Font[]{new Font("SansSerif",0,28),new Font("SansSerif",1,35),new Font("Serif",0,32)}),ChartEvidenceProbe.samples(new Font[]{new Font("SansSerif",0,37),new Font("Serif",1,29)}),ChartEvidenceProbe.samples(new Font[]{new Font("Monospaced",0,34),new Font("Dialog",1,38)}),()->false);
  var rec=ControlVisualTextLines.inspect(w,h,rgb,ignored->glyph,()->false);var measured=ControlImageMeasurements.inspect("Analyze this visual",w,h,w,h,rgb,()->false);
  var layout=ControlVisualLayoutModel.load(Files.newInputStream(Path.of("android/app/src/main/assets/models/control-layout-model.json.gz")),128L<<20,()->false).inspect(w,h,rgb,measured,rec,()->false);
  Files.writeString(out.resolve("evidence.json"),ControlImageEvidence.source(ChartEvidenceProbe.pin(rgb),w,h,w,h,measured,rec,null,layout).toString());System.out.println(rec.lines());
 }
}
