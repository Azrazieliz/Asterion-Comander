package com.asterion.control;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.Typeface;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.TreeSet;
import java.util.function.BooleanSupplier;

/** Phone-owned supervised OCR for high-contrast raster lines. Input is only
 * an already authorized image; no capture, document-provider access, network,
 * external model, UI action or retained private training is performed here. */
final class ControlImageTextRecognition {
    private record Font(String family,int style,int size){}
    private static volatile ControlVisualGlyphModel base;
    private static volatile ControlVisualGlyphModel numericCandidate;
    private static final Object modelLock=new Object();
    private static void check(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("visual_recognition_cancelled");}
    /** Seed inventory for everyday Latin and Japanese kana interfaces. The
     * raster learner itself accepts arbitrary Unicode labels, not fixed glyph
     * rules. General Kanji, scene text and handwriting remain unqualified. */
    private static TreeSet<Integer> inventory(){
        var labels=new TreeSet<Integer>();int[][] ranges={{0x21,0x7e},{0xa1,0x17f},{0x3001,0x303f},{0x3041,0x30fa}};
        for(int[] range:ranges)for(int cp=range[0];cp<=range[1];cp++)if(Character.isDefined(cp)&&!Character.isWhitespace(cp)&&!Character.isISOControl(cp)&&Character.getType(cp)!=Character.NON_SPACING_MARK)labels.add(cp);
        return labels;
    }
    private static List<ControlVisualGlyphModel.Sample> samples(TreeSet<Integer> labels,Font[] fonts,BooleanSupplier cancelled)throws InterruptedException{
        var samples=new ArrayList<ControlVisualGlyphModel.Sample>();
        for(Font font:fonts){check(cancelled);Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG|Paint.SUBPIXEL_TEXT_FLAG);
            paint.setTypeface(Typeface.create(font.family,font.style));paint.setTextSize(font.size);paint.setColor(Color.BLACK);
            String source="android-font:"+font.family+":"+font.style+":"+font.size;
            for(int cp:labels){check(cancelled);String label=new String(Character.toChars(cp));if(!paint.hasGlyph(label))continue;
                Rect bounds=new Rect();paint.getTextBounds(label,0,label.length(),bounds);if(bounds.width()<1||bounds.height()<1)continue;
                int w=bounds.width()+8,h=bounds.height()+8;Bitmap bitmap=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
                byte[] ink=new byte[w*h];int[] pixels=new int[w*h];
                try{Canvas canvas=new Canvas(bitmap);canvas.drawColor(Color.WHITE);canvas.drawText(label,4-bounds.left,4-bounds.top,paint);bitmap.getPixels(pixels,0,w,0,0,w,h);
                    int left=w,top=h,right=0,bottom=0;
                    for(int y=0;y<h;y++)for(int x=0;x<w;x++){int gray=(pixels[y*w+x]>>>16)&255;int v=255-gray;ink[y*w+x]=(byte)v;if(v>=32){left=Math.min(left,x);top=Math.min(top,y);right=Math.max(right,x+1);bottom=Math.max(bottom,y+1);}}
                    if(right>left&&bottom>top)samples.add(new ControlVisualGlyphModel.Sample(label,ControlVisualGlyphModel.features(ink,w,left,top,right-left,bottom-top,cancelled),source));
                }finally{Arrays.fill(pixels,0);Arrays.fill(ink,(byte)0);bitmap.recycle();}
            }
        }return samples;
    }
    private static ControlVisualGlyphModel model(BooleanSupplier cancelled)throws InterruptedException{
        if(base!=null)return base;
        synchronized(modelLock){if(base!=null)return base;check(cancelled);
            TreeSet<Integer> labels=inventory();
            long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
            // Account for all generated sample vectors and the matcher. No
            // model or capability is fabricated if the phone cannot admit it.
            long required=(long)labels.size()*10*(ControlVisualGlyphModel.FEATURES*4L+1024);
            if(required>free/2)return null;
            var fit=samples(labels,new Font[]{new Font("sans-serif",Typeface.NORMAL,24),new Font("sans-serif",Typeface.BOLD,32),new Font("serif",Typeface.NORMAL,27)},cancelled);
            var held=samples(labels,new Font[]{new Font("sans-serif-condensed",Typeface.NORMAL,29),new Font("serif",Typeface.BOLD,23)},cancelled);
            var evaluation=samples(labels,new Font[]{new Font("monospace",Typeface.NORMAL,25),new Font("sans-serif-medium",Typeface.NORMAL,31)},cancelled);
            if(fit.isEmpty()||held.isEmpty()||evaluation.isEmpty())return null;
            var candidate=ControlVisualGlyphModel.learn(fit,held,evaluation,cancelled);check(cancelled);
            if(candidate.calibration.classes()==0||candidate.calibration.evaluationExamples()==0)return null;
            // The context-specific classifier is independently fit to actual
            // original digit glyphs. Holdout and evaluation retain the other
            // source glyphs as non-digit counterexamples; do not activate an
            // unqualified context model.
            var numericFit=fit.stream().filter(x->x.label().length()==1&&x.label().matches("[0-9.+-]")).toList();
            if(numericFit.size()>=20){
                var contextual=ControlVisualGlyphModel.learn(numericFit,held,evaluation,cancelled);check(cancelled);
                var c=contextual.calibration;
                if(c.classes()>=8&&c.evaluationExamples()>0&&c.evaluationAccepted()>=10&&c.evaluationWrong()*100L<=c.evaluationExamples())numericCandidate=contextual;
            }
            base=candidate;return base;
        }
    }
    static String loadedModelRevision(){ControlVisualGlyphModel m=base;return m==null?"":m.revision;}
    static ControlVisualTextLines.Result inspect(int w,int h,byte[] rgb,BooleanSupplier cancelled)throws InterruptedException{
        return ControlVisualTextLines.inspect(w,h,rgb,ControlImageTextRecognition::model,cancelled);
    }
    static ControlVisualTextLines.Result refineDiagramNodes(int w,int h,byte[] rgb,ControlVisualLayoutModel.Result layout,ControlVisualTextLines.Result recognition,BooleanSupplier cancelled)throws InterruptedException{
        return ControlVisualTextLines.refineChartAxes(w,h,rgb,layout,ControlVisualTextLines.refineDiagramNodes(w,h,rgb,layout,recognition,ControlImageTextRecognition::model,cancelled),ControlImageTextRecognition::model,cancelled);
    }

    static ControlVisualTextLines.Result refineTable(int w,int h,byte[] rgb,ControlVisualTextLines.Result recognition,String objective,BooleanSupplier cancelled)throws Exception{
        return ControlVisualTableRefinement.applicable(objective)?ControlVisualTableRefinement.refine(w,h,rgb,recognition,ControlImageTextRecognition::model,stop->{model(stop);return numericCandidate;},cancelled):recognition;
    }

}
