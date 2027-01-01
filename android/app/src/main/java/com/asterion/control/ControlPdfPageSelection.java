package com.asterion.control;

import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Page selectors are PDF addressing, not semantic interpretation. Preserve
 * every explicitly requested page/range, including descending references.
 */
final class ControlPdfPageSelection {
    private static final Pattern ADDRESS = Pattern.compile(
        "(?iu)(?<![\\p{L}\\p{N}])(?:pages?|pp?\\.)\\s*(\\d{1,9})(?:\\s*(?:[-–—]|to\\b|à|through\\b)\\s*(\\d{1,9}))?");
    private ControlPdfPageSelection(){}
    static TreeSet<Integer> explicit(String text,int count){
        TreeSet<Integer> selected=new TreeSet<>();
        Matcher m=ADDRESS.matcher(text);
        while(m.find()){
            long first=Long.parseLong(m.group(1)),last=m.group(2)==null?first:Long.parseLong(m.group(2));
            // Do not reinterpret a lone invalid address as an in-range one.
            long lower=Math.max(1L,Math.min(first,last)),upper=Math.min((long)count,Math.max(first,last));
            for(long p=lower;p<=upper;p++)selected.add((int)p);
        }
        return selected;
    }
    record Extent(int width,int height){long rasterBytes(){return 2L*width*height;}}
    /** Choose the best aspect-preserving render that fits an explicit page's
     * share. The caller separately admits exact text bytes and proven overhead.
     * An allocation below the minimum native usable raster is unresolved, not
     * synthetic pixel evidence. */
    static Extent extent(int width,int height,long rasterBytes){
        if(width<=0||height<=0||rasterBytes<2L*48*48)return null;
        double scale=Math.min(Math.min(2.,960./Math.max(width,height)),Math.sqrt((double)rasterBytes/(2.0*width*height)));
        int w=(int)Math.floor(width*scale),h=(int)Math.floor(height*scale);
        if(w<48||h<48)return null;
        return new Extent(w,h);
    }
}
