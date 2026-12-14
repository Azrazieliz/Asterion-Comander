package com.asterion.control;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.function.BooleanSupplier;

/** Geometry-only layout of acquired single-code-point candidates.
 * A run is not an OCR transcript, a word, or an actionable target. */
final class ControlVisualLineLayout {
    record Glyph(String id,String text,int left,int top,int right,int bottom){}
    record Run(List<Glyph> glyphs,String candidate,int left,int top,int right,int bottom){}
    record Gap(String before,String after,int pixels,int followingHeight,boolean separated){}
    record Result(String state,List<Run> runs,List<Gap> gaps){}
    private ControlVisualLineLayout(){}
    private static void running(BooleanSupplier stop)throws InterruptedException{
        if(Thread.currentThread().isInterrupted()||stop!=null&&stop.getAsBoolean())
            throw new InterruptedException("visual_layout_cancelled");
    }
    private static Result unresolved(String state){return new Result(state,List.of(),List.of());}
    static Result measure(List<Glyph> input,BooleanSupplier stop)throws InterruptedException{
        running(stop);
        if(input.isEmpty())return unresolved("empty");
        ArrayList<Glyph> ordered=new ArrayList<>(input);
        HashSet<String> ids=new HashSet<>();
        int commonTop=0,commonBottom=Integer.MAX_VALUE;
        boolean directionUnresolved=false;
        for(Glyph glyph:ordered){
            running(stop);
            if(glyph==null||glyph.id()==null||glyph.id().isBlank()||!ids.add(glyph.id())||
                glyph.left()<0||glyph.top()<0||glyph.right()<=glyph.left()||glyph.bottom()<=glyph.top()||
                glyph.text()==null||glyph.text().codePointCount(0,glyph.text().length())!=1)
                return unresolved("invalid_glyph_geometry");
            commonTop=Math.max(commonTop,glyph.top());commonBottom=Math.min(commonBottom,glyph.bottom());
            int point=glyph.text().codePointAt(0),type=Character.getType(point);
            if(Character.isISOControl(point)||Character.isWhitespace(point)||Character.isSpaceChar(point)||
                type==Character.FORMAT||type==Character.SURROGATE||type==Character.UNASSIGNED||
                type==Character.NON_SPACING_MARK||type==Character.ENCLOSING_MARK||type==Character.COMBINING_SPACING_MARK)
                directionUnresolved=true;
            switch(Character.getDirectionality(point)){
                case Character.DIRECTIONALITY_LEFT_TO_RIGHT,Character.DIRECTIONALITY_EUROPEAN_NUMBER,
                    Character.DIRECTIONALITY_EUROPEAN_NUMBER_SEPARATOR,Character.DIRECTIONALITY_EUROPEAN_NUMBER_TERMINATOR,
                    Character.DIRECTIONALITY_COMMON_NUMBER_SEPARATOR,Character.DIRECTIONALITY_OTHER_NEUTRALS -> {}
                default -> directionUnresolved=true;
            }
        }
        if(commonTop>=commonBottom)return unresolved("no_common_baseline_band");
        ordered.sort(Comparator.comparingInt(Glyph::left));
        ArrayList<Gap> gaps=new ArrayList<>();
        Glyph prior=null;
        for(Glyph glyph:ordered){
            running(stop);
            if(prior!=null){
                if(glyph.left()<prior.right())return unresolved("overlapping_glyphs");
                int pixels=glyph.left()-prior.right(),height=glyph.bottom()-glyph.top();
                gaps.add(new Gap(prior.id(),glyph.id(),pixels,height,pixels>height));
            }
            prior=glyph;
        }
        // Keep measured geometry for scripts requiring unimplemented ordering
        // or shaping, but never concatenate their candidates in visual order.
        if(directionUnresolved)return new Result("reading_order_unresolved",List.of(),List.copyOf(gaps));
        ArrayList<Run> runs=new ArrayList<>();
        ArrayList<Glyph> current=new ArrayList<>();
        for(int i=0;i<ordered.size();i++){
            running(stop);
            if(i>0&&gaps.get(i-1).separated()){
                runs.add(run(current));current.clear();
            }
            current.add(ordered.get(i));
        }
        runs.add(run(current));running(stop);
        return new Result(runs.size()==1?"single_run":"separated_runs",List.copyOf(runs),List.copyOf(gaps));
    }
    private static Run run(List<Glyph> glyphs){
        int top=Integer.MAX_VALUE,bottom=0;
        StringBuilder text=new StringBuilder();
        for(Glyph glyph:glyphs){
            text.append(glyph.text());top=Math.min(top,glyph.top());bottom=Math.max(bottom,glyph.bottom());
        }
        return new Run(List.copyOf(glyphs),text.toString(),glyphs.get(0).left(),top,
            glyphs.get(glyphs.size()-1).right(),bottom);
    }
}
