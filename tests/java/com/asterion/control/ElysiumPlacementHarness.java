package com.asterion.control;
import java.util.Random;
public final class ElysiumPlacementHarness {
    private static void require(boolean condition,String message){if(!condition)throw new AssertionError(message);}
    private static void inBounds(ElysiumPlacement p,int w,int h,int baseW,int baseH){
        int width=p.width(w,baseW),height=p.height(h,baseH),x=p.x(w,width),y=p.y(h,height);
        require(width>=1&&height>=1&&width<=w&&height<=h,"Rendered size escapes usable frame");
        require(x>=0&&y>=0&&x+width<=w&&y+height<=h,"Placement escapes usable frame");
        require(Double.isFinite(p.horizontal)&&Double.isFinite(p.vertical)&&Double.isFinite(p.scale),"Corrupt persistent placement");
    }
    public static void main(String[] args){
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
