package com.asterion.control;

/** Exact fit-center mapping from the displayed raster to the bound monitor. */
final class RemoteMonitorGeometry {
  private RemoteMonitorGeometry(){}
  static int[] point(float x,float y,int viewWidth,int viewHeight,int rasterWidth,int rasterHeight,
                     int monitorWidth,int monitorHeight){
    if(!Float.isFinite(x)||!Float.isFinite(y)||viewWidth<1||viewHeight<1||
       rasterWidth<1||rasterHeight<1||monitorWidth<1||monitorHeight<1)return null;
    double scale=Math.min((double)viewWidth/rasterWidth,(double)viewHeight/rasterHeight);
    double width=rasterWidth*scale,height=rasterHeight*scale;
    double left=(viewWidth-width)/2.0,top=(viewHeight-height)/2.0;
    if(x<left||y<top||x>=left+width||y>=top+height)return null;
    return new int[]{Math.min(monitorWidth-1,(int)((x-left)*monitorWidth/width)),
                     Math.min(monitorHeight-1,(int)((y-top)*monitorHeight/height))};
  }
}
