package com.asterion.control;
import java.awt.*;import java.awt.image.BufferedImage;import java.nio.file.*;import java.util.HexFormat;import javax.imageio.ImageIO;
public final class LineEvidenceProbe{
 static byte[] raster(BufferedImage b){int w=b.getWidth(),h=b.getHeight();byte[] rgb=new byte[w*h*3];for(int y=0;y<h;y++)for(int x=0;x<w;x++){int v=b.getRGB(x,y),i=(y*w+x)*3;rgb[i]=(byte)(v>>>16);rgb[i+1]=(byte)(v>>>8);rgb[i+2]=(byte)v;}return rgb;}
 static String pin(byte[] v)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(v));}
 public static void main(String[] args)throws Exception{
  Path out=Path.of(args[0]);int w=900,h=560;BufferedImage image=new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);Graphics2D g=image.createGraphics();g.setColor(Color.WHITE);g.fillRect(0,0,w,h);g.setColor(Color.BLACK);g.setFont(new Font("SansSerif",Font.PLAIN,25));g.drawString("THREE OBSERVED TRAJECTORIES",220,45);
  g.setColor(new Color(210,210,210));for(int y=100;y<=440;y+=85)g.drawLine(100,y,850,y);g.setColor(Color.DARK_GRAY);g.drawLine(100,75,100,465);g.drawLine(100,465,850,465);
  int[] x={110,295,480,665,850};int[][] y={{440,355,270,185,100},{110,190,270,350,430},{320,250,350,180,270}};Color[] colors={new Color(208,36,55),new Color(30,99,211),new Color(26,144,75)};
  g.setStroke(new BasicStroke(5f));for(int i=0;i<y.length;i++){g.setColor(colors[i]);g.drawPolyline(x,y[i],5);}g.dispose();ImageIO.write(image,"PNG",out.resolve("original-line-chart.png").toFile());
  byte[] rgb=raster(image);var measured=ControlImageMeasurements.inspect("Analyze this original chart",w,h,w,h,rgb,()->false);
  var classifier=ControlVisualLayoutModel.load(Files.newInputStream(Path.of("android/app/src/main/assets/models/control-layout-model.json.gz")),128L<<20,()->false);var layout=classifier.inspect(w,h,rgb,measured,null,()->false);
  System.out.println("Actual learned candidates: "+layout.candidates()+"; trajectories: "+layout.charts());
  if(layout.charts().size()!=3||layout.charts().stream().anyMatch(c->c.trace().size()!=5))throw new AssertionError("actual distinct line geometry "+layout.charts());
  Files.writeString(out.resolve("evidence.json"),ControlImageEvidence.source(pin(rgb),w,h,w,h,measured,null,null,layout).toString());
  System.out.println("Actual relative order changes: "+ControlVisualChartAnalysis.orderChanges(layout.charts()));
 }
}
