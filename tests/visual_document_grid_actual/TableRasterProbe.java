package com.asterion.control;
import java.awt.*;import java.awt.image.BufferedImage;import java.nio.file.*;import javax.imageio.ImageIO;
/** Independent original raster fixture. Native code receives only the
 * production OCR/evidence receipt, never the source table strings. */
public class TableRasterProbe{
 public static void main(String[] args)throws Exception{
  Path out=Path.of(args[0]);Files.createDirectories(out);int w=1100,h=670;
  BufferedImage im=new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);
  Graphics2D g=im.createGraphics();g.setColor(Color.WHITE);g.fillRect(0,0,w,h);g.setColor(Color.BLACK);
  g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING,RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
  g.setFont(new Font("SansSerif",Font.PLAIN,36));g.drawString("WORK SUMMARY",40,50);
  String[][] table={{"TEAM","DONE","OPEN","SCORE"},{"ALPHA","24","12","78"},{"BETA","31","10","92"},{"GAMMA","18","27","61"},{"DELTA","29","14","86"},{"OMEGA","22","19","74"},{"SIGMA","35","08","95"}};
  int[] x={40,350,605,870};
  for(int row=0;row<table.length;row++){int y=115+row*75;g.setFont(new Font("SansSerif",Font.PLAIN,36));FontMetrics fm=g.getFontMetrics();
   for(int col=0;col<4;col++){String v=table[row][col];int px=col==0||row==0?x[col]:x[col]+120-fm.stringWidth(v);g.drawString(v,px,y);}
  }g.setColor(Color.DARK_GRAY);g.setFont(new Font("SansSerif",Font.PLAIN,24));g.drawString("GENERATED REPORT",40,640);g.dispose();
  ImageIO.write(im,"PNG",out.resolve("original.png").toFile());byte[] rgb=ChartEvidenceProbe.raster(im);
  var fit=ChartEvidenceProbe.samples(new Font[]{new Font("SansSerif",0,28),new Font("SansSerif",1,35),new Font("Serif",0,32)});
  var selection=ChartEvidenceProbe.samples(new Font[]{new Font("SansSerif",0,37),new Font("Serif",1,29)});
  var held=ChartEvidenceProbe.samples(new Font[]{new Font("Monospaced",0,34),new Font("Dialog",1,38)});
  var glyph=ControlVisualGlyphModel.learn(fit,selection,held,()->false);
  var rec=ControlVisualTextLines.inspect(w,h,rgb,ignored->glyph,()->false);
  if(args.length>1){System.out.println("Global OCR before native grid feedback: "+rec.lines());
      if(args[1].equals("--context")){
       var numeric=ControlVisualGlyphModel.learn(fit.stream().filter(sample->sample.label().matches("[0-9.+-]")).toList(),selection,held,()->false);
       System.out.println("Independent contextual recognition evaluation: "+numeric.calibration);
       rec=ControlVisualTableRefinement.refine(w,h,rgb,rec,ignored->glyph,ignored->numeric,()->false);
      }else if(args[1].equals("--refine"))rec=ControlVisualTableRefinement.refine(w,h,rgb,rec,ignored->glyph,()->false);
  }
  var measured=ControlImageMeasurements.inspect("Read the entire report",w,h,w,h,rgb,()->false);
  Files.writeString(out.resolve("evidence.json"),ControlImageEvidence.source(ChartEvidenceProbe.pin(rgb),w,h,w,h,measured,rec,null,null).toString());
  System.out.println("Original raster OCR candidates: "+rec.lines());
 }
}
