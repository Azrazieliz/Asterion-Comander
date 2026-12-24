package com.asterion.control;
import java.awt.*;import java.awt.image.BufferedImage;import java.nio.file.*;import java.util.ArrayList;import java.util.Arrays;import java.util.List;import java.util.HexFormat;import javax.imageio.ImageIO;
public class ChartEvidenceProbe{
 static List<ControlVisualGlyphModel.Sample> samples(Font[] fonts)throws Exception{
  var out=new ArrayList<ControlVisualGlyphModel.Sample>();
  for(Font f:fonts)for(char c:"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".toCharArray()){
   BufferedImage b=new BufferedImage(100,100,BufferedImage.TYPE_INT_RGB);Graphics2D g=b.createGraphics();g.setColor(Color.WHITE);g.fillRect(0,0,100,100);g.setColor(Color.BLACK);g.setFont(f);g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);g.drawString(""+c,10,60);g.dispose();
   byte[] ink=new byte[10000];int left=100,right=0,top=100,bottom=0;
   for(int y=0;y<100;y++)for(int x=0;x<100;x++){int v=255-(b.getRGB(x,y)&255);ink[y*100+x]=(byte)v;if(v>=32){left=Math.min(left,x);right=Math.max(right,x+1);top=Math.min(top,y);bottom=Math.max(bottom,y+1);}}
   if(right>left&&bottom>top)out.add(new ControlVisualGlyphModel.Sample(""+c,ControlVisualGlyphModel.features(ink,100,left,top,right-left,bottom-top,()->false),f.getFamily()+":"+f.getStyle()+":"+f.getSize()));
  }return out;
 }
 static byte[] raster(BufferedImage b){int w=b.getWidth(),h=b.getHeight();byte[] rgb=new byte[w*h*3];for(int y=0;y<h;y++)for(int x=0;x<w;x++){int v=b.getRGB(x,y),i=(y*w+x)*3;rgb[i]=(byte)(v>>>16);rgb[i+1]=(byte)(v>>>8);rgb[i+2]=(byte)v;}return rgb;}
 static String pin(byte[] v)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(v));}
 public static void main(String[] args)throws Exception{
  Path out=Path.of(args[0]);int w=830,h=480;BufferedImage image=new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);Graphics2D g=image.createGraphics();
  g.setColor(Color.WHITE);g.fillRect(0,0,w,h);g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
  g.setFont(new Font("SansSerif",0,28));g.setColor(Color.BLACK);g.drawString("OUTPUT BY GROUP",260,40);
  int baseline=380;int[] ticks={40,60,80,100},ys={380,300,220,140};
  FontMetrics fm=g.getFontMetrics();for(int i=0;i<ticks.length;i++){g.setColor(new Color(192,202,210));g.drawLine(130,ys[i],780,ys[i]);g.setColor(Color.BLACK);String v=""+ticks[i];g.drawString(v,115-fm.stringWidth(v),ys[i]+10);}
  g.setColor(Color.DARK_GRAY);g.drawLine(130,100,130,baseline);g.drawLine(130,baseline,780,baseline);
  int[] top={300,220,140,260};String[] names={"ALPHA","BETA","GAMMA","DELTA"};int[] x={182,340,498,656};
  for(int i=0;i<x.length;i++){g.setColor(new Color(38,100,176));g.fillRect(x[i],top[i],82,baseline-top[i]);g.setColor(Color.BLACK);g.drawString(names[i],x[i]+41-fm.stringWidth(names[i])/2,427);}
  g.dispose();ImageIO.write(image,"PNG",out.resolve("original-chart.png").toFile());
  byte[] rgb=raster(image);var glyph=ControlVisualGlyphModel.learn(samples(new Font[]{new Font("SansSerif",0,28),new Font("SansSerif",1,35),new Font("Serif",0,32)}),samples(new Font[]{new Font("SansSerif",0,37),new Font("Serif",1,29)}),samples(new Font[]{new Font("Monospaced",0,34),new Font("Dialog",1,38)}),()->false);
  var recognition=ControlVisualTextLines.inspect(w,h,rgb,ignored->glyph,()->false);
  var measured=ControlImageMeasurements.inspect("Analyze this visual layout",w,h,w,h,rgb,()->false);
  var pane=List.of(new ControlVisualLayoutModel.Candidate("bar_chart",1,1,new ControlVisualLayoutModel.Box(0,0,w,h),"explicit-original-chart-panel"));
  var charts=ControlVisualChartAnalysis.inspect(w,h,rgb,measured,pane,()->false);
  if(charts.size()!=1||charts.get(0).marks().size()!=4)throw new AssertionError("actual bar geometry "+charts);
  var learned=ControlVisualLayoutModel.load(Files.newInputStream(Path.of("android/app/src/main/assets/models/control-layout-model.json.gz")),128L<<20,()->false).inspect(w,h,rgb,measured,recognition,()->false);
  System.out.println("Actual learned candidates: "+learned.candidates()+"; charts: "+learned.charts());
  var layout=learned;if(layout.charts().size()!=1||layout.charts().get(0).marks().size()!=4||!layout.candidates().get(0).evidenceKind().equals("learned-source-trained-classifier"))throw new AssertionError("automatic chart layout "+layout);
  recognition=ControlVisualTextLines.refineChartAxes(w,h,rgb,layout,recognition,ignored->glyph,()->false);
  Files.writeString(out.resolve("evidence.json"),ControlImageEvidence.source(pin(rgb),w,h,w,h,measured,recognition,null,layout).toString());
  System.out.println("Actual measured bars: "+charts+"\nActual OCR source candidates: "+recognition.lines());
 }
}
