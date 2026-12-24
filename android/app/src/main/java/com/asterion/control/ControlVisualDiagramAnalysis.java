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
    record Edge(int firstNode,int secondNode,int sampleX1,int sampleY1,int sampleX2,int sampleY2,int supportedSamples,int totalSamples,int colorBin,List<Arrowhead> arrowheads,List<Integer> rasterPath){
        Edge{arrowheads=List.copyOf(arrowheads);rasterPath=List.copyOf(rasterPath);}
        Edge(int a,int b,int x1,int y1,int x2,int y2,int supported,int samples,int color,List<Arrowhead> arrows){this(a,b,x1,y1,x2,y2,supported,samples,color,arrows,List.of());}
    }
    record Diagram(int panelIndex,List<Node> nodes,List<Edge> edges,boolean routingResourceAdmitted,int unresolvedConnectorComponents){
        Diagram{nodes=List.copyOf(nodes);edges=List.copyOf(edges);}
        Diagram(int panel,List<Node> nodes,List<Edge> edges){this(panel,nodes,edges,true,0);}
    }
    record Routing(List<Edge> edges,boolean admitted,int ambiguous,java.util.BitSet ambiguousPixels){Routing{edges=List.copyOf(edges);ambiguousPixels=(java.util.BitSet)ambiguousPixels.clone();}}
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
        for(int retreat=0;retreat<=4;retreat++)for(int backward=7;backward<=Math.min(14,(int)(length*.46));backward++)for(int offset=4;offset<=Math.min(9,backward);offset++){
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
    private static long remainingHeap(){Runtime r=Runtime.getRuntime();return r.maxMemory()-(r.totalMemory()-r.freeMemory());}
    private static boolean plausibleOutline(byte[] rgb,int w,ControlVisualLayoutModel.Box bounds,Node n){
        var box=n.bounds;return contains(bounds,box)&&box.width()>=12&&box.height()>=9&&box.area()<bounds.area()&&
            n.pixels*2L<=box.area()&&n.pixels>=box.width()+box.height()&&outline(rgb,w,n);
    }
    /** Discover panel-local outlines directly from exact quantized pixels. This
     * is independent of the broad scene graph's pair-evidence retention budget.
     * The admitted raster and available heap determine the work, not node count. */
    private static List<Node> localOutlines(byte[] rgb,int w,ControlVisualLayoutModel.Box panel,int bg,BooleanSupplier cancelled)throws InterruptedException{
        int pw=panel.width(),ph=panel.height(),area=Math.multiplyExact(pw,ph);
        if((long)area*5+(1L<<20)>remainingHeap())return List.of();
        var seen=new java.util.BitSet(area);int[] queue=new int[area];var out=new ArrayList<Node>();
        for(int start=0;start<area;start++){
            if((start&4095)==0)ControlVisualRaster.check(cancelled);
            if(seen.get(start))continue;
            int x0=panel.left()+start%pw,y0=panel.top()+start/pw,stroke=color(rgb,w,x0,y0);
            seen.set(start);if(distance(stroke,bg)<3)continue;
            int head=0,tail=0;queue[tail++]=start;int l=x0,r=x0,t=y0,b=y0;
            while(head<tail){
                if((head&2047)==0)ControlVisualRaster.check(cancelled);
                int p=queue[head++],x=p%pw,y=p/pw,xx=panel.left()+x,yy=panel.top()+y;
                l=Math.min(l,xx);r=Math.max(r,xx);t=Math.min(t,yy);b=Math.max(b,yy);
                for(int direction=0;direction<4;direction++){
                    int nx=x+(direction==0?-1:direction==1?1:0),ny=y+(direction==2?-1:direction==3?1:0);
                    if(nx<0||ny<0||nx>=pw||ny>=ph)continue;int q=ny*pw+nx;
                    if(!seen.get(q)&&color(rgb,w,panel.left()+nx,panel.top()+ny)==stroke){seen.set(q);queue[tail++]=q;}
                }
            }
            Node n=new Node(y0*w+x0,new ControlVisualLayoutModel.Box(l,t,r+1,b+1),tail);if(plausibleOutline(rgb,w,panel,n))out.add(n);
        }
        return out;
    }
    private static long pair(int a,int b){return ((long)Math.min(a,b)<<32)|(Math.max(a,b)&0xffffffffL);}
    private static int gapToOutline(int x,int y,ControlVisualLayoutModel.Box b){
        return Math.max(x<b.left()?b.left()-x:x>=b.right()?x-b.right()+1:0,
            y<b.top()?b.top()-y:y>=b.bottom()?y-b.bottom()+1:0);
    }

    /** Segment actual continuous foreground routes outside node interiors.
     * A component touching more than two nodes or an ambiguous boundary is
     * explicit unresolved junction evidence, never a set of invented edges.
     * The BFS witness consists only of supported neighboring source pixels. */
    private static Routing routed(byte[] rgb,int w,ControlVisualLayoutModel.Box panel,List<Node> nodes,int bg,BooleanSupplier cancelled)throws InterruptedException{
        int pw=panel.width(),ph=panel.height(),area=Math.multiplyExact(pw,ph);
        long required=(long)area*48+(long)nodes.size()*128+(1L<<20);
        if(required>remainingHeap())return new Routing(List.of(),false,0,new java.util.BitSet());
        int[] owner=new int[area],near=new int[area],labels=new int[area],parent=new int[area],queue=new int[area];
        for(int i=0;i<nodes.size();i++){
            var b=nodes.get(i).bounds;int id=i+1;
            for(int y=Math.max(panel.top(),b.top()-4);y<Math.min(panel.bottom(),b.bottom()+4);y++)for(int x=Math.max(panel.left(),b.left()-4);x<Math.min(panel.right(),b.right()+4);x++){
                int p=(y-panel.top())*pw+x-panel.left();if(x>=b.left()&&x<b.right()&&y>=b.top()&&y<b.bottom())owner[p]=id;
                else if(near[p]==0)near[p]=id;else if(near[p]!=id)near[p]=-1;
            }
        }
        int component=0,ambiguous=0;long evidenceBytes=0;var edges=new java.util.TreeMap<Long,Edge>();var ambiguousPixels=new java.util.BitSet(area);
        for(int start=0;start<area;start++){
            if((start&4095)==0)ControlVisualRaster.check(cancelled);if(owner[start]!=0||labels[start]!=0)continue;
            int sx=start%pw,sy=start/pw,stroke=color(rgb,w,panel.left()+sx,panel.top()+sy);if(distance(stroke,bg)<3)continue;
            int id=++component,head=0,tail=0;queue[tail++]=start;labels[start]=id;
            var touches=new java.util.TreeSet<Integer>();var closest=new java.util.HashMap<Integer,Integer>();boolean unclear=false;
            while(head<tail){
                if((head&2047)==0)ControlVisualRaster.check(cancelled);
                int p=queue[head++],x=p%pw,y=p/pw;
                if(near[p]>0){int n=near[p];touches.add(n);closest.merge(n,gapToOutline(panel.left()+x,panel.top()+y,nodes.get(n-1).bounds),Math::min);}else if(near[p]<0)unclear=true;
                for(int ny=Math.max(0,y-1);ny<=Math.min(ph-1,y+1);ny++)for(int nx=Math.max(0,x-1);nx<=Math.min(pw-1,x+1);nx++){
                    int q=ny*pw+nx;if(owner[q]!=0||labels[q]!=0)continue;
                    int c=color(rgb,w,panel.left()+nx,panel.top()+ny);
                    if(distance(c,bg)>=3&&distance(c,stroke)<=1){labels[q]=id;queue[tail++]=q;}
                }
            }
            if(touches.size()>2||unclear&&touches.size()>=2){ambiguous++;for(int q=0;q<tail;q++)ambiguousPixels.set(queue[q]);continue;}
            if(touches.size()!=2||tail<7)continue;int a=touches.first(),b=touches.last();long key=pair(a,b);
            // Do not infer direct shortcuts through a larger connected junction.
            // Reuse the component membership for a shortest pixel-supported path.
            for(int i=0;i<tail;i++)parent[queue[i]]=-2;
            int seeds=0;for(int i=0;i<tail;i++){int p=queue[i];if(near[p]==a&&gapToOutline(panel.left()+p%pw,panel.top()+p/pw,nodes.get(a-1).bounds)==closest.get(a)){parent[p]=-1;queue[seeds++]=p;}}
            head=0;tail=seeds;int end=-1;
            while(head<tail){
                if((head&2047)==0)ControlVisualRaster.check(cancelled);
                int p=queue[head++],x=p%pw,y=p/pw;if(near[p]==b&&gapToOutline(panel.left()+x,panel.top()+y,nodes.get(b-1).bounds)==closest.get(b)){end=p;break;}
                for(int ny=Math.max(0,y-1);ny<=Math.min(ph-1,y+1);ny++)for(int nx=Math.max(0,x-1);nx<=Math.min(pw-1,x+1);nx++){
                    int q=ny*pw+nx;if(labels[q]==id&&parent[q]==-2){parent[q]=p;queue[tail++]=q;}
                }
            }
            if(end<0)continue;var path=new ArrayList<Integer>();
            for(int p=end;p!=-1;p=parent[p])path.add((panel.top()+p/pw)*w+panel.left()+p%pw);
            if(path.size()<7)continue;java.util.Collections.reverse(path);
            long extra=(long)path.size()*32+512;if(evidenceBytes+extra>remainingHeap())return new Routing(new ArrayList<>(edges.values()),false,ambiguous,ambiguousPixels);
            evidenceBytes+=extra;int first=path.get(0),last=path.get(path.size()-1),from=path.get(Math.min(path.size()-1,16)),to=path.get(Math.max(0,path.size()-17));
            var arrows=new ArrayList<Arrowhead>();Arrowhead towardA=arrowhead(rgb,w,panel,nodes,a,from%w,from/w,first%w,first/w,stroke),towardB=arrowhead(rgb,w,panel,nodes,b,to%w,to/w,last%w,last/w,stroke);
            if(towardA!=null)arrows.add(towardA);if(towardB!=null)arrows.add(towardB);
            Edge e=new Edge(a,b,first%w,first/w,last%w,last/w,path.size(),path.size(),stroke,arrows,path);
            Edge prior=edges.get(key);if(prior==null||e.rasterPath().size()<prior.rasterPath().size())edges.put(key,e);
        }
        return new Routing(new ArrayList<>(edges.values()),true,ambiguous,ambiguousPixels);
    }
    /** Cheap source-supported straight-line proposals retain anti-aliased
     * and slightly discontinuous strokes from the preceding visual analyzer,
     * without quadratic full tracing of every distant outline pair. */
    private static boolean straightPotential(byte[] rgb,int w,ControlVisualLayoutModel.Box panel,List<Node> nodes,int a,int b,int bg,java.util.BitSet ambiguous){
        var first=nodes.get(a).bounds;var second=nodes.get(b).bounds;
        double ax=centerX(first),ay=centerY(first),bx=centerX(second),by=centerY(second),dx=bx-ax,dy=by-ay;
        int[] start=pointOutside(first,ax,ay,dx,dy),end=pointOutside(second,bx,by,-dx,-dy);
        double length=Math.hypot(end[0]-start[0],end[1]-start[1]);if(length<7)return false;
        int[] bins=new int[7*25];int count=0;int[] votes=new int[7*25];
        for(int sample=1;sample<=7;sample++){
            int x=(int)Math.round(start[0]+(end[0]-start[0])*sample/8d),y=(int)Math.round(start[1]+(end[1]-start[1])*sample/8d);
            int[] local=new int[25];int n=0;
            for(int oy=-2;oy<=2;oy++)for(int ox=-2;ox<=2;ox++){
                int xx=x+ox,yy=y+oy;if(xx<panel.left()||xx>=panel.right()||yy<panel.top()||yy>=panel.bottom())continue;
                if(ambiguous.get((yy-panel.top())*panel.width()+xx-panel.left()))return false;
                int c=color(rgb,w,xx,yy);if(distance(c,bg)<3)continue;
                boolean seen=false;for(int z=0;z<n;z++)if(local[z]==c)seen=true;if(!seen)local[n++]=c;
            }
            for(int z=0;z<count;z++){boolean found=false;for(int k=0;k<n;k++)if(distance(bins[z],local[k])<=1){found=true;break;}if(found)votes[z]++;}
            for(int k=0;k<n;k++){boolean found=false;for(int z=0;z<count;z++)if(bins[z]==local[k]){found=true;break;}if(!found){bins[count]=local[k];votes[count++]=1;}}
        }
        boolean plausible=false;for(int i=0;i<count;i++)if(votes[i]>=4){plausible=true;break;}if(!plausible)return false;
        int steps=(int)Math.ceil(length);for(int i=0;i<=steps;i++){int x=(int)Math.round(start[0]+(end[0]-start[0])*i/(double)steps),y=(int)Math.round(start[1]+(end[1]-start[1])*i/(double)steps);
            if(x>=panel.left()&&x<panel.right()&&y>=panel.top()&&y<panel.bottom()&&ambiguous.get((y-panel.top())*panel.width()+x-panel.left()))return false;}
        return true;
    }
    static List<Diagram> inspect(int w,int h,byte[] rgb,ControlImageMeasurements.Result measured,List<ControlVisualLayoutModel.Candidate> panels,BooleanSupplier cancelled)throws InterruptedException{
        var diagrams=new ArrayList<Diagram>();int panelIndex=0;
        for(var panel:panels){panelIndex++;if(!"flow_diagram".equals(panel.label()))continue;ControlVisualRaster.check(cancelled);var bounds=panel.bounds();int bg=background(rgb,w,bounds);
            var byBounds=new java.util.LinkedHashMap<ControlVisualLayoutModel.Box,Node>();
            for(var observation:measured.observations()){
                if(!"sample_connected_color_region".equals(observation.predicate())||observation.values().size()!=8)continue;var v=observation.values();
                if(!(v.get(0) instanceof Integer first&&v.get(1) instanceof Integer count&&v.get(2) instanceof Integer l&&v.get(3) instanceof Integer t&&v.get(4) instanceof Integer r&&v.get(5) instanceof Integer bottom))continue;
                Node node=new Node(first,new ControlVisualLayoutModel.Box(l,t,r+1,bottom+1),count);if(plausibleOutline(rgb,w,bounds,node))byBounds.put(node.bounds,node);
            }
            for(Node node:localOutlines(rgb,w,bounds,bg,cancelled))byBounds.putIfAbsent(node.bounds,node);
            // Flat connector topology uses top-level outlined nodes. Small
            // enclosed outlines can be glyphs or interior decorations, and
            // must not invalidate an otherwise measurable diagram. Nested
            // group semantics remain a separate unresolved interpretation.
            var rawNodes=new ArrayList<>(byBounds.values());var nodes=new ArrayList<Node>();
            for(Node candidate:rawNodes)if(rawNodes.stream().noneMatch(outer->outer!=candidate&&outer.bounds.area()>candidate.bounds.area()&&contains(outer.bounds,candidate.bounds)))nodes.add(candidate);
            if(nodes.size()<2)continue;
            nodes.sort(Comparator.comparingInt((Node n)->n.bounds.top()).thenComparingInt(n->n.bounds.left()));
            boolean overlap=false;for(int i=0;i<nodes.size();i++)for(int j=i+1;j<nodes.size();j++)if(nodes.get(i).bounds.intersection(nodes.get(j).bounds)>0)overlap=true;if(overlap)continue;
            Routing routing=routed(rgb,w,bounds,nodes,bg,cancelled);var edges=new ArrayList<Edge>();
            for(Edge route:routing.edges()){
                ControlVisualRaster.check(cancelled);Edge direct=link(rgb,w,h,bounds,nodes,route.firstNode()-1,route.secondNode()-1,bg,cancelled);
                // Preserve exact straight-line evidence for existing diagrams;
                // curved/orthogonal routes retain the actual pixel-path witness.
                edges.add(direct==null?route:direct);
            }
            var found=new java.util.HashSet<Long>();for(Edge edge:edges)found.add(pair(edge.firstNode(),edge.secondNode()));
            for(int i=0;i<nodes.size();i++)for(int j=i+1;j<nodes.size();j++){
                ControlVisualRaster.check(cancelled);
                if(found.contains(pair(i+1,j+1))||!straightPotential(rgb,w,bounds,nodes,i,j,bg,routing.ambiguousPixels()))continue;
                Edge edge=link(rgb,w,h,bounds,nodes,i,j,bg,cancelled);if(edge!=null)edges.add(edge);
            }
            edges.sort(Comparator.comparingInt(Edge::firstNode).thenComparingInt(Edge::secondNode));
            if(!edges.isEmpty()||routing.ambiguous()>0||!routing.admitted())diagrams.add(new Diagram(panelIndex,nodes,edges,routing.admitted(),routing.ambiguous()));
        }return List.copyOf(diagrams);
    }
}
