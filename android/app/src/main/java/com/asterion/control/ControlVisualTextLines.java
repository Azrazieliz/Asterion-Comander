package com.asterion.control;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.function.BooleanSupplier;

/** Raster-to-line segmentation and calibrated native local glyph inference.
 * A learned model is admitted by the caller only for explicit owner images. */
final class ControlVisualTextLines {
    record Line(String text,String tentative,int left,int top,int right,int bottom,int admitted,int total){}
    record Result(List<Line> lines,ControlVisualGlyphModel.Calibration calibration,String modelRevision,boolean resourceAdmitted){
        Result{lines=List.copyOf(lines);}
        boolean hasCandidates(){return !lines.isEmpty();}
    }
    interface ModelProvider{ControlVisualGlyphModel load(BooleanSupplier cancelled)throws InterruptedException;}
    private record Box(int left,int top,int right,int bottom){int width(){return right-left;}int height(){return bottom-top;}}
    private record Row(Box box,List<Box> glyphs){}
    private static void check(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean())throw new InterruptedException("visual_recognition_cancelled");}
    private static List<Box> runs(int[] counts,int offset,int threshold,int gap){
        var result=new ArrayList<Box>();int start=-1,last=-1;for(int i=0;i<counts.length;i++){if(counts[i]>=threshold){if(start<0)start=i;last=i;}else if(start>=0&&i-last>gap){result.add(new Box(offset+start,0,offset+last+1,0));start=-1;last=-1;}}
        if(start>=0)result.add(new Box(offset+start,0,offset+last+1,0));return result;
    }
    private static List<Row> rows(byte[] ink,int w,int h,BooleanSupplier cancelled)throws InterruptedException{
        int[] horizontal=new int[h];
        for(int y=0;y<h;y++){check(cancelled);int count=0;for(int x=0;x<w;x++)if((ink[y*w+x]&255)>32)count++;horizontal[y]=count>=w*0.75?0:count;}
        var rows=new ArrayList<Row>();for(Box run:runs(horizontal,0,2,2)){
            check(cancelled);int top=run.left,bottom=run.right,height=bottom-top;if(height<5||height>h/3)continue;
            int[] vertical=new int[w];for(int y=top;y<bottom;y++)for(int x=0;x<w;x++)if((ink[y*w+x]&255)>32)vertical[x]++;
            var glyphs=new ArrayList<Box>();
            for(Box col:runs(vertical,0,1,0)){int gw=col.width();if(gw<1||gw>height*2)continue;int minY=bottom,maxY=top;
                for(int y=top;y<bottom;y++)for(int x=col.left;x<col.right;x++)if((ink[y*w+x]&255)>32){minY=Math.min(minY,y);maxY=Math.max(maxY,y+1);}
                if(maxY>minY)glyphs.add(new Box(col.left,minY,col.right,maxY));
            }
            if(glyphs.size()>=2)rows.add(new Row(new Box(glyphs.get(0).left,top,glyphs.get(glyphs.size()-1).right,bottom),List.copyOf(glyphs)));
        }return rows;
    }
    private static void polarity(byte[] gray,byte[] ink,int lo,int hi,boolean dark){
        int range=hi-lo;
        for(int i=0;i<gray.length;i++){int g=gray[i]&255;ink[i]=(byte)(Math.max(0,Math.min(255,((dark?hi-g:g-lo)*255+range/2)/range)));}
    }
    static Result inspect(int w,int h,byte[] rgb,ModelProvider provider,BooleanSupplier cancelled)throws InterruptedException{
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_recognition_extent");
        long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());long required=(long)w*h*2+(w+h)*16L;
        if(required>free/3)return new Result(List.of(),null,"",false);
        byte[] gray=new byte[w*h],ink=new byte[w*h];int[] histogram=new int[256];var lines=new ArrayList<Line>();ControlVisualGlyphModel model=null;
        try{
            for(int y=0;y<h;y++){check(cancelled);for(int x=0;x<w;x++){int p=y*w+x,at=p*3,g=((rgb[at]&255)*77+(rgb[at+1]&255)*150+(rgb[at+2]&255)*29)>>8;gray[p]=(byte)g;histogram[g]++;}}
            int lo=0,hi=255;while(lo<255&&histogram[lo]==0)lo++;while(hi>0&&histogram[hi]==0)hi--;if(hi-lo<32)return new Result(List.of(),null,"",true);
            for(boolean dark:new boolean[]{true,false}){check(cancelled);polarity(gray,ink,lo,hi,dark);List<Row> rows=rows(ink,w,h,cancelled);if(rows.isEmpty())continue;
                if(model==null){model=provider.load(cancelled);if(model==null)return new Result(List.of(),null,"",false);}
                for(Row row:rows){check(cancelled);StringBuilder text=new StringBuilder(),tentative=new StringBuilder();int admitted=0,previous=-1;int[] widths=row.glyphs.stream().mapToInt(Box::width).sorted().toArray();int[] gaps=new int[row.glyphs.size()-1];for(int i=1;i<row.glyphs.size();i++)gaps[i-1]=row.glyphs.get(i).left-row.glyphs.get(i-1).right;Arrays.sort(gaps);double gap=Math.max(widths[widths.length/2]*.3,gaps[gaps.length/2]*2.2);
                    for(Box glyph:row.glyphs){check(cancelled);if(previous>=0&&glyph.left-previous>gap){text.append(' ');tentative.append(' ');}previous=glyph.right;
                        var candidate=model.recognize(ControlVisualGlyphModel.features(ink,w,glyph.left,glyph.top,glyph.width(),glyph.height(),cancelled),cancelled);
                        if(candidate.admitted()){text.append(candidate.label());admitted++;}else text.append('\ufffd');tentative.append(candidate.label().isEmpty()?"�":candidate.label());
                    }
                    // Report recognition hypotheses only, never inferred actions
                    // or claimed exact OCR. Do not retain raw private pixels.
                    if(admitted>=2&&admitted*2>=row.glyphs.size())lines.add(new Line(text.toString(),tentative.toString(),row.box.left,row.box.top,row.box.right,row.box.bottom,admitted,row.glyphs.size()));
                }
            }
            lines.sort(Comparator.comparingInt(Line::top).thenComparingInt(Line::left));return new Result(lines,model==null?null:model.calibration,model==null?"":model.revision,true);
        }finally{Arrays.fill(gray,(byte)0);Arrays.fill(ink,(byte)0);Arrays.fill(histogram,0);}
    }
}
