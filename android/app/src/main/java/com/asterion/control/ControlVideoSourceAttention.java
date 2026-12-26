package com.asterion.control;

import java.util.ArrayDeque;
import java.util.Arrays;
import org.json.JSONObject;

/** Low-cost source attention over actual decoder-delivered working pixels.
 * It selects already-authorized source windows for more detailed analysis;
 * source appearance change does not establish a scene cut, physical motion,
 * object identity, event meaning, or a request for new capture.
 */
final class ControlVideoSourceAttention {
    record Signal(double globalTileDifference,double strongestTileDifference,double luminanceHistogramDifference,double gradientDifference,double composite,double rollingMedian,double robustDeviation,int actualSampleCount,boolean salient){
        JSONObject evidence()throws Exception{return new JSONObject().put("actualGlobalSourceTileColorDifference",globalTileDifference)
            .put("actualStrongestSourceTileColorDifference",strongestTileDifference).put("actualSourceLuminanceHistogramDifference",luminanceHistogramDifference)
            .put("actualSourceGradientDistributionDifference",gradientDifference).put("uncalibratedNativeSourceAppearanceChangeScore",composite)
            .put("actualRecentSourceChangeMedian",rollingMedian).put("actualRecentSourceChangeRobustDeviation",robustDeviation)
            .put("actualLowDetailSampledPixelCount",actualSampleCount).put("sourceAppearanceSalienceCandidate",salient).put("physicalMotionOrMeaningEstablished",false);}
    }
    private record Signature(int width,int height,double[] rgb,double[] luma,double[] edge){}
    private Signature previous;
    private final ArrayDeque<Double> recent=new ArrayDeque<>();
    private static double median(double[] data){if(data.length==0)return 0;Arrays.sort(data);return data[data.length/2];}
    private static double lum(byte[] rgb,int i){return (54*(rgb[i]&255)+183*(rgb[i+1]&255)+19*(rgb[i+2]&255))/256.0;}
    private static Signature signature(byte[] rgb,int w,int h){
        double[] tiles=new double[48],hist=new double[16],edge=new double[16];int[] counts=new int[16],edges=new int[16];
        int total=0;for(int y=0;y<h;y+=2)for(int x=0;x<w;x+=2){total++;
            int t=Math.min(3,y*4/h)*4+Math.min(3,x*4/w),at=(y*w+x)*3;counts[t]++;
            for(int k=0;k<3;k++)tiles[t*3+k]+=(rgb[at+k]&255)/255.0;
            double v=lum(rgb,at);hist[Math.min(15,(int)(v/16))]++;
            if(x+1<w&&y+1<h){edge[t]+=(Math.abs(v-lum(rgb,at+3))+Math.abs(v-lum(rgb,at+3*w)))/510.0;edges[t]++;}
        }
        for(int i=0;i<16;i++){for(int k=0;k<3;k++)tiles[i*3+k]/=Math.max(1,counts[i]);hist[i]/=Math.max(1,total);edge[i]/=Math.max(1,edges[i]);}
        return new Signature(w,h,tiles,hist,edge);
    }
    Signal observe(byte[] rgb,int w,int h){
        Signature current=signature(rgb,w,h),old=previous;previous=current;if(old==null||old.width!=w||old.height!=h){recent.clear();return new Signal(0,0,0,0,0,0,0,((w+1)/2)*((h+1)/2),false);}
        double mean=0,peak=0,hist=0,edge=0;for(int i=0;i<16;i++){double diff=0;for(int k=0;k<3;k++)diff+=Math.abs(current.rgb[i*3+k]-old.rgb[i*3+k])/3;mean+=diff/16;peak=Math.max(peak,diff);hist+=Math.abs(current.luma[i]-old.luma[i])/2;edge+=Math.abs(current.edge[i]-old.edge[i])/16;}
        double score=0.36*mean+0.38*peak+0.16*hist+0.10*edge;
        double[] values=recent.stream().mapToDouble(Double::doubleValue).toArray();double center=median(values);double[] deviations=recent.stream().mapToDouble(x->Math.abs(x-center)).toArray();double mad=1.4826*median(deviations);
        boolean salient=recent.size()>=2&&score>Math.max(0.06,center+Math.max(0.025,2.8*mad))&&peak>0.08;
        if(recent.size()>=36)recent.removeFirst();recent.addLast(score);
        return new Signal(mean,peak,hist,edge,score,center,mad,((w+1)/2)*((h+1)/2),salient);
    }
}
