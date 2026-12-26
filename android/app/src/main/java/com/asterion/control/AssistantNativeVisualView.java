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
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.function.Consumer;

/** Inert native answer visualization. The same representation can be switched
 * between chart/graph and evidence rows; underlying source data never changes. */
final class AssistantNativeVisualView {
    private AssistantNativeVisualView(){}
    private static int dp(Context c,int v){return DesignSystem.dp(c,v);}
    private static TextView label(Context c,String value,int size,int color,boolean bold){TextView t=DesignSystem.text(c,value,size,color,bold);t.setTextIsSelectable(true);return t;}
    private static TextView action(Context c,String value,int text,int muted,int panel,Runnable run){TextView t=DesignSystem.text(c,value,13,text,true);t.setMinHeight(dp(c,44));t.setGravity(android.view.Gravity.CENTER_VERTICAL);t.setPadding(dp(c,9),0,dp(c,9),0);DesignSystem.clickable(t,c,panel,muted,9);t.setOnClickListener(v->run.run());return t;}
    static View render(Context c,JSONObject visual,int text,int muted,int panel,Consumer<AssistantArtifact> export){
        JSONObject safe=AssistantNativeVisual.restore(visual);if(safe==null)return label(c,"Visual evidence could not be verified.",13,muted,false);
        JSONObject r=safe.optJSONObject("selectedRepresentation");LinearLayout box=DesignSystem.vertical(c);
        box.setPadding(dp(c,14),dp(c,12),dp(c,14),dp(c,12));box.setBackground(DesignSystem.shape(c,panel,0,14));
        box.addView(label(c,r.optString("title"),17,text,true));TextView qualification=label(c,r.optString("qualification"),12,muted,false);qualification.setPadding(0,dp(c,4),0,dp(c,9));box.addView(qualification);
        LinearLayout work=DesignSystem.vertical(c);box.addView(work);String kind=r.optString("kind");
        Runnable presentation=()->{work.removeAllViews();switch(kind){
            case "quantitative-comparison" -> chart(c,work,r,text,muted,panel);
            case "relationship-diagram" -> graph(c,work,r,text,muted,panel,true);
            case "ordered-sequence" -> sequence(c,work,r,text,muted,panel);
            case "evidence-comparison" -> matrix(c,work,r,text,muted,panel);
            case "source-evidence-atlas" -> AssistantSourceAtlasView.render(c,work,r,text,muted,panel);
        }};
        presentation.run();
        if("quantitative-comparison".equals(kind)||"relationship-diagram".equals(kind)){
            boolean[] rows={false};TextView switchView=action(c,"View source-linked values",text,muted,panel,()->{rows[0]=!rows[0];work.removeAllViews();if(rows[0]){
                if("quantitative-comparison".equals(kind))rows(c,work,r,text,muted);else graph(c,work,r,text,muted,panel,false);
            }else presentation.run();});box.addView(switchView);
        }
        if(export!=null){JSONObject svg=safe.optJSONObject("editableVisualSource");AssistantArtifact art=svg==null?null:AssistantArtifact.create("svg",svg.optString("source"));AssistantArtifact data=AssistantArtifact.create("json",safe.toString());
            LinearLayout actions=DesignSystem.horizontal(c);if(art!=null)actions.addView(action(c,"Save SVG",text,muted,panel,()->export.accept(art)),new LinearLayout.LayoutParams(0,-2,1));
            if(data!=null)actions.addView(action(c,"Save visual data",text,muted,panel,()->export.accept(data)),new LinearLayout.LayoutParams(0,-2,1));box.addView(actions);}
        return box;
    }
    private static void rows(Context c,LinearLayout box,JSONObject r,int text,int muted){JSONArray list=r.optJSONArray("rows");if(list==null)return;
        for(int i=0;i<list.length();i++){JSONObject row=list.optJSONObject(i);if(row==null)continue;String value=row.optString("originalValue");String u=r.optString("unit");
            TextView t=label(c,row.optString("label")+" · "+value+(u.isBlank()?"":" "+u)+(row.opt("uncertainty") instanceof Number?" ± "+row.optString("uncertainty"):""),14,text,false);t.setPadding(0,dp(c,8),0,dp(c,5));box.addView(t);
            box.addView(label(c,"Answer field "+row.optString("valuePointer"),11,muted,false));}
    }
    private static void chart(Context c,LinearLayout box,JSONObject r,int text,int muted,int panel){JSONArray list=r.optJSONArray("rows");if(list==null)return;double min=0,max=0;
        for(int i=0;i<list.length();i++){JSONObject row=list.optJSONObject(i);if(row==null)continue;double v=row.optDouble("value"),u=row.optDouble("uncertainty",0);min=Math.min(min,v-u);max=Math.max(max,v+u);}
        final double lo=min,hi=max;
        for(int i=0;i<list.length();i++){JSONObject row=list.optJSONObject(i);if(row==null)continue;double v=row.optDouble("value"),u=row.optDouble("uncertainty",0);String caption=row.optString("label")+" · "+row.optString("originalValue")+(r.optString("unit").isBlank()?"":" "+r.optString("unit"))+(row.opt("uncertainty") instanceof Number?" ± "+row.optString("uncertainty"):"");
            TextView t=label(c,caption,14,text,false);t.setPadding(0,dp(c,8),0,dp(c,3));box.addView(t);
            View bar=new View(c){final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);@Override protected void onDraw(Canvas canvas){super.onDraw(canvas);float start=dp(c,4),width=Math.max(1,getWidth()-dp(c,8)),height=getHeight();double range=Math.max(1e-12,hi-lo);float zero=start+(float)((-lo)/range)*width,end=start+(float)((v-lo)/range)*width;
                    p.setColor(muted);p.setAlpha(70);canvas.drawRoundRect(new RectF(start,dp(c,4),start+width,height-dp(c,4)),dp(c,4),dp(c,4),p);
                    p.setColor(v<0?0xFFB96856:0xFF408F82);p.setAlpha(255);canvas.drawRoundRect(new RectF(Math.min(zero,end),dp(c,5),Math.max(zero,end)+.5f,height-dp(c,5)),dp(c,3),dp(c,3),p);
                    p.setColor(text);p.setStrokeWidth(dp(c,1));canvas.drawLine(zero,0,zero,height,p);
                    if(u>0){float a=start+(float)((v-u-lo)/range)*width,b=start+(float)((v+u-lo)/range)*width;p.setStrokeWidth(dp(c,2));canvas.drawLine(a,height/2,b,height/2,p);canvas.drawLine(a,height/2-dp(c,4),a,height/2+dp(c,4),p);canvas.drawLine(b,height/2-dp(c,4),b,height/2+dp(c,4),p);}
                }};bar.setContentDescription(caption+"; common zero baseline");box.addView(bar,new LinearLayout.LayoutParams(-1,dp(c,24)));
        }
        box.addView(label(c,"Common baseline includes zero. Error spans are shown only when present in the answer.",11,muted,false));
    }
    private static void sequence(Context c,LinearLayout box,JSONObject r,int text,int muted,int panel){JSONArray rows=r.optJSONArray("steps");if(rows==null)return;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;LinearLayout line=DesignSystem.horizontal(c);TextView number=label(c,String.valueOf(i+1),14,text,true);number.setGravity(android.view.Gravity.CENTER);number.setBackground(DesignSystem.shape(c,0x33408F82,0,9));line.addView(number,new LinearLayout.LayoutParams(dp(c,36),dp(c,36)));
            TextView value=label(c,row.optString("label"),14,text,false);value.setPadding(dp(c,10),dp(c,6),0,dp(c,8));line.addView(value,new LinearLayout.LayoutParams(0,-2,1));box.addView(line);if(i+1<rows.length()){TextView next=label(c,"↓  Proposed next step",11,muted,false);next.setPadding(dp(c,12),0,0,dp(c,4));box.addView(next);}}
    }
    private static void matrix(Context c,LinearLayout box,JSONObject r,int text,int muted,int panel){JSONArray rows=r.optJSONArray("rows");if(rows==null)return;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row==null)continue;TextView caption=label(c,row.optString("label"),14,text,true);caption.setPadding(0,dp(c,12),0,dp(c,3));box.addView(caption);
            LinearLayout line=DesignSystem.horizontal(c);line.addView(label(c,"Supports "+row.optInt("support"),13,0xFF408F82,true),new LinearLayout.LayoutParams(0,-2,1));line.addView(label(c,"Opposes "+row.optInt("oppose"),13,0xFFB96856,true),new LinearLayout.LayoutParams(0,-2,1));box.addView(line);}
    }
    private static void graph(Context c,LinearLayout box,JSONObject r,int text,int muted,int panel,boolean diagram){JSONArray nodes=r.optJSONArray("nodes"),edges=r.optJSONArray("edges");if(nodes==null||edges==null)return;HashMap<String,String> labels=new HashMap<>();
        for(int i=0;i<nodes.length();i++){JSONObject n=nodes.optJSONObject(i);if(n!=null)labels.put(n.optString("id"),n.optString("label"));}
        if(diagram){
            View picture=new Graph(c,nodes,edges,text,muted,panel);picture.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);box.addView(picture,new LinearLayout.LayoutParams(-1,-2));
            box.addView(label(c,"Lines indicate source relations; dashed lines indicate conditional or negative relations, not observed physical motion.",11,muted,false));
        }
        for(int i=0;i<edges.length();i++){JSONObject e=edges.optJSONObject(i);if(e==null)continue;String a=labels.getOrDefault(e.optString("from"),"Source region"),b=labels.getOrDefault(e.optString("to"),"Source region");TextView line=label(c,a+" — "+e.optString("label")+" — "+b+(e.optBoolean("conditional")?" (conditional)":""),13,text,false);line.setPadding(0,dp(c,6),0,dp(c,3));box.addView(line);}
    }
    private static final class Graph extends View{
        final JSONArray nodes,edges;final int text,muted,panel;final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);int columns,nodeHeight,gap;float cellWidth;
        Graph(Context c,JSONArray n,JSONArray e,int t,int m,int b){super(c);nodes=n;edges=e;text=t;muted=m;panel=b;}
        @Override protected void onMeasure(int ws,int hs){int width=MeasureSpec.getSize(ws);if(width<=0)width=dp(getContext(),300);columns=width>=dp(getContext(),560)?3:2;columns=Math.min(columns,nodes.length());gap=dp(getContext(),13);nodeHeight=dp(getContext(),62);cellWidth=(width-gap*(columns+1f))/columns;int rows=(nodes.length()+columns-1)/columns;setMeasuredDimension(width,gap+rows*(nodeHeight+gap));}
        RectF rect(int i){float x=gap+(i%columns)*(cellWidth+gap),y=gap+(i/columns)*(nodeHeight+gap);return new RectF(x,y,x+cellWidth,y+nodeHeight);}
        @Override protected void onDraw(Canvas c){super.onDraw(c);HashMap<String,Integer> ids=new HashMap<>();for(int i=0;i<nodes.length();i++){JSONObject n=nodes.optJSONObject(i);if(n!=null)ids.put(n.optString("id"),i);}
            for(int i=0;i<edges.length();i++){JSONObject e=edges.optJSONObject(i);if(e==null)continue;Integer a=ids.get(e.optString("from")),b=ids.get(e.optString("to"));if(a==null||b==null)continue;RectF x=rect(a),y=rect(b);p.setColor(e.optBoolean("negative")?0xFFB96856:muted);p.setStrokeWidth(dp(getContext(),1));p.setStyle(Paint.Style.STROKE);p.setPathEffect(e.optBoolean("conditional")||e.optBoolean("negative")?new DashPathEffect(new float[]{dp(getContext(),5),dp(getContext(),4)},0):null);c.drawLine(x.centerX(),x.centerY(),y.centerX(),y.centerY(),p);}
            p.setPathEffect(null);for(int i=0;i<nodes.length();i++){JSONObject n=nodes.optJSONObject(i);if(n==null)continue;RectF r=rect(i);p.setStyle(Paint.Style.FILL);p.setColor(panel);c.drawRoundRect(r,dp(getContext(),7),dp(getContext(),7),p);p.setStyle(Paint.Style.STROKE);p.setColor(0xFF408F82);p.setStrokeWidth(dp(getContext(),1));c.drawRoundRect(r,dp(getContext(),7),dp(getContext(),7),p);
                p.setStyle(Paint.Style.FILL);p.setColor(text);p.setTextSize(dp(getContext(),12));p.setTextAlign(Paint.Align.CENTER);String[] lines=split(n.optString("label"),r.width()-dp(getContext(),14),p);float baseline=r.centerY()-(lines.length-1)*dp(getContext(),8)+dp(getContext(),4);for(String line:lines){c.drawText(line,r.centerX(),baseline,p);baseline+=dp(getContext(),16);}
            }
        }
        private static String[] split(String text,float max,Paint p){List<String> lines=new ArrayList<>();String remaining=text;while(!remaining.isBlank()&&lines.size()<2){int count=p.breakText(remaining,true,max,null);if(count<=0)break;if(count<remaining.length()){int cut=remaining.lastIndexOf(' ',count);if(cut>0)count=cut;}
                String line=remaining.substring(0,count).strip();remaining=remaining.substring(count).strip();if(lines.size()==1&&!remaining.isBlank()){while(!line.isEmpty()&&p.measureText(line+"…")>max)line=line.substring(0,line.offsetByCodePoints(line.length(),-1));line+="…";}lines.add(line);}
            return lines.toArray(new String[0]);}
    }
}
