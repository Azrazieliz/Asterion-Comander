package com.asterion.control;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.DashPathEffect;
import android.graphics.Paint;
import android.graphics.RectF;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;

/** Native inert schematic of actual source coordinate and source-clock
 * receipts. Never fetches, reconstructs or displays absent original pixels. */
final class AssistantSourceAtlasView {
    private static int dp(Context c,int v){return DesignSystem.dp(c,v);}
    private static TextView label(Context c,String value,int size,int color,boolean bold){TextView t=DesignSystem.text(c,value,size,color,bold);t.setTextIsSelectable(true);return t;}
    static void render(Context c,LinearLayout host,JSONObject r,int text,int muted,int panel){
        JSONArray spatial=r.optJSONArray("spatialPanels"),temporal=r.optJSONArray("temporalPanels");if(spatial==null||temporal==null)return;
        for(int i=0;i<spatial.length();i++){JSONObject p=spatial.optJSONObject(i);if(p==null)continue;JSONArray rows=p.optJSONArray("regions");if(rows==null)continue;
            TextView title=label(c,"Original coordinate view "+(i+1),14,text,true);title.setPadding(0,dp(c,12),0,dp(c,5));host.addView(title);
            View picture=new Spatial(c,rows,text,muted,panel);picture.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);host.addView(picture,new LinearLayout.LayoutParams(-1,dp(c,224)));
            for(int j=0;j<rows.length();j++){JSONObject a=rows.optJSONObject(j);if(a==null)continue;host.addView(label(c,(j+1)+". "+a.optString("label")+(a.optBoolean("conditionalLabel")?" (conditional source label)":""),13,text,false));}
        }
        for(int i=0;i<temporal.length();i++){JSONObject p=temporal.optJSONObject(i);if(p==null)continue;JSONArray rows=p.optJSONArray("intervals");if(rows==null)continue;
            TextView title=label(c,"Original interval view "+(i+1)+" · "+p.optString("unit"),14,text,true);title.setPadding(0,dp(c,12),0,dp(c,5));host.addView(title);
            long start=Long.MAX_VALUE,end=Long.MIN_VALUE;for(int j=0;j<rows.length();j++){JSONObject a=rows.optJSONObject(j);if(a==null)continue;start=Math.min(start,a.optLong("start")-a.optLong("guard"));end=Math.max(end,a.optLong("end")+a.optLong("guard"));}
            final long lo=start,hi=end;for(int j=0;j<rows.length();j++){JSONObject a=rows.optJSONObject(j);if(a==null)continue;host.addView(label(c,a.optString("label")+(a.optBoolean("conditionalLabel")?" (conditional)":""),13,text,false));
                long begin=a.optLong("start"),finish=a.optLong("end"),guard=a.optLong("guard");View bar=new View(c){final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);@Override protected void onDraw(Canvas canvas){float x=dp(c,4),w=Math.max(1,getWidth()-dp(c,8)),y=getHeight()/2f;double span=Math.max(1d,(double)hi-lo);float left=x+(float)((begin-lo)/span)*w,right=x+(float)((finish-lo)/span)*w;float gl=x+(float)((begin-guard-lo)/span)*w,gr=x+(float)((finish+guard-lo)/span)*w;
                    p.setColor(muted);p.setStrokeWidth(dp(c,2));canvas.drawLine(gl,y,gr,y,p);p.setColor(a.optBoolean("conditionalLabel")?0x99408F82:0xFF408F82);canvas.drawRoundRect(new RectF(left,y-dp(c,6),Math.max(left+dp(c,2),right),y+dp(c,6)),dp(c,3),dp(c,3),p);}};
                host.addView(bar,new LinearLayout.LayoutParams(-1,dp(c,20)));host.addView(label(c,begin+"–"+finish+(guard>0?" · timing guard ±"+guard:""),11,muted,false));}
        }
        host.addView(label(c,"Normalized source geometry and source-clock intervals only. Neither original pixels nor a physical scene reconstruction are shown.",11,muted,false));
    }
    private static final class Spatial extends View{
        final JSONArray rows;final int text,muted,panel;final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
        Spatial(Context c,JSONArray rows,int text,int muted,int panel){super(c);this.rows=rows;this.text=text;this.muted=muted;this.panel=panel;}
        @Override protected void onDraw(Canvas c){super.onDraw(c);float size=Math.max(1,Math.min(getWidth(),getHeight())-dp(getContext(),18)),x=(getWidth()-size)/2,y=(getHeight()-size)/2;RectF frame=new RectF(x,y,x+size,y+size);p.setStyle(Paint.Style.FILL);p.setColor(panel);c.drawRect(frame,p);p.setStyle(Paint.Style.STROKE);p.setColor(muted);p.setStrokeWidth(dp(getContext(),1));c.drawRect(frame,p);
            for(int i=0;i<rows.length();i++){JSONObject a=rows.optJSONObject(i);if(a==null)continue;JSONArray b=a.optJSONArray("normalizedBounds");if(b==null)continue;RectF region=new RectF(x+(float)b.optDouble(0)*size,y+(float)b.optDouble(1)*size,x+(float)b.optDouble(2)*size,y+(float)b.optDouble(3)*size);
                p.setStyle(Paint.Style.FILL);p.setColor(0x33408F82);c.drawRect(region,p);p.setStyle(Paint.Style.STROKE);p.setColor(0xFF408F82);p.setStrokeWidth(dp(getContext(),2));p.setPathEffect(a.optBoolean("conditionalLabel")?new DashPathEffect(new float[]{dp(getContext(),5),dp(getContext(),3)},0):null);c.drawRect(region,p);p.setPathEffect(null);p.setStyle(Paint.Style.FILL);p.setColor(text);p.setTextSize(dp(getContext(),12));p.setTextAlign(Paint.Align.LEFT);c.drawText(String.valueOf(i+1),region.left+dp(getContext(),3),Math.min(frame.bottom-dp(getContext(),3),region.top+dp(getContext(),13)),p);}
        }
    }
}
