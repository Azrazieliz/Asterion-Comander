package com.asterion.control;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.function.BooleanSupplier;

/** Recover source-measured diagram nodes and visible connector geometry, not
 * logical causation. Nodes are bounded outline regions;
 * links require an actual continuous sampled stroke between their outlines. */
final class ControlVisualDiagramAnalysis {
    record Node(int first,ControlVisualLayoutModel.Box bounds,int pixels){}
    record Arrowhead(int towardNode,int tipX,int tipY,int backwardLength,int wingOffset,int firstWingSupport,int secondWingSupport,int wingSamples){}
    record Edge(int firstNode,int secondNode,int sampleX1,int sampleY1,int sampleX2,int sampleY2,int supportedSamples,int totalSamples,int colorBin,List<Arrowhead> arrowheads){Edge{arrowheads=List.copyOf(arrowheads);}}
    record Diagram(int panelIndex,List<Node> nodes,List<Edge> edges){Diagram{nodes=List.copyOf(nodes);edges=List.copyOf(edges);}}
    private static int color(byte[] rgb,int w,int x,int y){int i=(y*w+x)*3;return (((rgb[i]&255)>>4)<<8)|(((rgb[i+1]&255)>>4)<<4)|((rgb[i+2]&255)>>4);}
    private static int distance(int a,int b){return Math.max(Math.abs((a>>8)-(b>>8)),Math.max(Math.abs(((a>>4)&15)-((b>>4)&15)),Math.abs((a&15)-(b&15))));}
    private static boolean contains(ControlVisualLayoutModel.Box p,ControlVisualLayoutModel.Box b){return p.intersection(b)==b.area();}
    private static double centerX(ControlVisualLayoutModel.Box b){return (b.left()+b.right()-1)*.5;}
    private static double centerY(ControlVisualLayoutModel.Box b){return (b.top()+b.bottom()-1)*.5;}
    private static boolean outline(byte[] rgb,int w,Node n){
        var b=n.bounds;int c=color(rgb,w,n.first%w,n.first/w),good=0,total=0;
        int tx=Math.max(2,b.width()/7),ty=Math.max(2,b.height()/7);
        for(int x=b.left()+tx;x<b.right()-tx;x++){total+=2;boolean top=false,bottom=false;
            for(int d=0;d<Math.min(3,b.height()/3);d++){top|=distance(color(rgb,w,x,b.top()+d),c)<=1;bottom|=distance(color(rgb,w,x,b.bottom()-1-d),c)<=1;}
            if(top)good++;if(bottom)good++;
        }
        for(int y=b.top()+ty;y<b.bottom()-ty;y++){total+=2;boolean left=false,right=false;
            for(int d=0;d<Math.min(3,b.width()/3);d++){left|=distance(color(rgb,w,b.left()+d,y),c)<=1;right|=distance(color(rgb,w,b.right()-1-d,y),c)<=1;}
            if(left)good++;if(right)good++;
        }
        return total>0&&good*5>=total*4;
    }
    private static int background(byte[] rgb,int w,ControlVisualLayoutModel.Box b){
        int[] counts=new int[4096];int best=0;int step=Math.max(1,Math.min(b.width(),b.height())/32);
        for(int y=b.top();y<b.bottom();y+=step)for(int x=b.left();x<b.right();x+=step){int c=color(rgb,w,x,y);if(++counts[c]>counts[best])best=c;}
        return best;
    }
    private static int[] pointOutside(ControlVisualLayoutModel.Box b,double cx,double cy,double dx,double dy){
        double tx=dx==0?Double.POSITIVE_INFINITY:(dx>0?b.right()-cx:cx-b.left()+1)/Math.abs(dx);
        double ty=dy==0?Double.POSITIVE_INFINITY:(dy>0?b.bottom()-cy:cy-b.top()+1)/Math.abs(dy);
        double t=Math.min(tx,ty);return new int[]{(int)Math.round(cx+t*dx),(int)Math.round(cy+t*dy)};
    }
    private static boolean outsideNodes(int x,int y,List<Node> nodes,ControlVisualLayoutModel.Box panel){
        if(x<panel.left()||y<panel.top()||x>=panel.right()||y>=panel.bottom())return false;
        for(Node n:nodes){var b=n.bounds();if(x>=b.left()&&x<b.right()&&y>=b.top()&&y<b.bottom())return false;}return true;
    }
    private static boolean wingPixel(byte[] rgb,int w,int x,int y,int stroke,List<Node> nodes,ControlVisualLayoutModel.Box panel){
        for(int dy=-1;dy<=1;dy++)for(int dx=-1;dx<=1;dx++){int xx=x+dx,yy=y+dy;if(outsideNodes(xx,yy,nodes,panel)&&distance(color(rgb,w,xx,yy),stroke)<=1)return true;}return false;
    }
    /** A connector's endpoint gets a direction hypothesis only if two
     * distinct off-axis, original same-color wings are actually supported.
     * Proximity to a box or source reading order alone establishes nothing. */
    private static Arrowhead arrowhead(byte[] rgb,int w,ControlVisualLayoutModel.Box panel,List<Node> nodes,int node,int x0,int y0,int x1,int y1,int stroke){
        double length=Math.hypot(x1-x0,y1-y0);if(length<16)return null;
        double dx=(x1-x0)/length,dy=(y1-y0)/length;Arrowhead best=null;int bestScore=0;
        for(int retreat=1;retreat<=4;retreat++)for(int backward=7;backward<=Math.min(14,(int)(length*.46));backward++)for(int offset=4;offset<=Math.min(9,backward);offset++){
            int tipX=(int)Math.round(x1-retreat*dx),tipY=(int)Math.round(y1-retreat*dy);
            if(!wingPixel(rgb,w,tipX,tipY,stroke,nodes,panel))continue;
            int yes=0,no=0,total=0;boolean valid=true;
            for(int step=1;step<=backward;step++){double spread=(double)step*offset/backward;if(spread<3.0)continue;total++;
                double along=step;int ax=(int)Math.round(tipX-along*dx-spread*dy),ay=(int)Math.round(tipY-along*dy+spread*dx),bx=(int)Math.round(tipX-along*dx+spread*dy),by=(int)Math.round(tipY-along*dy-spread*dx);
                if(!outsideNodes(ax,ay,nodes,panel)||!outsideNodes(bx,by,nodes,panel)){valid=false;break;}
                if(wingPixel(rgb,w,ax,ay,stroke,nodes,panel))yes++;if(wingPixel(rgb,w,bx,by,stroke,nodes,panel))no++;
            }
            int score=Math.min(yes,no);if(valid&&total>=4&&yes*5>=total*4&&no*5>=total*4&&score>bestScore){bestScore=score;best=new Arrowhead(node,tipX,tipY,backward,offset,yes,no,total);}
        }return best;
    }
    private static Edge link(byte[] rgb,int w,int h,ControlVisualLayoutModel.Box panel,List<Node> nodes,int a,int b,int bg,BooleanSupplier cancelled)throws InterruptedException{
        var first=nodes.get(a).bounds;var second=nodes.get(b).bounds;
        double ax=centerX(first),ay=centerY(first),bx=centerX(second),by=centerY(second),dx=bx-ax,dy=by-ay;
        if(first.intersection(second)>0||Math.hypot(dx,dy)<8)return null;
        int[] start=pointOutside(first,ax,ay,dx,dy),end=pointOutside(second,bx,by,-dx,-dy);
        int x0=start[0],y0=start[1],x1=end[0],y1=end[1];double length=Math.hypot(x1-x0,y1-y0);
        if(length<7||length>Math.hypot(dx,dy)||((x1-x0)*dx+(y1-y0)*dy)<=0)return null;
        int samples=(int)Math.ceil(length)+1;int[] votes=new int[4096];int[][] observed=new int[samples][];
        for(int i=0;i<samples;i++){if((i&63)==0)ControlVisualRaster.check(cancelled);double p=i/(double)(samples-1);int x=(int)Math.round(x0+p*(x1-x0)),y=(int)Math.round(y0+p*(y1-y0));
            // A third node on the proposed stroke makes the direct edge ambiguous.
            for(int k=0;k<nodes.size();k++)if(k!=a&&k!=b){var box=nodes.get(k).bounds;if(x>=box.left()&&x<box.right()&&y>=box.top()&&y<box.bottom())return null;}
            if(x<panel.left()||y<panel.top()||x>=panel.right()||y>=panel.bottom())return null;
            int[] local=new int[25];int count=0;
            for(int oy=-2;oy<=2;oy++)for(int ox=-2;ox<=2;ox++){
                int xx=x+ox,yy=y+oy;if(xx<panel.left()||xx>=panel.right()||yy<panel.top()||yy>=panel.bottom())continue;
                int c=color(rgb,w,xx,yy);if(distance(c,bg)<3)continue;boolean seen=false;for(int z=0;z<count;z++)if(local[z]==c)seen=true;
                if(!seen){local[count++]=c;votes[c]++;}
            }
            observed[i]=java.util.Arrays.copyOf(local,count);
        }
        int stroke=0;for(int c=1;c<votes.length;c++)if(votes[c]>votes[stroke])stroke=c;
        if(votes[stroke]<samples/3)return null;
        int supported=0,gap=0,maxGap=0;
        for(int i=0;i<samples;i++){
            boolean found=false;for(int c:observed[i])if(distance(c,stroke)<=1){found=true;break;}
            if(found){supported++;gap=0;}else{gap++;maxGap=Math.max(maxGap,gap);}
        }
        if(supported*5<samples*4||maxGap>Math.max(3,samples/12))return null;
        var arrows=new ArrayList<Arrowhead>();Arrowhead towardSecond=arrowhead(rgb,w,panel,nodes,b+1,x0,y0,x1,y1,stroke),towardFirst=arrowhead(rgb,w,panel,nodes,a+1,x1,y1,x0,y0,stroke);
        if(towardFirst!=null)arrows.add(towardFirst);if(towardSecond!=null)arrows.add(towardSecond);
        return new Edge(a+1,b+1,x0,y0,x1,y1,supported,samples,stroke,arrows);
    }
    static List<Diagram> inspect(int w,int h,byte[] rgb,ControlImageMeasurements.Result measured,List<ControlVisualLayoutModel.Candidate> panels,BooleanSupplier cancelled)throws InterruptedException{
        var diagrams=new ArrayList<Diagram>();int panelIndex=0;
        for(var panel:panels){panelIndex++;if(!"flow_diagram".equals(panel.label()))continue;ControlVisualRaster.check(cancelled);var bounds=panel.bounds();var nodes=new ArrayList<Node>();
            for(var observation:measured.observations()){
                if(!"sample_connected_color_region".equals(observation.predicate())||observation.values().size()!=8)continue;var v=observation.values();
                if(!(v.get(0) instanceof Integer first&&v.get(1) instanceof Integer count&&v.get(2) instanceof Integer l&&v.get(3) instanceof Integer t&&v.get(4) instanceof Integer r&&v.get(5) instanceof Integer bottom))continue;
                var box=new ControlVisualLayoutModel.Box(l,t,r+1,bottom+1);if(!contains(bounds,box)||box.width()<12||box.height()<9||box.area()*100<bounds.area()||box.area()*3>bounds.area()||count*2L>box.area()||count<box.width()+box.height())continue;
                Node node=new Node(first,box,count);if(outline(rgb,w,node))nodes.add(node);
            }
            // Pair reasoning is bounded by the current admitted panel, not by
            // withholding diagram content. Leave oversized/ambiguous graphs unresolved.
            if(nodes.size()<2||nodes.size()>128)continue;
            nodes.sort(Comparator.comparingInt((Node n)->n.bounds.top()).thenComparingInt(n->n.bounds.left()));
            boolean overlap=false;for(int i=0;i<nodes.size();i++)for(int j=i+1;j<nodes.size();j++)if(nodes.get(i).bounds.intersection(nodes.get(j).bounds)>0)overlap=true;if(overlap)continue;
            int bg=background(rgb,w,bounds);var edges=new ArrayList<Edge>();
            for(int i=0;i<nodes.size();i++)for(int j=i+1;j<nodes.size();j++){ControlVisualRaster.check(cancelled);Edge edge=link(rgb,w,h,bounds,nodes,i,j,bg,cancelled);if(edge!=null)edges.add(edge);}
            if(!edges.isEmpty())diagrams.add(new Diagram(panelIndex,nodes,edges));
        }return List.copyOf(diagrams);
    }
}
