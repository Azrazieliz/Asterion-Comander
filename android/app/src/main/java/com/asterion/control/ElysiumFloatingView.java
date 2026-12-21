package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;

/** The verified 2D plate or chosen native 3D projection is drawn as received.
 * The overlay remains the same accessible Control surface, not another agent. */
final class ElysiumFloatingView extends ElysiumPresenceView {
    private final Paint brush=new Paint(Paint.ANTI_ALIAS_FLAG|Paint.FILTER_BITMAP_FLAG);
    private final RectF area=new RectF();
    private Bitmap pixels;
    private String label;
    ElysiumFloatingView(Context context){super(context);}
    void present(Bitmap frame,String description){
        if(frame==pixels&&java.util.Objects.equals(label,description))return;
        pixels=frame;label=description;describe();invalidate();
    }
    @Override String appearanceDescription(){return label==null?"":" "+label+".";}
    @Override protected void onDraw(Canvas canvas){
        if(label==null){super.onDraw(canvas);return;}
        if(pixels==null){
            // A provider check or expired selection changes the artwork, not the
            // presence. Never show the old bitmap while the source is unverified.
            super.onDraw(canvas);
            brush.setColor(0xFFE0D9F3);brush.setTextSize(Math.max(10,getWidth()/9f));brush.setTextAlign(Paint.Align.CENTER);
            canvas.drawText(label,getWidth()/2f,getHeight()-brush.descent(),brush);return;
        }
        float scale=Math.min((float)getWidth()/pixels.getWidth(),(float)getHeight()/pixels.getHeight());
        float w=pixels.getWidth()*scale,h=pixels.getHeight()*scale;
        area.set((getWidth()-w)/2,(getHeight()-h)/2,(getWidth()+w)/2,(getHeight()+h)/2);
        brush.setColor(0xFFFFFFFF);canvas.drawBitmap(pixels,null,area,brush);
    }
}
