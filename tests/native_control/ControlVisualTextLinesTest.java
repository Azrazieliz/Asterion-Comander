package com.asterion.control;
import java.awt.*;
import java.awt.image.BufferedImage;
import java.util.ArrayList;
import java.util.List;
public class ControlVisualTextLinesTest{
 static List<ControlVisualGlyphModel.Sample> samples(Font[] fonts)throws Exception{
  var out=new ArrayList<ControlVisualGlyphModel.Sample>();
  for(Font f:fonts)for(char c='A';c<='Z';c++){
   BufferedImage b=new BufferedImage(100,100,BufferedImage.TYPE_INT_RGB);Graphics2D g=b.createGraphics();g.setColor(Color.WHITE);g.fillRect(0,0,100,100);g.setColor(Color.BLACK);g.setFont(f);g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);g.drawString(""+c,10,60);g.dispose();
   byte[] ink=new byte[10000];int left=100,right=0,top=100,bottom=0;
   for(int y=0;y<100;y++)for(int x=0;x<100;x++){int v=255-(b.getRGB(x,y)&255);ink[y*100+x]=(byte)v;if(v>=32){left=Math.min(left,x);right=Math.max(right,x+1);top=Math.min(top,y);bottom=Math.max(bottom,y+1);}}
   if(right>left&&bottom>top)out.add(new ControlVisualGlyphModel.Sample(""+c,ControlVisualGlyphModel.features(ink,100,left,top,right-left,bottom-top,()->false),f.getFamily()+":"+f.getStyle()+":"+f.getSize()));
  }return out;
 }
 record Fixture(int width,int height,byte[] pixels,ControlVisualTextLines.Result result){}
 static ControlVisualGlyphModel learnedModel()throws Exception{
  return ControlVisualGlyphModel.learn(samples(new Font[]{new Font("SansSerif",0,28),new Font("SansSerif",1,35),new Font("Serif",0,32)}),samples(new Font[]{new Font("SansSerif",0,37),new Font("Serif",1,29)}),samples(new Font[]{new Font("Monospaced",0,34),new Font("Dialog",1,38)}),()->false);
 }
 static Fixture fixture()throws Exception{
  var model=learnedModel();
  if(model.calibration.evaluationExamples()==0||model.calibration.evaluationCorrect()==0||model.calibration.evaluationWrong()!=0)throw new AssertionError("independent rendered-font recognition did not establish the reported bounded behavior: "+model.calibration);
  int w=360,h=86;BufferedImage b=new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);Graphics2D g=b.createGraphics();g.setColor(Color.WHITE);g.fillRect(0,0,w,h);g.setColor(Color.BLACK);g.setFont(new Font("SansSerif",0,30));g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);g.drawString("NEXUS READY",14,50);g.dispose();
  byte[] rgb=new byte[w*h*3];for(int y=0;y<h;y++)for(int x=0;x<w;x++){int p=b.getRGB(x,y),i=(y*w+x)*3;rgb[i]=(byte)(p>>>16);rgb[i+1]=(byte)(p>>>8);rgb[i+2]=(byte)p;}
  var result=ControlVisualTextLines.inspect(w,h,rgb,ignored->model,()->false);
  if(!result.hasCandidates())throw new AssertionError("No line recognition candidate");
  var line=result.lines().get(0);
  if(!"NEXUS READY".equals(line.tentative())||line.admitted()<2||line.admitted()>line.total()||line.left()<0||line.right()>w)throw new AssertionError("Unexpected recognition or geometry: "+result);
  var blank=new byte[w*h*3];java.util.Arrays.fill(blank,(byte)255);
  if(ControlVisualTextLines.inspect(w,h,blank,ignored->model,()->false).hasCandidates())throw new AssertionError("Blank image invented text");
  return new Fixture(w,h,rgb,result);
 }
 static Fixture mixedPanels()throws Exception{
  var model=learnedModel();int w=640,h=160;var b=new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);var g=b.createGraphics();
  g.setColor(new Color(244,245,248));g.fillRect(0,0,320,h);g.setColor(new Color(38,51,70));g.fillRect(320,0,320,h);
  g.setFont(new Font("SansSerif",0,27));g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
  g.setColor(new Color(20,25,32));g.drawString("NEXUS READY",24,72);g.setColor(new Color(235,240,246));g.drawString("CONTROL ACTIVE",344,72);g.dispose();
  byte[] rgb=new byte[w*h*3];for(int y=0;y<h;y++)for(int x=0;x<w;x++){int v=b.getRGB(x,y),i=(y*w+x)*3;rgb[i]=(byte)(v>>>16);rgb[i+1]=(byte)(v>>>8);rgb[i+2]=(byte)v;}
  var result=ControlVisualTextLines.inspect(w,h,rgb,ignored->model,()->false);
  if(result.panels().size()!=2||result.panels().get(0).right()!=320||result.panels().get(1).left()!=320||
      result.lines().stream().noneMatch(l->l.tentative().equals("NEXUS READY")&&l.right()<320)||
      result.lines().stream().noneMatch(l->l.tentative().equals("CONTROL ACTIVE")&&l.left()>320))throw new AssertionError("Independent panel layout or text not recovered: "+result);
  return new Fixture(w,h,rgb,result);
 }
 public static void main(String[] args)throws Exception{
  Fixture f=fixture();Fixture m=mixedPanels();System.out.println("Measured separate panels and candidates: "+m.result.panels()+" / "+m.result.lines());System.out.println("actual independent generated glyph evaluation "+f.result.calibration()+"; actual unseen rendered line "+f.result.lines().get(0));
 }
}
