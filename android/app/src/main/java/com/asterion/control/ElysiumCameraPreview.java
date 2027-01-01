package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.net.Uri;
import java.util.Arrays;
import java.util.function.BooleanSupplier;

/** Draw an owner-review preview derived from the exact sealed original
 * decoded raster. No recognition, inference or owner-viewed assertion. */
final class ElysiumCameraPreview implements AutoCloseable{
    final Bitmap bitmap;private final String encoded,decoded;private final int sampledWidth,sampledHeight,previewWidth,previewHeight;private boolean closed;
    private ElysiumCameraPreview(Bitmap bitmap,OnDeviceVisionImage original){this.bitmap=bitmap;encoded=original.encodedSha256;decoded=original.sha256;sampledWidth=original.width;sampledHeight=original.height;previewWidth=bitmap.getWidth();previewHeight=bitmap.getHeight();}
    static ElysiumCameraPreview open(Context app,Uri uri,BooleanSupplier stopped)throws Exception{
        if(stopped.getAsBoolean()||!ElysiumCameraSource.permission(app))return null;
        ControlCameraCaptureProvider.freezeIfCaptured(app,uri,stopped); // exact private inode before owner review
        if(!ControlCameraCaptureProvider.sealedReady(app,uri))return null;
        try(OnDeviceVisionImage original=OnDeviceVisionImage.read(app,uri,ControlImageMeasurements.MAX_SIDE,stopped)){
            double scale=Math.min(1.0,720.0/Math.max(original.width,original.height));int w=Math.max(1,(int)Math.round(original.width*scale)),h=Math.max(1,(int)Math.round(original.height*scale));
            Bitmap image=null;int[] row=new int[w];
            try{image=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);
                for(int y=0;y<h;y++){if(stopped.getAsBoolean())throw new InterruptedException("camera_preview_retired");int sy=Math.min(original.height-1,y*original.height/h);
                    for(int x=0;x<w;x++){int sx=Math.min(original.width-1,x*original.width/w),i=(sy*original.width+sx)*3;row[x]=0xff000000|((original.rgb[i]&255)<<16)|((original.rgb[i+1]&255)<<8)|(original.rgb[i+2]&255);}
                    image.setPixels(row,0,w,0,y,w,1);}
                if(stopped.getAsBoolean()||!ElysiumCameraSource.permission(app))return null;
                ElysiumCameraPreview ready=new ElysiumCameraPreview(image,original);image=null;return ready;
            }finally{Arrays.fill(row,0);if(image!=null){image.eraseColor(0);image.recycle();}}
        }
    }
    ElysiumCameraHandoff.PreviewProof presented(long elapsed){return closed?null:new ElysiumCameraHandoff.PreviewProof(encoded,decoded,sampledWidth,sampledHeight,previewWidth,previewHeight,elapsed);}
    @Override public void close(){if(closed)return;closed=true;bitmap.eraseColor(0);bitmap.recycle();}
}
