package com.asterion.control;

/** Local-only fit, zoom, pan and inverse pointer mapping. No Windows operation
 * is performed by a two-finger gesture. Keep the actual displayed raster bound. */
final class DesktopViewport {
  static final double MAX_ZOOM=5;
  private int vw,vh,rw,rh;
  double zoom=1,tx=0,ty=0;
  boolean configure(int viewWidth,int viewHeight,int rasterWidth,int rasterHeight){
    if(vw==viewWidth&&vh==viewHeight&&rw==rasterWidth&&rh==rasterHeight)return false;
    vw=viewWidth;vh=viewHeight;rw=rasterWidth;rh=rasterHeight;
    reset();return true;
  }
  void reset(){zoom=1;tx=ty=0;}
  boolean ready(){return vw>0&&vh>0&&rw>0&&rh>0;}
  double fit(){return ready()?Math.min((double)vw/rw,(double)vh/rh):0;}
  double scale(){return fit()*zoom;}
  double left(){return (vw-rw*scale())/2+tx;}
  double top(){return (vh-rh*scale())/2+ty;}
  private static double clamp(double value,double extent){return Math.max(-extent,Math.min(extent,value));}
  void transform(double oldX,double oldY,double newX,double newY,double ratio){
    if(!ready()||!Double.isFinite(oldX)||!Double.isFinite(oldY)||!Double.isFinite(newX)||
       !Double.isFinite(newY)||!Double.isFinite(ratio)||ratio<=0)return;
    double next=Math.max(1,Math.min(MAX_ZOOM,zoom*ratio)), factor=next/zoom;
    tx=(newX-vw/2.0)-(oldX-vw/2.0-tx)*factor;
    ty=(newY-vh/2.0)-(oldY-vh/2.0-ty)*factor;
    zoom=next;
    tx=clamp(tx,Math.max(0,(rw*scale()-vw)/2));
    ty=clamp(ty,Math.max(0,(rh*scale()-vh)/2));
  }
  /** Decode only the resolution useful at the current display scale. The
   * same physical monitor geometry remains authoritative across sample changes.
   * Reserve headroom for several concurrently retained/decoded ARGB buffers. */
  static int decodeSample(int width,int height,double physicalToView,long maximumHeapBytes){
    if(width<1||height<1)return 1;
    long pixelBudget=Math.max(1,maximumHeapBytes/24);
    if(!Double.isFinite(physicalToView)||physicalToView<=0){
      // Initial frame, before the view is measured. Prefer a bounded preview.
      pixelBudget=Math.min(pixelBudget,3_000_000L);
    }
    int sample=1;
    while(((width+(long)sample-1)/sample)*((height+(long)sample-1)/sample)>pixelBudget)
      sample*=2;
    if(Double.isFinite(physicalToView)&&physicalToView>0){
      // A mildly enlarged sample is sufficient near fit. As a pinch uncovers
      // detail, the next frame retains more native pixels, up to original scale.
      while(sample<Math.max(width,height)&&physicalToView*sample*2<=1.25)
        sample*=2;
    }
    return sample;
  }
  double sampledScaleX(int sampledWidth){return ready()&&sampledWidth>0?scale()*rw/sampledWidth:0;}
  double sampledScaleY(int sampledHeight){return ready()&&sampledHeight>0?scale()*rh/sampledHeight:0;}
  int[] point(float x,float y,int monitorWidth,int monitorHeight){
    if(!ready()||!Float.isFinite(x)||!Float.isFinite(y)||monitorWidth<1||monitorHeight<1||
       x<0||y<0||x>=vw||y>=vh)return null;
    double u=(x-left())/scale(),v=(y-top())/scale();
    if(u<0||v<0||u>=rw||v>=rh)return null;
    return new int[]{Math.min(monitorWidth-1,(int)(u*monitorWidth/rw)),
                     Math.min(monitorHeight-1,(int)(v*monitorHeight/rh))};
  }
}
