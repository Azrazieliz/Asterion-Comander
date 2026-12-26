package com.asterion.control;

import java.util.Arrays;
import java.util.Locale;
import java.util.function.BooleanSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Measurements of a single owner-selected, white-composited sRGB frame.
 * No document handles, bitmap references or raw image bytes in the result. */
final class ControlImageMeasurements {
    static final String DEFAULT_QUESTION="Measure the dimensions, palette and contrast.";
    static final int MAX_SIDE=2048;
    private static final Pattern PIXEL=Pattern.compile(
        "(?:what (?:color|colour) is (?:the )?)?pixel(?: at)? *\\(?(\\d{1,9}) *, *([0-9]{1,9})\\)?");
    /** Numeric and geometric measurements, not inferred object identities. */
    record Observation(String predicate,java.util.List<Object> values){
        Observation(String predicate,Object... values){this(predicate,java.util.List.of(values));}
    }
    record Result(String answer,String evidence,boolean complete,java.util.List<Observation> observations){
        Result(String answer,String evidence,boolean complete){this(answer,evidence,complete,java.util.List.of());}
        Result{observations=java.util.List.copyOf(observations);}
    }
    private ControlImageMeasurements(){}

    // Identity covers the decoded sample dimensions and exact RGB bytes.
    // It does not claim the compressed original was retained.
    static String bindFrameEvidence(String evidence,String sampleSha256){
        if(sampleSha256==null||!sampleSha256.matches("[0-9a-f]{64}"))throw new IllegalArgumentException("invalid_sample_identity");
        return evidence+" · sample SHA-256 "+sampleSha256;
    }
    static String displayEvidence(String evidence){
        int marker=evidence.lastIndexOf(" · sample SHA-256 ");
        if(marker<0)return evidence;
        String id=evidence.substring(marker+" · sample SHA-256 ".length());
        return id.matches("[0-9a-f]{64}")?evidence.substring(0,marker)+" · sample "+id.substring(0,12):evidence;
    }


    private static String hex(long r,long g,long b){
        return String.format(Locale.ROOT,"#%02X%02X%02X",r,g,b);
    }
    private static String direction(long x,long y,int count,int width,int height){
        int col=(int)((2*x+count)*3/(2L*width*count)),row=(int)((2*y+count)*3/(2L*height*count));
        String vertical=switch(row){case 0->"top";case 2->"bottom";default->"middle";};
        return vertical+" "+switch(col){case 0->"left";case 2->"right";default->"center";};
    }
    private static String share(int count,int total){
        return String.format(Locale.ROOT,"%.1f%%",100.0*count/total);
    }
    private static int colorBin(byte[] rgb,int pixel){
        int i=pixel*3;return (((rgb[i]&255)>>4)<<8)|(((rgb[i+1]&255)>>4)<<4)|((rgb[i+2]&255)>>4);
    }
    private record Region(int first,int count,int minX,int minY,int maxX,int maxY,int perimeter,long red,long green,long blue,
                          long xSum,long ySum,long xxSum,long yySum,long xySum){}
    private static final java.util.Comparator<Region> BEST_REGION=java.util.Comparator.comparingInt(Region::count).reversed().thenComparingInt(Region::first);
    /** Relation evidence competes with the admitted frame and shared native
     * reasoning memory. A display shortlist is not the graph's lifetime limit. */
    private static int graphAdmission(int pixels){
        Runtime runtime=Runtime.getRuntime();long free=runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory());
        long working=(long)pixels*9+(1L<<20); // frontier, component labels, seen bits and overhead
        long nativeEvidence=Math.max(0,free-working)/64; // native structural admission multiplier
        return (int)Math.min(pixels,Math.sqrt(nativeEvidence/2048d)); // conservative pair-evidence working set
    }
    private static void labelNeighbor(byte[] rgb,int next,int bin,int label,int[] labels,Frontier frontier){
        if(labels[next]==0&&colorBin(rgb,next)==bin){labels[next]=label;frontier.push(next);}
    }
    private static void boundary(java.util.TreeMap<Long,Integer> edges,int a,int b){
        if(a==0||b==0||a==b)return;
        long key=((long)Math.min(a,b)<<32)|(Math.max(a,b)&0xffffffffL);
        edges.merge(key,1,Math::addExact);
    }
    private static void strictRelations(java.util.List<Observation> rows,Region a,Region b){
        if(a.maxX()<b.minX())rows.add(new Observation("sample_region_strictly_left_of",a.first(),b.first()));
        else if(b.maxX()<a.minX())rows.add(new Observation("sample_region_strictly_left_of",b.first(),a.first()));
        if(a.maxY()<b.minY())rows.add(new Observation("sample_region_strictly_above",a.first(),b.first()));
        else if(b.maxY()<a.minY())rows.add(new Observation("sample_region_strictly_above",b.first(),a.first()));
        if(enclosesBounds(a,b))rows.add(new Observation("sample_region_bounds_enclose",a.first(),b.first()));
        else if(enclosesBounds(b,a))rows.add(new Observation("sample_region_bounds_enclose",b.first(),a.first()));
    }
    private static boolean enclosesBounds(Region a,Region b){
        return a.minX()<=b.minX()&&a.minY()<=b.minY()&&a.maxX()>=b.maxX()&&a.maxY()>=b.maxY()&&
            (a.minX()<b.minX()||a.minY()<b.minY()||a.maxX()>b.maxX()||a.maxY()>b.maxY());
    }
    /** Exact adjacency of the selected connected color regions. Bounding-box
     * enclosure is explicitly not object containment or semantic identity. */
    private static void sceneGraph(int width,int height,int total,int components,java.util.List<Region> regions,int admitted,
                                   byte[] rgb,Frontier frontier,BooleanSupplier cancelled,java.util.List<Observation> output)throws InterruptedException{
        int count=Math.min(admitted,regions.size());
        if(count==0){output.add(new Observation("sample_region_graph_scope",components,0,false,false));return;}
        int[] labels;
        try{labels=new int[total];}
        catch(OutOfMemoryError unavailable){output.add(new Observation("sample_region_graph_scope",components,0,false,false));return;}
        java.util.ArrayList<Observation> rows=new java.util.ArrayList<>();
        java.util.TreeMap<Long,Integer> edges=new java.util.TreeMap<>();int visited=0;
        try{
            for(int i=0;i<count;i++){
                Region region=regions.get(i);int label=i+1,start=region.first(),bin=colorBin(rgb,start),area=0;
                if(labels[start]!=0)throw new IllegalStateException("region_graph_overlap");
                labels[start]=label;frontier.push(start);
                while(!frontier.empty()){
                    if((visited++&2047)==0&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                    int p=frontier.pop(),x=p%width,y=p/width;area++;
                    if(x>0)labelNeighbor(rgb,p-1,bin,label,labels,frontier);
                    if(x+1<width)labelNeighbor(rgb,p+1,bin,label,labels,frontier);
                    if(y>0)labelNeighbor(rgb,p-width,bin,label,labels,frontier);
                    if(y+1<height)labelNeighbor(rgb,p+width,bin,label,labels,frontier);
                }
                if(area!=region.count())throw new IllegalStateException("region_graph_area_changed");
                rows.add(new Observation("sample_region_moments",region.first(),region.xSum(),region.ySum(),region.xxSum(),region.yySum(),region.xySum(),region.count()));
                rows.add(new Observation("sample_region_touches_frame",region.first(),region.minX()==0,region.minY()==0,region.maxX()==width-1,region.maxY()==height-1));
            }
            for(int y=0;y<height;y++){
                if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                for(int x=0;x<width;x++){int i=y*width+x,a=labels[i];if(a==0)continue;
                    if(x+1<width)boundary(edges,a,labels[i+1]);
                    if(y+1<height)boundary(edges,a,labels[i+width]);
                }
            }
            for(var edge:edges.entrySet()){
                int a=(int)(edge.getKey()>>>32),b=(int)(long)edge.getKey();
                rows.add(new Observation("sample_region_boundary_adjacency",regions.get(a-1).first(),regions.get(b-1).first(),edge.getValue()));
            }
            for(int i=0;i<count;i++){
                if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                for(int j=i+1;j<count;j++)strictRelations(rows,regions.get(i),regions.get(j));
            }
            rows.add(0,new Observation("sample_region_graph_scope",components,count,count==components,true));
            output.addAll(rows);
        }catch(OutOfMemoryError unavailable){
            // A physical grant failure is not a measured adjacency.
            output.add(new Observation("sample_region_graph_scope",components,0,false,false));
        }finally{Arrays.fill(labels,0);rows.clear();edges.clear();}
    }
    private static final class Frontier implements AutoCloseable{
        private int[] stack;private int size;private final int maximum;
        Frontier(int maximum){this.maximum=maximum;stack=new int[Math.min(maximum,4096)];}
        void push(int value){
            if(size==stack.length){
                int[] previous=stack;stack=Arrays.copyOf(previous,Math.min(maximum,previous.length*2));Arrays.fill(previous,0);
                if(size==stack.length)throw new IllegalStateException("region_frontier_extent");
            }
            stack[size++]=value;
        }
        int pop(){return stack[--size];}
        boolean empty(){return size==0;}
        @Override public void close(){Arrays.fill(stack,0);size=0;}
    }
    private static int visitNeighbor(byte[] rgb,int next,int target,java.util.BitSet seen,Frontier frontier){
        if(colorBin(rgb,next)!=target)return 1;
        if(!seen.get(next)){seen.set(next);frontier.push(next);}
        return 0;
    }
    /** Exact 4-neighbor connected components on the admitted sample. Similar
     * color in disconnected places is not a single spatial region. Pixel
     * positions are never promoted to object or identity recognition. */
    private static Result regions(String size,String evidence,boolean scaled,int width,int height,
                                  byte[] rgb,BooleanSupplier cancelled)throws InterruptedException{
        int total=width*height,components=0,visited=0;
        java.util.BitSet seen=new java.util.BitSet(total);
        int admitted=graphAdmission(total),retention=Math.min(total,Math.max(6,admitted));
        java.util.PriorityQueue<Region> retained=new java.util.PriorityQueue<>(Math.min(64,retention),BEST_REGION.reversed());
        try(Frontier frontier=new Frontier(total)){
            for(int start=0;start<total;start++){
                if(seen.get(start))continue;
                int bin=colorBin(rgb,start),count=0,minX=width,minY=height,maxX=-1,maxY=-1,perimeter=0;
                long red=0,green=0,blue=0,xSum=0,ySum=0,xxSum=0,yySum=0,xySum=0;
                seen.set(start);frontier.push(start);
                while(!frontier.empty()){
                    if((visited++&2047)==0&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                    int p=frontier.pop(),x=p%width,y=p/width,i=p*3;count++;
                    minX=Math.min(minX,x);maxX=Math.max(maxX,x);minY=Math.min(minY,y);maxY=Math.max(maxY,y);
                    red+=rgb[i]&255;green+=rgb[i+1]&255;blue+=rgb[i+2]&255;
                    xSum+=x;ySum+=y;xxSum+=(long)x*x;yySum+=(long)y*y;xySum+=(long)x*y;
                    perimeter+=x==0?1:visitNeighbor(rgb,p-1,bin,seen,frontier);
                    perimeter+=x==width-1?1:visitNeighbor(rgb,p+1,bin,seen,frontier);
                    perimeter+=y==0?1:visitNeighbor(rgb,p-width,bin,seen,frontier);
                    perimeter+=y==height-1?1:visitNeighbor(rgb,p+width,bin,seen,frontier);
                }
                components++;
                Region worst=retained.peek();
                if(retained.size()<retention||worst!=null&&count>worst.count()){
                    retained.add(new Region(start,count,minX,minY,maxX,maxY,perimeter,red,green,blue,xSum,ySum,xxSum,yySum,xySum));
                    if(retained.size()>retention)retained.remove();
                }
            }
            if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
            StringBuilder answer=new StringBuilder(size).append("\n").append(components)
                .append(components==1?" connected color region":" connected color regions");
            answer.append(scaled?" · bounds use sampled image coordinates, not exact original pixels":" · full-resolution pixel bounds");
            answer.append("\nLargest regions:");
            java.util.ArrayList<Region> largest=new java.util.ArrayList<>(retained);largest.sort(BEST_REGION);
            java.util.ArrayList<Observation> observations=new java.util.ArrayList<>();
            observations.add(new Observation("sample_connected_color_region_count",components));
            int rank=0;
            for(Region r:largest){
                int half=r.count()/2;
                observations.add(new Observation("sample_connected_color_region",r.first(),r.count(),r.minX(),r.minY(),r.maxX(),r.maxY(),
                    r.perimeter(),hex((r.red()+half)/r.count(),(r.green()+half)/r.count(),(r.blue()+half)/r.count())));
                if(rank++<6)answer.append("\nRegion ").append(rank).append(" · ").append(hex((r.red()+half)/r.count(),(r.green()+half)/r.count(),(r.blue()+half)/r.count()))
                    .append(" · ").append(share(r.count(),total)).append(" · bounds (").append(r.minX()).append(",").append(r.minY())
                    .append(") to (").append(r.maxX()).append(",").append(r.maxY()).append("), inclusive · ")
                    .append(r.perimeter()).append(" sample boundary edges");
            }
            sceneGraph(width,height,total,components,largest,admitted,rgb,frontier,cancelled,observations);
            answer.append("\nRegions are measured color groups, not recognized objects.");
            return new Result(answer.toString(),evidence+" · 4-neighbor connected components · 16 levels per channel · source-bound region graph",true,observations);
        }finally{seen.clear();retained.clear();}
    }
    static boolean exactPixelObjective(String prompt){
        if(prompt==null)return false;
        String question=prompt.strip().toLowerCase(Locale.ROOT).replaceAll("[.?!]+$","").strip();
        return PIXEL.matcher(question).matches()&&(question.contains("(")==question.contains(")"));
    }
    static Result inspect(String prompt,int originalWidth,int originalHeight,int width,int height,
                          byte[] rgb,BooleanSupplier cancelled)throws InterruptedException{
        if(width<1||height<1||width>MAX_SIDE||height>MAX_SIDE||originalWidth<width||originalHeight<height||
           rgb==null||rgb.length!=width*height*3)throw new IllegalArgumentException("invalid_image_frame");
        if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
        boolean scaled=width!=originalWidth||height!=originalHeight;
        String size=originalWidth+" × "+originalHeight+" px";
        String evidence="Local pixel measurements · "+(scaled?"Sampled at "+width+" × "+height:"Full resolution")+" · sRGB · transparency over white";
        String question=prompt.strip().toLowerCase(Locale.ROOT).replaceAll("[.?!]+$","").strip();
        Matcher point=PIXEL.matcher(question);
        if(point.matches()&&(question.contains("(")==question.contains(")"))){
            int x=Integer.parseInt(point.group(1)),y=Integer.parseInt(point.group(2));
            if(x>=originalWidth||y>=originalHeight)return new Result("That point is outside the "+size+" image.",evidence,false);
            if(scaled)return new Result("The original is "+size+". The reduced sample cannot verify that exact pixel.",evidence,false);
            int i=(y*width+x)*3;
            return new Result("Pixel ("+x+", "+y+") is "+hex(rgb[i]&255,rgb[i+1]&255,rgb[i+2]&255)+
                " from the top-left origin.",evidence,true,java.util.List.of(new Observation("original_pixel_srgb",x,y,rgb[i]&255,rgb[i+1]&255,rgb[i+2]&255)));
        }
        if(question.matches("(?:what are (?:the |its )?)?(?:image )?(?:dimensions|resolution|size)")){
            return new Result(size,evidence,true);
        }
        if(question.matches("(?:(?:measure|show|give me) (?:the )?)?(?:connected (?:color|colour) regions|spatial regions|region bounds|image regions)")){
            return regions(size,evidence,scaled,width,height,rgb,cancelled);
        }
        boolean requested=prompt.strip().equalsIgnoreCase(DEFAULT_QUESTION)||
            question.matches("(?:(?:measure|show|give me) (?:the )?)?(?:palette|dominant colou?rs?|contrast|image statistics)");
        // One 4-bit bin per channel. Report the mean of the original samples
        // inside each winning bin, not its quantized corner or a guessed name.
        int bins=4096,n=width*height;
        int[] counts=new int[bins];
        long[] red=new long[bins],green=new long[bins],blue=new long[bins],xs=new long[bins],ys=new long[bins];
        long sum=0,squares=0;
        try{
            for(int y=0;y<height;y++){
                if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                for(int x=0;x<width;x++){
                    int i=(y*width+x)*3,r=rgb[i]&255,g=rgb[i+1]&255,b=rgb[i+2]&255;
                    int bin=((r>>4)<<8)|((g>>4)<<4)|(b>>4);
                    counts[bin]++;red[bin]+=r;green[bin]+=g;blue[bin]+=b;xs[bin]+=x;ys[bin]+=y;
                    int luma=(2126*r+7152*g+722*b+5000)/10000;
                    sum+=luma;squares+=(long)luma*luma;
                }
            }
            double mean=(double)sum/n,rms=Math.sqrt(Math.max(0,(double)squares/n-mean*mean));
            StringBuilder answer=new StringBuilder(size).append(scaled?" · measurements on the reduced image":"");
            answer.append(String.format(Locale.ROOT,"\nMean luma %.1f / 255 · RMS contrast %.1f / 255",mean,rms));
            answer.append("\nLargest color groups by pixel share and average position");
            java.util.ArrayList<Observation> observations=new java.util.ArrayList<>();
            // Integer moments retain exact evidence; consumers can compute the
            // displayed mean and deviation without inheriting rounded text.
            observations.add(new Observation("sample_luma_moments",sum,squares,n));
            for(int rank=0;rank<4;rank++){
                int k=0;
                for(int i=1;i<bins;i++)if(counts[i]>counts[k])k=i;
                int count=counts[k];if(count==0)break;
                int half=count/2;
                observations.add(new Observation("sample_palette_group",k,count,red[k],green[k],blue[k],xs[k],ys[k]));
                answer.append("\n").append(hex((red[k]+half)/count,(green[k]+half)/count,(blue[k]+half)/count))
                    .append(" · ").append(share(count,n)).append(" · ")
                    .append(direction(xs[k],ys[k],count,width,height));
                counts[k]=0;
            }
            Result scene=regions(size,evidence,scaled,width,height,rgb,cancelled);
            observations.addAll(scene.observations());
            if(!requested)answer.insert(0,"I can measure this image, but I couldn’t verify the requested interpretation.\n\n");
            return new Result(answer.toString(),evidence+" · 16 levels per channel for grouping · source-bound region graph (measured geometry, not object recognition)",requested,observations);
        }finally{
            Arrays.fill(counts,0);Arrays.fill(red,0);Arrays.fill(green,0);Arrays.fill(blue,0);
            Arrays.fill(xs,0);Arrays.fill(ys,0);
        }
    }
}
