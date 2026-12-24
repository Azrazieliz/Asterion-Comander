package com.asterion.control;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.function.BooleanSupplier;

/** Raster-to-line segmentation and calibrated native local glyph inference.
 * A learned model is admitted by the caller only for explicit owner images. */
final class ControlVisualTextLines {
    record GlyphEvidence(int left,int top,int right,int bottom,boolean spaceBefore,boolean admitted,List<ControlVisualGlyphModel.Candidate> alternatives){GlyphEvidence{alternatives=List.copyOf(alternatives);}}
    record Line(String text,String tentative,int left,int top,int right,int bottom,int admitted,int total,String recognitionContext,String contextualModelRevision,int contextualEvaluationExamples,int contextualEvaluationWrong,List<GlyphEvidence> glyphLattice){
        Line(String text,String tentative,int left,int top,int right,int bottom,int admitted,int total){this(text,tentative,left,top,right,bottom,admitted,total,"","",0,0,List.of());}
        Line(String text,String tentative,int left,int top,int right,int bottom,int admitted,int total,String recognitionContext,String contextualModelRevision,int contextualEvaluationExamples,int contextualEvaluationWrong){this(text,tentative,left,top,right,bottom,admitted,total,recognitionContext,contextualModelRevision,contextualEvaluationExamples,contextualEvaluationWrong,List.of());}
        Line{glyphLattice=List.copyOf(glyphLattice);}
    }
    record Panel(int left,int top,int right,int bottom){}
    record InteriorRegion(int panelIndex,int nodeIndex,int left,int top,int right,int bottom,int lineCandidates,boolean resourceAdmitted){}
    record Result(List<Line> lines,ControlVisualGlyphModel.Calibration calibration,String modelRevision,boolean resourceAdmitted,List<Panel> panels,List<InteriorRegion> interiorRegions){
        Result(List<Line> lines,ControlVisualGlyphModel.Calibration calibration,String modelRevision,boolean resourceAdmitted){this(lines,calibration,modelRevision,resourceAdmitted,List.of(),List.of());}
        Result(List<Line> lines,ControlVisualGlyphModel.Calibration calibration,String modelRevision,boolean resourceAdmitted,List<Panel> panels){this(lines,calibration,modelRevision,resourceAdmitted,panels,List.of());}
        Result{lines=List.copyOf(lines);panels=List.copyOf(panels);interiorRegions=List.copyOf(interiorRegions);}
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
    private static List<Row> rows(byte[] ink,int w,int h,boolean interior,BooleanSupplier cancelled)throws InterruptedException{
        int[] horizontal=new int[h],longColumn=new int[w];
        // Edges of panels, windows and separators span many lines. They
        // otherwise join unrelated text rows into one full-height run.
        for(int y=0;y<h;y++){check(cancelled);for(int x=0;x<w;x++)if((ink[y*w+x]&255)>32)longColumn[x]++;}
        for(int y=0;y<h;y++){check(cancelled);int count=0,eligible=0;for(int x=0;x<w;x++)if(longColumn[x]*5<h*3){eligible++;if((ink[y*w+x]&255)>32)count++;}horizontal[y]=count>=eligible*0.80?0:count;}
        var rows=new ArrayList<Row>();for(Box run:runs(horizontal,0,2,2)){
            check(cancelled);int top=run.left,bottom=run.right,height=bottom-top;if(height<5||height>(interior?h*4/5:h/3))continue;
            int[] vertical=new int[w];for(int y=top;y<bottom;y++)for(int x=0;x<w;x++)if(longColumn[x]*5<h*3&&(ink[y*w+x]&255)>32)vertical[x]++;
            var glyphs=new ArrayList<Box>();
            for(Box col:runs(vertical,0,1,0)){int gw=col.width();if(gw<1||gw>height*2)continue;int minY=bottom,maxY=top;
                for(int y=top;y<bottom;y++)for(int x=col.left;x<col.right;x++)if((ink[y*w+x]&255)>32){minY=Math.min(minY,y);maxY=Math.max(maxY,y+1);}
                if(maxY>minY)glyphs.add(new Box(col.left,minY,col.right,maxY));
            }
            // Wide gaps separate independent columns / side-by-side
            // interface elements. Never read unrelated controls as one line.
            if(glyphs.size()>=2){
                int[] widths=glyphs.stream().mapToInt(Box::width).sorted().toArray();
                double separation=Math.max(height*1.65,widths[widths.length/2]*3.2);
                int start=0;for(int i=1;i<=glyphs.size();i++){
                    if(i==glyphs.size()||glyphs.get(i).left-glyphs.get(i-1).right>separation){
                        if(i-start>=2){var group=List.copyOf(glyphs.subList(start,i));
                            int minY=group.stream().mapToInt(Box::top).min().orElse(top),maxY=group.stream().mapToInt(Box::bottom).max().orElse(bottom);
                            rows.add(new Row(new Box(group.get(0).left,minY,group.get(group.size()-1).right,maxY),group));}
                        start=i;
                    }
                }
            }
        }return rows;
    }
    private static void polarity(byte[] gray,byte[] ink,int lo,int hi,boolean dark){
        int range=hi-lo;
        for(int i=0;i<gray.length;i++){int g=gray[i]&255;ink[i]=(byte)(Math.max(0,Math.min(255,((dark?hi-g:g-lo)*255+range/2)/range)));}
    }
    /** Reconstruct locally uniform interface panels by observed persistent
     * raster boundaries, then recognize each panel in its original sample
     * coordinates. No assumption about a specific app or navigation layout. */
    private static int[] panelCuts(byte[] gray,int w,int h,boolean vertical,BooleanSupplier cancelled)throws InterruptedException{
        int extent=vertical?w:h,across=vertical?h:w;var cuts=new ArrayList<Integer>();cuts.add(0);int last=0;
        for(int p=1;p<extent;p++){check(cancelled);int positive=0,negative=0;
            for(int q=0;q<across;q++){
                int a=vertical?q*w+p-1:(p-1)*w+q,b=vertical?q*w+p:p*w+q;
                int diff=(gray[b]&255)-(gray[a]&255);if(diff>24)positive++;else if(diff< -24)negative++;
            }
            if(Math.max(positive,negative)*5>=across*4&&p-last>=12&&extent-p>=12){cuts.add(p);last=p;}
        }cuts.add(extent);return cuts.stream().mapToInt(Integer::intValue).toArray();
    }
    private static List<Row> localRows(byte[] ink,int w,int h,int left,int top,BooleanSupplier cancelled)throws InterruptedException{
        var rows=rows(ink,w,h,false,cancelled);var result=new ArrayList<Row>();
        for(Row row:rows){var glyphs=new ArrayList<Box>();for(Box g:row.glyphs)glyphs.add(new Box(g.left+left,g.top+top,g.right+left,g.bottom+top));Box b=row.box;
            result.add(new Row(new Box(b.left+left,b.top+top,b.right+left,b.bottom+top),List.copyOf(glyphs)));}
        return result;
    }
    private static void retain(List<Line> lines,Line candidate){
        for(int i=0;i<lines.size();i++){Line prior=lines.get(i);
            long overlap=(long)Math.max(0,Math.min(prior.right,candidate.right)-Math.max(prior.left,candidate.left))*Math.max(0,Math.min(prior.bottom,candidate.bottom)-Math.max(prior.top,candidate.top));
            long a=(long)(prior.right-prior.left)*(prior.bottom-prior.top),b=(long)(candidate.right-candidate.left)*(candidate.bottom-candidate.top);
            if(overlap*5>=Math.min(a,b)*4&&Math.min(a,b)*5>=Math.max(a,b)*3){
                double p=(double)prior.admitted/prior.total,c=(double)candidate.admitted/candidate.total;
                if(candidate.admitted>prior.admitted&&c>=p*.85||candidate.admitted==prior.admitted&&c>p)lines.set(i,candidate);
                return;
            }
        }lines.add(candidate);
    }
    private static void recognizeRows(List<Row> rows,byte[] ink,int w,ControlVisualGlyphModel model,List<Line> lines,BooleanSupplier cancelled)throws InterruptedException{
        for(Row row:rows){check(cancelled);StringBuilder text=new StringBuilder(),tentative=new StringBuilder();int admitted=0,previous=-1,ambiguous=0;var lattice=new ArrayList<GlyphEvidence>();int[] widths=row.glyphs.stream().mapToInt(Box::width).sorted().toArray();int[] gaps=new int[row.glyphs.size()-1];for(int i=1;i<row.glyphs.size();i++)gaps[i-1]=row.glyphs.get(i).left-row.glyphs.get(i-1).right;Arrays.sort(gaps);double gap=Math.max(widths[widths.length/2]*.45,gaps[gaps.length/2]*2.5);
            for(Box glyph:row.glyphs){check(cancelled);boolean space=previous>=0&&glyph.left-previous>gap;if(space){text.append(' ');tentative.append(' ');}previous=glyph.right;
                float[] feature=ControlVisualGlyphModel.features(ink,w,glyph.left,glyph.top,glyph.width(),glyph.height(),cancelled);var candidate=model.recognize(feature,cancelled);
                if(candidate.admitted()){text.append(candidate.label());admitted++;}else text.append('�');tentative.append(candidate.label().isEmpty()?"�":candidate.label());
                List<ControlVisualGlyphModel.Candidate> hypotheses=List.of(candidate);
                if(!candidate.admitted()&&ambiguous++<12&&row.glyphs.size()<=64)hypotheses=model.ambiguity(feature,3,cancelled);
                lattice.add(new GlyphEvidence(glyph.left,glyph.top,glyph.right,glyph.bottom,space,candidate.admitted(),hypotheses));
            }
            if(admitted>=2&&admitted*2>=row.glyphs.size())retain(lines,new Line(text.toString(),tentative.toString(),row.box.left,row.box.top,row.box.right,row.box.bottom,admitted,row.glyphs.size(),"","",0,0,lattice));
        }
    }
    static Result inspect(int w,int h,byte[] rgb,ModelProvider provider,BooleanSupplier cancelled)throws InterruptedException{return inspect(w,h,rgb,provider,false,cancelled);}
    static Result inspectInterior(int w,int h,byte[] rgb,ModelProvider provider,BooleanSupplier cancelled)throws InterruptedException{return inspect(w,h,rgb,provider,true,cancelled);}
    private static Result inspect(int w,int h,byte[] rgb,ModelProvider provider,boolean interior,BooleanSupplier cancelled)throws InterruptedException{
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_recognition_extent");
        long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());long required=(long)w*h*2+(w+h)*16L;
        if(required>free/3)return new Result(List.of(),null,"",false);
        byte[] gray=new byte[w*h],ink=new byte[w*h];int[] histogram=new int[256];var lines=new ArrayList<Line>();var panels=new ArrayList<Panel>();ControlVisualGlyphModel model=null;
        try{
            for(int y=0;y<h;y++){check(cancelled);for(int x=0;x<w;x++){int p=y*w+x,at=p*3,g=((rgb[at]&255)*77+(rgb[at+1]&255)*150+(rgb[at+2]&255)*29)>>8;gray[p]=(byte)g;histogram[g]++;}}
            int lo=0,hi=255;while(lo<255&&histogram[lo]==0)lo++;while(hi>0&&histogram[hi]==0)hi--;if(hi-lo<32)return new Result(List.of(),null,"",true);
            for(boolean dark:new boolean[]{true,false}){check(cancelled);polarity(gray,ink,lo,hi,dark);List<Row> rows=rows(ink,w,h,interior,cancelled);if(rows.isEmpty())continue;
                if(model==null){model=provider.load(cancelled);if(model==null)return new Result(List.of(),null,"",false);}
                recognizeRows(rows,ink,w,model,lines,cancelled);
            }
            // Local-contrast candidate pass: independently resolve text on
            // several differently colored panels in the same screenshot.
            // No raw pixels or additional source permissions outlive this call.
            long available=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
            if(((long)w+1)*(h+1)*4L<available/3){
                int[] sum=ControlVisualRaster.integral(w,h,gray,cancelled);
                try{for(int radius:new int[]{Math.max(5,Math.min(w,h)/36),Math.max(9,Math.min(w,h)/15)})for(boolean dark:new boolean[]{true,false}){
                    ControlVisualRaster.localInk(w,h,gray,sum,ink,radius,dark,cancelled);
                    List<Row> local=rows(ink,w,h,interior,cancelled);if(local.isEmpty())continue;
                    if(model==null){model=provider.load(cancelled);if(model==null)return new Result(lines,null,"",false);}
                    recognizeRows(local,ink,w,model,lines,cancelled);
                }}finally{Arrays.fill(sum,0);}
            }
            int[] xs=panelCuts(gray,w,h,true,cancelled),ys=panelCuts(gray,w,h,false,cancelled);
            if(xs.length>2||ys.length>2){
                for(int yi=0;yi+1<ys.length;yi++)for(int xi=0;xi+1<xs.length;xi++){
                    int left=xs[xi],top=ys[yi],pw=xs[xi+1]-left,ph=ys[yi+1]-top;
                    if(pw<12||ph<12)continue;panels.add(new Panel(left,top,left+pw,top+ph));byte[] localGray=new byte[pw*ph],localInk=new byte[pw*ph];int min=255,max=0;
                    try{
                        for(int y=0;y<ph;y++){check(cancelled);System.arraycopy(gray,(top+y)*w+left,localGray,y*pw,pw);for(int x=0;x<pw;x++){int v=localGray[y*pw+x]&255;min=Math.min(min,v);max=Math.max(max,v);}}
                        if(max-min<32)continue;
                        for(boolean dark:new boolean[]{true,false}){
                            polarity(localGray,localInk,min,max,dark);List<Row> panel=localRows(localInk,pw,ph,left,top,cancelled);
                            if(panel.isEmpty())continue;if(model==null){model=provider.load(cancelled);if(model==null)return new Result(lines,null,"",false);}
                            for(int y=0;y<ph;y++)System.arraycopy(localInk,y*pw,ink,(top+y)*w+left,pw);
                            recognizeRows(panel,ink,w,model,lines,cancelled);
                        }
                    }finally{Arrays.fill(localGray,(byte)0);Arrays.fill(localInk,(byte)0);}
                }
            }
            lines.sort(Comparator.comparingInt(Line::top).thenComparingInt(Line::left));return new Result(lines,model==null?null:model.calibration,model==null?"":model.revision,true,panels);
        }finally{Arrays.fill(gray,(byte)0);Arrays.fill(ink,(byte)0);Arrays.fill(histogram,0);}
    }
    /** A measured diagram outline can obscure its own text in the global
     * segmentation pass. Reprocess the exact original interior crop without
     * resizing, generating pixels, or changing the glyph model. Restore all
     * candidate coordinates to the original sample before evidence admission. */
    static Result refineDiagramNodes(int w,int h,byte[] rgb,ControlVisualLayoutModel.Result layout,Result global,ModelProvider provider,BooleanSupplier cancelled)throws InterruptedException{
        if(layout==null||layout.diagrams().isEmpty())return global;
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_diagram_text_extent");
        var lines=new ArrayList<Line>(global==null?List.of():global.lines());var regions=new ArrayList<InteriorRegion>();
        var calibration=global==null?null:global.calibration();String revision=global==null?"":global.modelRevision();boolean admitted=global!=null&&global.resourceAdmitted();
        for(var diagram:layout.diagrams()){int index=0;
            for(var node:diagram.nodes()){index++;check(cancelled);var b=node.bounds();int margin=4,left=b.left()+margin,top=b.top()+margin,right=b.right()-margin,bottom=b.bottom()-margin,cw=right-left,ch=bottom-top;
                if(left<0||top<0||right>w||bottom>h||cw<5||ch<5)continue;
                long required=(long)cw*ch*3,free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
                if(required>free/4){regions.add(new InteriorRegion(diagram.panelIndex(),index,left,top,right,bottom,0,false));continue;}
                byte[] crop=new byte[cw*ch*3];try{for(int y=0;y<ch;y++){check(cancelled);System.arraycopy(rgb,((top+y)*w+left)*3,crop,y*cw*3,cw*3);}
                    Result local=inspectInterior(cw,ch,crop,provider,cancelled);
                    if(!revision.isEmpty()&&!local.modelRevision().isEmpty()&&!revision.equals(local.modelRevision()))throw new IllegalArgumentException("visual_ocr_revision_changed_during_frame");
                    if(revision.isEmpty()&&!local.modelRevision().isEmpty()){revision=local.modelRevision();calibration=local.calibration();}
                    admitted|=local.resourceAdmitted();regions.add(new InteriorRegion(diagram.panelIndex(),index,left,top,right,bottom,local.lines().size(),local.resourceAdmitted()));
                    for(Line line:local.lines())retain(lines,new Line(line.text(),line.tentative(),line.left()+left,line.top()+top,line.right()+left,line.bottom()+top,line.admitted(),line.total()));
                }finally{Arrays.fill(crop,(byte)0);}
            }
        }
        lines.sort(Comparator.comparingInt(Line::top).thenComparingInt(Line::left));return new Result(lines,calibration,revision,admitted,global==null?List.of():global.panels(),regions);
    }

    /** Recover axis and category labels from original chart neighborhoods.
     * A region is proposed from measured bar geometry, not from label content. */
    static Result refineChartAxes(int w,int h,byte[] rgb,ControlVisualLayoutModel.Result layout,Result global,ModelProvider provider,BooleanSupplier cancelled)throws InterruptedException{
        if(layout==null||layout.charts().isEmpty())return global;
        if(w<1||h<1||(long)w*h*3!=rgb.length)throw new IllegalArgumentException("visual_chart_text_extent");
        var lines=new ArrayList<Line>(global==null?List.of():global.lines());
        var calibration=global==null?null:global.calibration();String revision=global==null?"":global.modelRevision();boolean admitted=global!=null&&global.resourceAdmitted();
        for(var chart:layout.charts()){
            check(cancelled);if(chart.marks().size()<3||chart.panelIndex()<1||chart.panelIndex()>layout.candidates().size())continue;
            var panel=layout.candidates().get(chart.panelIndex()-1).bounds();
            int first=chart.marks().stream().mapToInt(ControlVisualChartAnalysis.Mark::left).min().orElse(0),base=chart.marks().stream().mapToInt(ControlVisualChartAnalysis.Mark::bottom).max().orElse(0);
            int top=chart.marks().stream().mapToInt(ControlVisualChartAnalysis.Mark::top).min().orElse(0),margin=Math.max(12,(base-top)/8);
            // Right-aligned numeric ticks precede the plot; categories lie below the measured baseline.
            var regions=new ArrayList<int[]>();regions.add(new int[]{panel.left(),Math.max(panel.top(),top-margin),first,Math.min(panel.bottom(),base+margin)});
            for(var mark:chart.marks()){int pad=Math.max(6,mark.width()/3);regions.add(new int[]{Math.max(panel.left(),mark.left()-pad),base,Math.min(panel.right(),mark.right()+pad),Math.min(panel.bottom(),base+Math.max(margin*3,mark.width()))});}
            for(int[] b:regions){check(cancelled);int l=b[0],t=b[1],r=b[2],d=b[3],cw=r-l,ch=d-t;
                if(l<0||t<0||r>w||d>h||cw<5||ch<5)continue;
                long required=(long)cw*ch*3,free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());if(required>free/4)continue;
                byte[] crop=new byte[cw*ch*3];try{for(int y=0;y<ch;y++){check(cancelled);System.arraycopy(rgb,((t+y)*w+l)*3,crop,y*cw*3,cw*3);}
                    Result local=inspectInterior(cw,ch,crop,provider,cancelled);
                    if(!revision.isEmpty()&&!local.modelRevision().isEmpty()&&!revision.equals(local.modelRevision()))throw new IllegalArgumentException("visual_ocr_revision_changed_during_frame");
                    if(revision.isEmpty()&&!local.modelRevision().isEmpty()){revision=local.modelRevision();calibration=local.calibration();}admitted|=local.resourceAdmitted();
                    for(Line line:local.lines())retain(lines,new Line(line.text(),line.tentative(),line.left()+l,line.top()+t,line.right()+l,line.bottom()+t,line.admitted(),line.total()));
                }finally{Arrays.fill(crop,(byte)0);}
            }
        }
        lines.sort(Comparator.comparingInt(Line::top).thenComparingInt(Line::left));return new Result(lines,calibration,revision,admitted,global==null?List.of():global.panels(),global==null?List.of():global.interiorRegions());
    }

}
