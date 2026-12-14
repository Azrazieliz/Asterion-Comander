package com.asterion.control;

import java.util.List;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Random;
import java.util.concurrent.atomic.AtomicInteger;

public final class EH05VisualLineLayoutTest {
    static int checks;
    static ControlVisualLineLayout.Glyph g(String id,String text,int left,int right){
        return new ControlVisualLineLayout.Glyph(id,text,left,0,right,10);
    }
    static void expect(boolean accepted){checks++;if(!accepted)throw new AssertionError("check "+checks);}
    static ControlVisualLineLayout.Result measure(ControlVisualLineLayout.Glyph... glyphs)throws Exception{
        return ControlVisualLineLayout.measure(List.of(glyphs),()->false);
    }
    public static void main(String[] args)throws Exception{
        var a=g("a","1",0,5);var b=g("b","2",6,10);var c=g("c","m",25,30);var d=g("d","m",31,36);
        var result=measure(d,b,c,a);
        expect(result.state().equals("separated_runs"));
        expect(result.runs().size()==2&&result.runs().get(0).candidate().equals("12")&&result.runs().get(1).candidate().equals("mm"));
        expect(result.runs().get(0).glyphs().equals(List.of(a,b)));
        expect(result.gaps().size()==3&&result.gaps().get(1).pixels()==15&&result.gaps().get(1).separated());
        expect(result.gaps().get(0).pixels()==1&&!result.gaps().get(0).separated());
        expect(result.runs().get(1).left()==25&&result.runs().get(1).right()==36);
        expect(measure(g("a","1",0,5),g("b","m",15,19)).state().equals("single_run"));
        expect(measure(g("a","1",0,5),g("b","m",16,19)).state().equals("separated_runs"));
        expect(measure(a,g("b","2",4,10)).state().equals("overlapping_glyphs"));
        expect(measure(a,g("a","2",6,10)).state().equals("invalid_glyph_geometry"));
        expect(measure(a,new ControlVisualLineLayout.Glyph("b","2",6,10,10,20)).state().equals("no_common_baseline_band"));
        expect(measure(g("a","12",0,5)).state().equals("invalid_glyph_geometry"));
        expect(measure(g("a","1",0,0)).state().equals("invalid_glyph_geometry"));
        expect(measure().state().equals("empty"));
        for(String glyph:new String[]{"\u05d0","\u0628","\u0661","\u0301","\u200f","\u202e"," ","\u0000","\ud800"}){
            var unresolved=measure(a,g("x",glyph,20,25));
            expect(unresolved.state().equals("reading_order_unresolved")&&unresolved.runs().isEmpty());
            expect(unresolved.gaps().size()==1&&unresolved.gaps().get(0).pixels()==15);
        }
        expect(measure(g("a","\ud840\udc00",0,5)).runs().get(0).candidate().equals("\ud840\udc00"));
        try{ControlVisualLineLayout.measure(List.of(a),()->true);throw new AssertionError("not cancelled");}
        catch(InterruptedException expected){checks++;}
        AtomicInteger polls=new AtomicInteger();
        try{ControlVisualLineLayout.measure(List.of(a,b,c,d),()->polls.incrementAndGet()==4);throw new AssertionError("not cancelled");}
        catch(InterruptedException expected){checks++;}
        Random random=new Random(20261214);
        for(int i=0;i<120;i++){
            int x=random.nextInt(20),split=2+random.nextInt(5),count=split+2+random.nextInt(5);
            ArrayList<ControlVisualLineLayout.Glyph> glyphs=new ArrayList<>();StringBuilder left=new StringBuilder(),right=new StringBuilder();
            for(int j=0;j<count;j++){
                if(j==split)x+=11;
                String value=Integer.toString(random.nextInt(10));
                if(j<split)left.append(value);else right.append(value);
                glyphs.add(g(Integer.toString(j),value,x,x+4));x+=4;
            }
            Collections.shuffle(glyphs,random);
            var row=ControlVisualLineLayout.measure(glyphs,()->false);
            expect(row.state().equals("separated_runs")&&row.runs().size()==2);
            expect(row.runs().get(0).candidate().equals(left.toString())&&row.runs().get(1).candidate().equals(right.toString()));
            expect(row.gaps().stream().filter(ControlVisualLineLayout.Gap::separated).count()==1);
        }
        System.out.println("EH05 visual layout checks: "+checks);
    }
}
