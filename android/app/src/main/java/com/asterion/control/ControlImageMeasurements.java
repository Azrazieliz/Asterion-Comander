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
    record Result(String answer,String evidence,boolean complete){}
    private ControlImageMeasurements(){}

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
                " from the top-left origin.",evidence,true);
        }
        if(question.matches("(?:what are (?:the |its )?)?(?:image )?(?:dimensions|resolution|size)")){
            return new Result(size,evidence,true);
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
            for(int rank=0;rank<4;rank++){
                int k=0;
                for(int i=1;i<bins;i++)if(counts[i]>counts[k])k=i;
                int count=counts[k];if(count==0)break;
                int half=count/2;
                answer.append("\n").append(hex((red[k]+half)/count,(green[k]+half)/count,(blue[k]+half)/count))
                    .append(" · ").append(share(count,n)).append(" · ")
                    .append(direction(xs[k],ys[k],count,width,height));
                counts[k]=0;
            }
            if(!requested)answer.insert(0,"I can measure this image, but I couldn’t verify the requested interpretation.\n\n");
            return new Result(answer.toString(),evidence+" · 16 levels per channel for grouping",requested);
        }finally{
            Arrays.fill(counts,0);Arrays.fill(red,0);Arrays.fill(green,0);Arrays.fill(blue,0);
            Arrays.fill(xs,0);Arrays.fill(ys,0);
        }
    }
}
