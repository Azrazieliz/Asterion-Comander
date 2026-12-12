package com.asterion.control;
import java.util.Random;
public final class ElysiumPlacementHarness {
    private static void require(boolean condition,String message){if(!condition)throw new AssertionError(message);}
    private static void inBounds(ElysiumPlacement p,int w,int h,int baseW,int baseH){
        int width=p.width(w,baseW),height=p.height(h,baseH),x=p.x(w,width),y=p.y(h,height);
        require(width>=1&&height>=1&&width<=w&&height<=h,"Rendered size escapes usable frame");
        require(x>=0&&y>=0&&x+width<=w&&y+height<=h,"Placement escapes usable frame");
        require(Double.isFinite(p.horizontal)&&Double.isFinite(p.vertical)&&Double.isFinite(p.scale),"Corrupt persistent placement");
        ElysiumPlacement.Frame frame=p.fit(w,h,baseW,baseH,48);
        require(frame.x()>=0&&frame.y()>=0&&frame.x()+frame.width()<=w&&frame.y()+frame.height()<=h,"Fitted bounds");
        require(frame.width()>=Math.min(w,48)&&frame.height()>=Math.min(h,48),"Accessible hit area lost");
        ElysiumPlacement moved=p.move(frame.x(),h,w,h,frame.width(),frame.height());
        require(moved.horizontal==p.horizontal&&moved.scale==p.scale,"Unmoved horizontal anchor changed");
        moved=p.move(w,frame.y(),w,h,frame.width(),frame.height());
        require(moved.vertical==p.vertical&&moved.scale==p.scale,"Unmoved vertical anchor changed");
    }
    private static void narrowViewport() {
        ElysiumPlacement owner=new ElysiumPlacement(.88,.36,1.6);
        int width=owner.width(155,96),height=owner.height(500,146);
        int x=owner.x(155,width);
        ElysiumPlacement vertical=owner.move(x,150,155,500,width,height);
        int expected=owner.x(800,owner.width(800,96)),actual=vertical.x(800,vertical.width(800,96));
        require(actual==expected,"vertical drag at one pixel of horizontal travel changed restored x: "+expected+" -> "+actual);
        int shortHeight=height+1,y=owner.y(shortHeight,height);
        ElysiumPlacement horizontal=owner.move(200,y,700,shortHeight,width,height);
        require(horizontal.vertical==owner.vertical,"horizontal drag lost the vertical owner anchor");
        require(horizontal.scale==owner.scale&&vertical.scale==owner.scale,"moving reset the size override");
        ElysiumPlacement.Frame large=owner.fit(800,500,96,146,48);
        ElysiumPlacement.Frame narrow=owner.fit(40,500,96,146,48);
        ElysiumPlacement.Frame shortFrame=owner.fit(500,40,96,146,48);
        require(narrow.width()==40&&narrow.height()==61,"narrow overlay must shrink both dimensions");
        require(shortFrame.width()==48&&shortFrame.height()==40,"preserve accessible target on short displays");
        require(large.width()==154&&large.height()==234,"explicit size override");
        require(large.equals(owner.fit(800,500,96,146,48)),"viewport restoration changed the preferred frame");
        require(owner.fit(0,0,96,146,48).equals(new ElysiumPlacement.Frame(0,0,1,1)),"collapsed frame fallback");
    }
    public static void main(String[] args){
        narrowViewport();
        Random random=new Random(0xE1751);
        for(int i=0;i<20000;i++){
            int w=1+random.nextInt(8192),h=1+random.nextInt(8192),baseW=1+random.nextInt(1024),baseH=1+random.nextInt(2048);
            ElysiumPlacement p=new ElysiumPlacement(random.nextDouble()*4-2,random.nextDouble()*4-2,random.nextDouble()*4-1);
            inBounds(p,w,h,baseW,baseH);inBounds(p,h,w,baseW,baseH);
            ElysiumPlacement moved=p.move(random.nextInt(),random.nextInt(),w,h,p.width(w,baseW),p.height(h,baseH));inBounds(moved,w,h,baseW,baseH);inBounds(moved,h,w,baseW,baseH);
        }
        ElysiumPlacement corrupt=new ElysiumPlacement(Double.NaN,Double.POSITIVE_INFINITY,Double.NEGATIVE_INFINITY);inBounds(corrupt,360,760,96,146);
        ElysiumPlacement large=new ElysiumPlacement(1,1,1.6);require(large.width(360,Integer.MAX_VALUE)==360,"Oversize width should fit frame");require(large.height(760,Integer.MAX_VALUE)==760,"Oversize height should fit frame");
        ElysiumPlacement corner=new ElysiumPlacement(1,1,1);require(corner.x(360,96)==264&&corner.y(760,146)==614,"Corner position changed");require(corner.x(760,96)==664&&corner.y(360,146)==214,"Rotation lost normalized anchor");
        ElysiumPlacement start=corner.move(0,0,360,760,96,146);require(start.x(760,96)==0&&start.y(360,146)==0,"Drag origin was not preserved");
        System.out.println("elysium_placement_passed: random drag, rotation, scaling, corrupt state, tiny frames");
    }
}
