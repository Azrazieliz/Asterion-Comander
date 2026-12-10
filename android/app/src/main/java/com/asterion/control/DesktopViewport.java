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
  int[] point(float x,float y,int monitorWidth,int monitorHeight){
    if(!ready()||!Float.isFinite(x)||!Float.isFinite(y)||monitorWidth<1||monitorHeight<1||
       x<0||y<0||x>=vw||y>=vh)return null;
    double u=(x-left())/scale(),v=(y-top())/scale();
    if(u<0||v<0||u>=rw||v>=rh)return null;
    return new int[]{Math.min(monitorWidth-1,(int)(u*monitorWidth/rw)),
                     Math.min(monitorHeight-1,(int)(v*monitorHeight/rh))};
  }
}
