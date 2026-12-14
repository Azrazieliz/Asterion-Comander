package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import org.json.JSONObject;

/** Presents the native projection without inventing features, clothing, gaze or
 * motion. Cognitive identity/work remain in the existing shared presence view. */
final class ElysiumManifestationView extends ElysiumPresenceView {
    private final Paint imagePaint=new Paint(Paint.ANTI_ALIAS_FLAG|Paint.FILTER_BITMAP_FLAG);
    private Bitmap character;
    private boolean configured;
    private String label="",baseDescription="";
    private long canonicalFrames,canonicalDrawNanos;
    ElysiumManifestationView(Context context){this(context,Surface.OVERLAY);}
    ElysiumManifestationView(Context context,Surface surface){super(context,surface);baseDescription=String.valueOf(getContentDescription());}
    void character(boolean configured,Bitmap frame,String label){
        this.configured=configured;this.character=frame;this.label=label==null?"":label;
        describeCharacter();invalidate();
    }
    private void describeCharacter(){setContentDescription(baseDescription+(configured?" Character: "+label+".":""));}
    @Override void bindFrame(Frame frame,boolean quiet){
        setContentDescription(baseDescription);super.bindFrame(frame,quiet);baseDescription=String.valueOf(getContentDescription());describeCharacter();
    }
    @Override void setQuiet(boolean quiet){
        setContentDescription(baseDescription);super.setQuiet(quiet);baseDescription=String.valueOf(getContentDescription());describeCharacter();
    }
    @Override protected void onDraw(Canvas canvas){
        if(!configured){super.onDraw(canvas);return;}
        long start=System.nanoTime();
        if(character!=null){
            float scale=Math.min((float)getWidth()/character.getWidth(),(float)getHeight()/character.getHeight());
            float width=character.getWidth()*scale,height=character.getHeight()*scale;
            canvas.drawBitmap(character,null,new RectF((getWidth()-width)/2,(getHeight()-height)/2,(getWidth()+width)/2,(getHeight()+height)/2),imagePaint);
        }else{
            // An accepted Character with lost access never becomes a generic
            // avatar. Keep its explicit unavailable state visible and accessible.
            imagePaint.setColor(0xFFAAA5C5);imagePaint.setTextSize(Math.max(10,getWidth()/9f));imagePaint.setTextAlign(Paint.Align.CENTER);
            canvas.drawText("Character",getWidth()/2f,getHeight()/2f,imagePaint);
            canvas.drawText("unavailable",getWidth()/2f,getHeight()/2f+imagePaint.getTextSize()*1.4f,imagePaint);
        }
        // Generic output does not imply a signed Character voice or mouth rig.
        // Keep the canonical projection unchanged; display only a separate
        // device-clock amplitude indicator.
        float voice=voiceAmplitude();
        if(voice>0.015f){
            imagePaint.setColor(0xFF83E7E1);
            float w=getWidth()*0.32f*voice,h=Math.max(2,getHeight()*0.015f);
            canvas.drawRoundRect((getWidth()-w)/2,getHeight()-h*2,(getWidth()+w)/2,getHeight()-h,h/2,h/2,imagePaint);
        }
        continueVoicePresentation();
        if(character!=null){canonicalFrames++;canonicalDrawNanos+=System.nanoTime()-start;}
    }
    @Override public JSONObject renderingMeasurements(){
        JSONObject out=super.renderingMeasurements();
        try{return out.put("characterConfigured",configured).put("canonicalFrames",canonicalFrames).put("canonicalDrawNanos",canonicalDrawNanos)
            .put("projectionAvailable",configured&&character!=null)
            .put("projectionSource",configured&&character!=null?"current authorized signed K01 native renderer":"no current signed projection");}
        catch(org.json.JSONException impossible){throw new IllegalStateException(impossible);}
    }
}
