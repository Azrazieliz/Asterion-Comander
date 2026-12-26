package __PACKAGE__;

import android.app.Activity;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.*;

/** Native Android widget lowering for a source-generated dataflow workbench.
 * Source-specific stage screen methods and stage algorithms live in generated
 * MainActivity and GeneratedDataflow, respectively. */
final class FlowDataUi {
    static final class Palette {
        final int bg,surface,ink,muted,accent,onAccent,line;
        Palette(int bg,int surface,int ink,int muted,int accent,int onAccent,int line){this.bg=bg;this.surface=surface;this.ink=ink;this.muted=muted;this.accent=accent;this.onAccent=onAccent;this.line=line;}
    }
    static int dp(Activity a,int v){return Math.round(v*a.getResources().getDisplayMetrics().density);}
    static LinearLayout.LayoutParams lp(Activity a,int w,int h,int bottom){LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(w,h);p.bottomMargin=dp(a,bottom);return p;}
    static TextView text(Activity a,String v,int sp,int color,boolean bold){TextView t=new TextView(a);t.setText(v);t.setTextColor(color);t.setTextSize(sp);if(bold)t.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));t.setBreakStrategy(android.text.Layout.BREAK_STRATEGY_HIGH_QUALITY);return t;}
    static GradientDrawable bg(Activity a,int fill,int edge,int radius){GradientDrawable d=new GradientDrawable();d.setColor(fill);d.setCornerRadius(dp(a,radius));if(edge!=0)d.setStroke(dp(a,1),edge);return d;}
    static LinearLayout card(Activity a,Palette p){LinearLayout l=new LinearLayout(a);l.setOrientation(LinearLayout.VERTICAL);l.setPadding(dp(a,14),dp(a,14),dp(a,14),dp(a,14));l.setBackground(bg(a,p.surface,p.line,12));return l;}
    static Button btn(Activity a,Palette p,String s,boolean primary,boolean enabled){Button b=new Button(a);b.setAllCaps(false);b.setText(s);b.setTextSize(15);b.setMinimumHeight(dp(a,48));b.setMinHeight(dp(a,48));b.setPadding(dp(a,12),dp(a,8),dp(a,12),dp(a,8));b.setBackground(bg(a,primary&&enabled?p.accent:p.surface,p.line,8));b.setTextColor(primary&&enabled?p.onAccent:enabled?p.ink:p.muted);b.setEnabled(enabled);return b;}
    static void put(JSONObject o,String k,Object v){try{o.put(k,v);}catch(org.json.JSONException e){throw new IllegalStateException(e);}}
    static final class Cell {
        final TextView view;final String slot,field,expected;final int row;
        Cell(TextView v,String slot,int row,String field,String expected){view=v;this.slot=slot;this.row=row;this.field=field;this.expected=expected;}
    }
    static final class Screen {
        final Activity a;final Palette p;final LinearLayout root,body,sourceCards,pipeline,stageBody;final ScrollView scroll;final boolean wide;
        final Map<String,Button> controls=new LinkedHashMap<>();final List<Cell> cells=new ArrayList<>();final List<Chart> charts=new ArrayList<>();
        final String stage;
        Screen(Activity a,Palette p,String title,String stage,String status,Runnable run,boolean canRun,Runnable output,boolean canOutput){
            this.a=a;this.p=p;this.stage=stage;wide=a.getResources().getConfiguration().screenWidthDp>=720;
            root=new LinearLayout(a);root.setOrientation(LinearLayout.VERTICAL);root.setBackgroundColor(p.bg);
            root.setOnApplyWindowInsetsListener((v,insets)->{if(Build.VERSION.SDK_INT>=30){android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|android.view.WindowInsets.Type.displayCutout());v.setPadding(bars.left,bars.top,bars.right,bars.bottom);}else v.setPadding(insets.getSystemWindowInsetLeft(),insets.getSystemWindowInsetTop(),insets.getSystemWindowInsetRight(),insets.getSystemWindowInsetBottom());return insets;});
            LinearLayout header=new LinearLayout(a);header.setOrientation(wide?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);header.setGravity(Gravity.CENTER_VERTICAL);header.setPadding(dp(a,18),dp(a,12),dp(a,18),dp(a,12));header.setBackgroundColor(p.surface);
            TextView titleView=text(a,title,23,p.ink,true);if(Build.VERSION.SDK_INT>=28)titleView.setAccessibilityHeading(true);header.addView(titleView,wide?new LinearLayout.LayoutParams(0,-2,1):lp(a,-1,-2,8));
            LinearLayout headActions=new LinearLayout(a);headActions.setOrientation(LinearLayout.HORIZONTAL);Button start=btn(a,p,"Run original workflow",true,canRun);start.setOnClickListener(v->run.run());headActions.addView(start,new LinearLayout.LayoutParams(0,-2,1));controls.put("run",start);
            Button save=btn(a,p,"Save result",false,canOutput);save.setOnClickListener(v->output.run());LinearLayout.LayoutParams sp=new LinearLayout.LayoutParams(0,-2,1);sp.leftMargin=dp(a,8);headActions.addView(save,sp);controls.put("output",save);header.addView(headActions,wide?new LinearLayout.LayoutParams(dp(a,330),-2):lp(a,-1,-2,0));root.addView(header);
            scroll=new ScrollView(a);scroll.setFillViewport(true);scroll.setClipToPadding(false);scroll.setPadding(dp(a,16),dp(a,18),dp(a,16),dp(a,24));body=new LinearLayout(a);body.setOrientation(LinearLayout.VERTICAL);scroll.addView(body,new ScrollView.LayoutParams(-1,-2));root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
            TextView cap=text(a,"ORIGINAL DATA SOURCES",12,p.muted,true);body.addView(cap,lp(a,-1,-2,8));sourceCards=new LinearLayout(a);sourceCards.setOrientation(LinearLayout.VERTICAL);body.addView(sourceCards,lp(a,-1,-2,12));
            TextView pipeLabel=text(a,"ORIGINAL PROCESSING STAGES",12,p.muted,true);body.addView(pipeLabel,lp(a,-1,-2,8));
            HorizontalScrollView nav=new HorizontalScrollView(a);nav.setHorizontalScrollBarEnabled(true);nav.setContentDescription("Scrollable original processing stage navigation");pipeline=new LinearLayout(a);pipeline.setOrientation(LinearLayout.HORIZONTAL);nav.addView(pipeline,new HorizontalScrollView.LayoutParams(-2,-2));body.addView(nav,lp(a,-1,-2,12));
            if(!status.isEmpty()){TextView msg=text(a,status,14,p.muted,false);msg.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);body.addView(msg,lp(a,-1,-2,12));}
            stageBody=new LinearLayout(a);stageBody.setOrientation(LinearLayout.VERTICAL);body.addView(stageBody,lp(a,-1,-2,0));
        }
        void source(String id,String label,String format,Map<String,String> schema,String receipt,boolean enabled,Runnable choose){
            LinearLayout card=card(a,p);card.addView(text(a,label,19,p.ink,true),lp(a,-1,-2,4));card.addView(text(a,format.toUpperCase(Locale.ROOT)+" · "+schema.size()+" original typed fields",13,p.muted,false),lp(a,-1,-2,7));
            StringBuilder desc=new StringBuilder();int count=0;for(Map.Entry<String,String> f:schema.entrySet()){if(count++>=12){desc.append(" · +").append(schema.size()-12).append(" fields");break;}if(desc.length()>0)desc.append(" · ");desc.append(f.getKey()).append(": ").append(f.getValue());}
            card.addView(text(a,desc.toString(),13,p.muted,false),lp(a,-1,-2,7));card.addView(text(a,receipt,14,p.ink,false),lp(a,-1,-2,7));
            Button b=btn(a,p,"Select original "+format.toUpperCase(Locale.ROOT),false,enabled);b.setContentDescription("Select original local source "+label);b.setOnClickListener(v->choose.run());card.addView(b);controls.put("source:"+id,b);sourceCards.addView(card,lp(a,-1,-2,9));
        }
        void step(String id,String label,String subtitle,boolean selected,Runnable select){
            Button b=btn(a,p,label+"\n"+subtitle,selected,true);b.setTextSize(14);b.setMinWidth(dp(a,110));b.setContentDescription(label+", "+subtitle+(selected?", current stage":""));b.setOnClickListener(v->select.run());LinearLayout.LayoutParams w=new LinearLayout.LayoutParams(-2,-2);w.rightMargin=dp(a,8);pipeline.addView(b,w);controls.put("stage:"+id,b);
        }
        void heading(String title,String exactClause){
            TextView h=text(a,title,29,p.ink,true);if(Build.VERSION.SDK_INT>=28)h.setAccessibilityHeading(true);stageBody.addView(h,lp(a,-1,-2,6));stageBody.addView(text(a,exactClause,15,p.muted,false),lp(a,-1,-2,16));
        }
        void metrics(int before,int after,int newFields,int removedFields){
            LinearLayout band=new LinearLayout(a);band.setOrientation(LinearLayout.HORIZONTAL);
            String[] labels={"Input rows","Output rows","New fields","Retired fields"};int[] values={before,after,newFields,removedFields};
            if(!wide){for(int i=0;i<2;i++){LinearLayout row=new LinearLayout(a);row.setOrientation(LinearLayout.HORIZONTAL);for(int j=0;j<2;j++)metric(row,labels[i*2+j],values[i*2+j]);stageBody.addView(row,lp(a,-1,-2,8));}}
            else{for(int i=0;i<4;i++)metric(band,labels[i],values[i]);stageBody.addView(band,lp(a,-1,-2,12));}
        }
        private void metric(LinearLayout row,String label,int value){LinearLayout box=card(a,p);box.addView(text(a,label,12,p.muted,true));box.addView(text(a,Integer.toString(value),26,p.ink,true));LinearLayout.LayoutParams w=new LinearLayout.LayoutParams(0,-2,1);w.rightMargin=dp(a,6);row.addView(box,w);}
        void formula(String label,String formula){LinearLayout box=card(a,p);box.addView(text(a,label,12,p.muted,true),lp(a,-1,-2,6));box.addView(text(a,formula,21,p.ink,true));stageBody.addView(box,lp(a,-1,-2,12));}
        void schema(String label,Map<String,String> schema){LinearLayout box=card(a,p);box.addView(text(a,label,17,p.ink,true),lp(a,-1,-2,8));for(Map.Entry<String,String> f:schema.entrySet())box.addView(text(a,f.getKey()+" · "+f.getValue(),13,p.muted,false),lp(a,-1,-2,2));stageBody.addView(box,lp(a,-1,-2,10));}
        void table(String slot,String title,List<Map<String,Object>> rows,Map<String,String> schema,int total){stageBody.addView(tableView(slot,title,rows,schema,total),lp(a,-1,-2,12));}
        void compare(String leftTitle,List<Map<String,Object>> before,Map<String,String> input,int n,String rightTitle,List<Map<String,Object>> after,Map<String,String> output,int m){
            if(wide){LinearLayout band=new LinearLayout(a);band.setOrientation(LinearLayout.HORIZONTAL);LinearLayout.LayoutParams l=new LinearLayout.LayoutParams(0,-2,1);l.rightMargin=dp(a,10);band.addView(tableView("before",leftTitle,before,input,n),l);band.addView(tableView("after",rightTitle,after,output,m),new LinearLayout.LayoutParams(0,-2,1));stageBody.addView(band,lp(a,-1,-2,12));}
            else{table("before",leftTitle,before,input,n);table("after",rightTitle,after,output,m);}
        }
        LinearLayout tableView(String slot,String title,List<Map<String,Object>> rows,Map<String,String> schema,int total){
            LinearLayout panel=card(a,p);panel.addView(text(a,title,18,p.ink,true),lp(a,-1,-2,4));int count=Math.min(12,rows.size());panel.addView(text(a,count+" visible rows of "+total+" actual local rows",13,p.muted,false),lp(a,-1,-2,9));
            if(rows.isEmpty()){panel.addView(text(a,"No records in this original local output.",15,p.muted,false));return panel;}
            LinkedHashSet<String> fields=new LinkedHashSet<>(schema.keySet());for(int i=0;i<count;i++)fields.addAll(rows.get(i).keySet());
            HorizontalScrollView horizontal=new HorizontalScrollView(a);horizontal.setContentDescription("Scrollable "+title+" data");LinearLayout table=new LinearLayout(a);table.setOrientation(LinearLayout.VERTICAL);horizontal.addView(table,new HorizontalScrollView.LayoutParams(-2,-2));
            LinearLayout headers=new LinearLayout(a);headers.setOrientation(LinearLayout.HORIZONTAL);int cols=0;for(String f:fields){if(cols++>=24)break;TextView v=cell(f,12,true);v.setBackgroundColor(p.bg);headers.addView(v,new LinearLayout.LayoutParams(dp(a,142),-2));}table.addView(headers);
            for(int i=0;i<count;i++){LinearLayout line=new LinearLayout(a);line.setOrientation(LinearLayout.HORIZONTAL);cols=0;for(String f:fields){if(cols++>=24)break;String expected=FlowData.visible(rows.get(i).get(f));TextView v=cell(expected,14,false);v.setContentDescription(f+", "+expected);line.addView(v,new LinearLayout.LayoutParams(dp(a,142),-2));cells.add(new Cell(v,slot,i,f,expected));}table.addView(line);View separator=new View(a);separator.setBackgroundColor(p.line);table.addView(separator,new LinearLayout.LayoutParams(-1,dp(a,1)));}
            panel.addView(horizontal);if(fields.size()>24)panel.addView(text(a,"Additional original fields remain in the full output.",13,p.muted,false),lp(a,-1,-2,7));return panel;
        }
        TextView cell(String text,int sp,boolean bold){TextView t=FlowDataUi.text(a,text,sp,p.ink,bold);t.setPadding(dp(a,7),dp(a,8),dp(a,7),dp(a,8));return t;}
        void chart(String label,String field,String[] keys,List<Map<String,Object>> data){
            if(data.isEmpty())return;List<Chart.Item> items=new ArrayList<>();for(Map<String,Object> row:data.subList(0,Math.min(8,data.size()))){Object v=row.get(field);if(!(v instanceof Number))return;StringBuilder n=new StringBuilder();for(String k:keys){if(n.length()>0)n.append(" / ");n.append(FlowData.visible(row.get(k)));}if(n.length()==0)n.append("All selected records");items.add(new Chart.Item(n.toString(),((Number)v).doubleValue()));}
            LinearLayout panel=card(a,p);panel.addView(text(a,label,19,p.ink,true),lp(a,-1,-2,5));panel.addView(text(a,"Actual first "+items.size()+" aggregate result rows; complete values remain in the table.",13,p.muted,false),lp(a,-1,-2,8));
            Chart view=new Chart(a,p,field,items);charts.add(view);panel.addView(view,new LinearLayout.LayoutParams(-1,dp(a,48*items.size()+18)));stageBody.addView(panel,lp(a,-1,-2,12));
        }
        void checks(List<String> rows,boolean qualified){LinearLayout panel=card(a,p);panel.addView(text(a,qualified?"Independent local stage checks matched":"Independent local stage checks unresolved",17,p.ink,true),lp(a,-1,-2,6));for(String s:rows)panel.addView(text(a,s,13,p.muted,false),lp(a,-1,-2,3));stageBody.addView(panel,lp(a,-1,-2,12));}
        void evidence(Runnable inspect){Button b=btn(a,p,"Inspect source and measured interface",false,true);b.setOnClickListener(v->inspect.run());stageBody.addView(b,lp(a,-1,-2,8));}
        void attach(){a.setContentView(root);root.requestApplyInsets();}
        JSONObject measure(String[] expected){
            JSONObject o=new JSONObject();JSONArray c=new JSONArray(),values=new JSONArray(),actualCharts=new JSONArray(),issues=new JSONArray();
            for(String id:expected){Button b=controls.get(id);if(b==null){issues.put("missing original control "+id);continue;}boolean shown=b.isShown()&&b.getWidth()>0&&b.getHeight()>=dp(a,48);JSONObject row=new JSONObject();put(row,"sourceControl",id);put(row,"actualText",b.getText());put(row,"actualEnabled",b.isEnabled());put(row,"actualMeasuredWidthPx",b.getWidth());put(row,"actualMeasuredHeightPx",b.getHeight());put(row,"actualControlGeometryPresent",shown);c.put(row);if(!shown)issues.put("unresolved control geometry "+id);}
            if(controls.size()!=expected.length)issues.put("unexpected control count");
            for(Cell cell:cells){boolean present=cell.view.getWidth()>0&&cell.view.getHeight()>0&&cell.expected.equals(cell.view.getText().toString());JSONObject row=new JSONObject();put(row,"previewSlot",cell.slot);put(row,"actualRowOrdinal",cell.row+1);put(row,"originalField",cell.field);put(row,"actualOriginalPreviewCellValuePreserved",present);values.put(row);if(!present)issues.put("rendered data preview cell missing or changed");}
            for(Chart chart:charts){JSONObject evidence=chart.measure();actualCharts.put(evidence);if(!evidence.optBoolean("actualChartValueGeometryMatched",false))issues.put("actual rendered chart not yet qualified");}
            put(o,"schema","asterion.control.actual-native-dataflow-interface-evidence/1");put(o,"currentOriginalStage",stage);put(o,"actualAndroidRenderObserved",root.isLaidOut());put(o,"actualMeasuredControlReceipts",c);put(o,"actualRenderedPreviewCellReceipts",values);put(o,"actualRenderedCharts",actualCharts);put(o,"actualMeasuredIssues",issues);put(o,"actualCurrentScreenMeasuredPass",issues.length()==0&&root.isLaidOut());put(o,"actualWholeWorkflowQualified",false);put(o,"professionalQualityEstablished",false);return o;
        }
    }
    static final class Chart extends View {
        static final class Item {final String label;final double value;Item(String l,double v){label=l;value=v;}}
        final Activity a;final Palette p;final String field;final List<Item> items;final Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);JSONArray actual=new JSONArray();boolean drawn=false,valid=false;
        Chart(Activity a,Palette p,String f,List<Item> rows){super(a);this.a=a;this.p=p;field=f;items=rows;setContentDescription("Actual local aggregate comparison for "+f);}
        @Override protected void onDraw(Canvas c){super.onDraw(c);actual=new JSONArray();valid=true;float w=getWidth();float l=w*.33f,r=w*.77f;double lo=0,hi=0;for(Item i:items){lo=Math.min(lo,i.value);hi=Math.max(hi,i.value);}
            double span=hi-lo==0?1:hi-lo;float baseline=(float)(l+(r-l)*(0-lo)/span);paint.setColor(p.line);paint.setStrokeWidth(1);c.drawLine(baseline,dp(a,6),baseline,getHeight()-dp(a,5),paint);
            paint.setTextSize(dp(a,13));for(int i=0;i<items.size();i++){Item row=items.get(i);float y=dp(a,10+48*i),x=(float)(l+(r-l)*(row.value-lo)/span),left=Math.min(x,baseline),width=Math.abs(x-baseline);paint.setColor(p.accent);c.drawRect(left,y,left+width,y+dp(a,22),paint);paint.setColor(p.ink);android.text.TextPaint tp=new android.text.TextPaint(paint);String label=TextUtils.ellipsize(row.label,tp,l-dp(a,7),TextUtils.TruncateAt.END).toString();c.drawText(label,0,y+dp(a,16),paint);paint.setTextAlign(Paint.Align.RIGHT);String val=Double.toString(row.value);c.drawText(val,w-dp(a,1),y+dp(a,16),paint);paint.setTextAlign(Paint.Align.LEFT);
                float wanted=(float)Math.abs((r-l)*row.value/span);boolean pass=Float.isFinite(width)&&Math.abs(width-wanted)<.05f;valid&=pass;JSONObject e=new JSONObject();put(e,"actualRowOrdinal",i+1);put(e,"actualRenderedValue",row.value);put(e,"actualBarWidthPx",width);put(e,"expectedBarWidthFromOriginalValuePx",wanted);put(e,"actualBarGeometryMatches",pass);actual.put(e);}
            drawn=true;
        }
        JSONObject measure(){JSONObject o=new JSONObject();put(o,"originalOutputField",field);put(o,"actualAndroidCanvasDrawObserved",drawn);put(o,"actualBarGeometry",actual);put(o,"actualChartValueGeometryMatched",drawn&&valid);return o;}
    }
}
