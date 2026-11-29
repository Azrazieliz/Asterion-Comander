package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.media.MediaMetadataRetriever;
import android.net.Uri;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** Owner-selected visual inputs. Raw media and URIs stay outside assistant history. */
final class OnDeviceVisualInput {
    private final List<Uri> images;
    private final Uri video;

    private OnDeviceVisualInput(List<Uri> images,Uri video){
        this.images=images;this.video=video;
    }
    static OnDeviceVisualInput images(List<Uri> selected){
        if(selected.isEmpty()||selected.size()>4)throw new IllegalArgumentException("visual_input_count");
        for(Uri uri:selected)requireDocument(uri);
        return new OnDeviceVisualInput(Collections.unmodifiableList(new ArrayList<>(selected)),null);
    }
    static OnDeviceVisualInput video(Uri uri){
        requireDocument(uri);
        return new OnDeviceVisualInput(Collections.emptyList(),uri);
    }
    private static void requireDocument(Uri uri){
        if(uri==null||!"content".equals(uri.getScheme()))
            throw new IllegalArgumentException("document_provider_required");
    }
    boolean isVideo(){return video!=null;}

    static final class Frames implements AutoCloseable {
        final List<OnDeviceVisionImage> images=new ArrayList<>();
        final List<Long> requestedTimesMs=new ArrayList<>();

        String question(String question){
            if(requestedTimesMs.isEmpty())return question;
            StringBuilder prompt=new StringBuilder(
                "The numbered inputs are frames from one video, in time order. Frames were requested near the following times. Describe visible changes and make uncertainty clear. Audio was not supplied.\n");
            for(int i=0;i<requestedTimesMs.size();i++)
                prompt.append("Input ").append(i+1).append(" near ").append(requestedTimesMs.get(i)).append(" ms\n");
            return prompt.append(question).toString();
        }
        @Override public void close(){for(OnDeviceVisionImage image:images)image.close();}
    }

    Frames decode(Context context,OnDeviceVisionProfile profile,InferenceGate.Request request)throws Exception{
        if(images.size()>profile.maxInputs||isVideo()&&profile.maxInputs<2)
            throw new IllegalArgumentException("signed_visual_input_limit");
        Frames frames=new Frames();
        boolean complete=false;
        try{
            if(isVideo())decodeVideo(context,profile,request,frames);
            else for(Uri image:images)frames.images.add(OnDeviceVisionImage.read(context,image,profile.maxSide,request));
            complete=true;
            return frames;
        }finally{if(!complete)frames.close();}
    }

    private void decodeVideo(Context context,OnDeviceVisionProfile profile,InferenceGate.Request request,Frames frames)throws Exception{
        MediaMetadataRetriever decoder=new MediaMetadataRetriever();
        try{
            if(request.isCancelled())throw new InterruptedException("user_cancelled");
            decoder.setDataSource(context,video);
            long duration=Long.parseLong(decoder.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION));
            int width=Integer.parseInt(decoder.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH));
            int height=Integer.parseInt(decoder.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT));
            if(duration<profile.maxInputs||duration>24L*60*60*1000||width<1||height<1||(long)width*height>64000000L)
                throw new IllegalArgumentException("video_metadata_outside_visual_budget");
            double scale=Math.min(1.0,(double)profile.maxSide/Math.max(width,height));
            int targetWidth=Math.max(1,(int)Math.round(width*scale)),targetHeight=Math.max(1,(int)Math.round(height*scale));
            for(int i=0;i<profile.maxInputs;i++){
                if(request.isCancelled())throw new InterruptedException("user_cancelled");
                long timeMs=(2L*i+1)*duration/(2L*profile.maxInputs);
                Bitmap frame=decoder.getScaledFrameAtTime(timeMs*1000,MediaMetadataRetriever.OPTION_CLOSEST,targetWidth,targetHeight);
                if(frame==null)throw new IllegalStateException("video_frame_unavailable");
                Bitmap readable=null;
                try{
                    readable=frame.getConfig()==Bitmap.Config.HARDWARE?frame.copy(Bitmap.Config.ARGB_8888,false):frame;
                    if(readable==null)throw new IllegalStateException("video_frame_unavailable");
                    frames.images.add(OnDeviceVisionImage.fromBitmap(readable,profile.maxSide,request));
                    frames.requestedTimesMs.add(timeMs);
                }finally{
                    if(readable!=null&&readable!=frame)readable.recycle();
                    frame.recycle();
                }
            }
        }finally{decoder.release();}
    }
}
