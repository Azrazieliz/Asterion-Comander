package @PACKAGE@;
import android.content.Context;
import android.graphics.*;
import android.text.TextUtils;
import android.view.*;
import android.widget.*;
import java.util.*;
import java.math.*;
import org.json.*;

/** Reusable renderers selected by native source-derived visualization plans.
 * Every visual includes exact-value accessible text/table; unsupported runtime
 * values fall back to ordinary result cards, not fabricated geometry.
 */
public final class NativeResultViews {
    private static final int INK=0xff16243b,MUTED=0xff4c5f78,GRID=0xffdce2ec;
    private static final int[] PALETTE={0xff244d88,0xff287c82,0xff6d568b,0xffa96935,0xff397849,0xff9b4269};
    private NativeResultViews(){}
    private static int dp(Context context,int value){return Math.round(context.getResources().getDisplayMetrics().density*value);}
    private static TextView text(Context c,String value,boolean head){
        TextView t=new TextView(c);t.setText(value);t.setTextColor(head?INK:MUTED);t.setTextSize(head?14:13);
        if(head)t.setTypeface(null,Typeface.BOLD);t.setPadding(dp(c,10),dp(c,8),dp(c,10),dp(c,8));return t;
    }
    private static String value(Object v){return v==null?"—":String.valueOf(v);}
    private static Object field(Map<?,?> row,JSONObject column) {
        String nested=column.optString("nestedRecord","");
        Object source=nested.isEmpty()?row:row.get(nested);
        return source instanceof Map<?,?> m?m.get(column.optString("field")):null;
    }
    private static void table(Context c,LinearLayout parent,List<?> rows,JSONObject view){
        JSONArray columns=view.optJSONArray("columns");if(columns==null||columns.length()==0)return;
        HorizontalScrollView scroll=new HorizontalScrollView(c);scroll.setFillViewport(true);
        TableLayout table=new TableLayout(c);table.setShrinkAllColumns(false);table.setStretchAllColumns(false);scroll.addView(table);
        TableRow header=new TableRow(c);header.setBackgroundColor(0xffe6edf7);
        for(int i=0;i<columns.length();i++){JSONObject col=columns.optJSONObject(i);TextView t=text(c,col.optString("label"),true);t.setMinWidth(dp(c,100));header.addView(t);}table.addView(header);
        int limit=Math.min(rows.size(),200);
        for(int i=0;i<limit;i++){Object item=rows.get(i);if(!(item instanceof Map<?,?> row))continue;TableRow line=new TableRow(c);if(i%2==1)line.setBackgroundColor(0xfff0f3f8);
            for(int j=0;j<columns.length();j++){JSONObject col=columns.optJSONObject(j);TextView t=text(c,value(field(row,col)),false);t.setMaxWidth(dp(c,280));t.setContentDescription(col.optString("label")+": "+value(field(row,col)));line.addView(t);}table.addView(line);
        }
        parent.addView(scroll,new LinearLayout.LayoutParams(-1,-2));if(limit<rows.size())parent.addView(text(c,"Showing "+limit+" of "+rows.size()+" exact rows.",false));
    }
    private static BigDecimal number(Object v){
        if(!(v instanceof Number))return null;try{return new BigDecimal(v.toString());}catch(NumberFormatException e){return null;}
    }
    private static final class Interval{
        final BigDecimal start,end; final String label,group;
        Interval(BigDecimal start,BigDecimal end,String label,String group){this.start=start;this.end=end;this.label=label;this.group=group;}
    }
    private static ArrayList<Interval> intervals(List<?> rows,JSONObject view){
        ArrayList<Interval> result=new ArrayList<>();String start=view.optString("startField"),end=view.optString("endField"),label=view.optString("labelField",""),group=view.optString("groupField","");
        int limit=Math.min(rows.size(),100);for(int i=0;i<limit;i++){if(!(rows.get(i) instanceof Map<?,?> row))return null;BigDecimal a=number(row.get(start)),b=number(row.get(end));if(a==null||b==null||a.compareTo(b)>0)return null;
            result.add(new Interval(a,b,label.isEmpty()?"Row "+(i+1):value(row.get(label)),group.isEmpty()?"":value(row.get(group))));
        }return result;
    }
    private static final class Timeline extends View{
        final List<Interval> rows;final BigDecimal min,max,span;final Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);
        Timeline(Context context,List<Interval> rows){super(context);this.rows=rows;BigDecimal lo=rows.get(0).start,hi=rows.get(0).end;
            for(Interval row:rows){lo=lo.min(row.start);hi=hi.max(row.end);}min=lo;max=hi;BigDecimal width=max.subtract(min);span=width.signum()==0?BigDecimal.ONE:width;
            setContentDescription("Interval timeline with "+rows.size()+" displayed rows, from "+min.toPlainString()+" to "+max.toPlainString()+". Exact values listed in table.");
        }
        private float fraction(BigDecimal value){return value.subtract(min).divide(span,MathContext.DECIMAL64).floatValue();}
        private float x(BigDecimal value,float left,float right){return left+(right-left)*fraction(value);}
        @Override protected void onDraw(Canvas canvas){super.onDraw(canvas);Context c=getContext();float left=dp(c,150),right=getWidth()-dp(c,20),top=dp(c,30),height=dp(c,30);
            paint.setTextSize(dp(c,11));paint.setStrokeWidth(dp(c,1));
            for(int i=0;i<=4;i++){float at=left+(right-left)*i/4f;paint.setColor(GRID);canvas.drawLine(at,top,at,top+rows.size()*height,paint);paint.setColor(MUTED);
                BigDecimal tick=min.add(span.multiply(BigDecimal.valueOf(i)).divide(BigDecimal.valueOf(4),MathContext.DECIMAL64));if(max.compareTo(min)==0)tick=min;
                String label=tick.stripTrailingZeros().toPlainString();if(label.length()>20)label=tick.round(new MathContext(6)).toEngineeringString();canvas.drawText(label,at-dp(c,10),top-dp(c,8),paint);
            }
            for(int i=0;i<rows.size();i++){Interval row=rows.get(i);float y=top+i*height+dp(c,6);paint.setColor(INK);paint.setTextSize(dp(c,12));
                String title=row.group.isEmpty()?row.label:row.label+" · "+row.group;int maxChars=22;if(title.length()>maxChars)title=title.substring(0,maxChars-1)+"…";canvas.drawText(title,dp(c,7),y+dp(c,12),paint);
                paint.setColor(PALETTE[Math.floorMod(row.group.hashCode(),PALETTE.length)]);float a=x(row.start,left,right),b=x(row.end,left,right);canvas.drawRoundRect(new RectF(a,y,Math.max(a+dp(c,2),b),y+dp(c,17)),dp(c,4),dp(c,4),paint);
            }
        }
    }
    public static boolean render(Context c,LinearLayout parent,Object output,JSONObject plan,String path){
        if(!(output instanceof List<?> rows))return false;
        JSONObject derived=plan.optJSONObject("outputVisualizations");if(derived==null)return false;JSONArray views=derived.optJSONArray("views");if(views==null)return false;
        JSONObject view=null;for(int i=0;i<views.length();i++){JSONObject candidate=views.optJSONObject(i);if(candidate!=null&&path.equals(candidate.optString("path"))){view=candidate;break;}}
        if(view==null)return false;
        if(rows.isEmpty()){parent.addView(text(c,"No entries",false));return true;}
        if(rows.stream().anyMatch(x->!(x instanceof Map<?,?>)))return false;
        String kind=view.optString("kind");
        if("interval-timeline".equals(kind)){
            ArrayList<Interval> intervals=intervals(rows,view);if(intervals==null||intervals.isEmpty())return false;
            HorizontalScrollView scroll=new HorizontalScrollView(c);Timeline canvas=new Timeline(c,intervals);
            int width=Math.max(c.getResources().getDisplayMetrics().widthPixels-dp(c,72),dp(c,650));
            scroll.addView(canvas,new HorizontalScrollView.LayoutParams(width,dp(c,48+intervals.size()*30)));parent.addView(scroll);
            if(intervals.size()<rows.size())parent.addView(text(c,"Timeline displays the first "+intervals.size()+" of "+rows.size()+" intervals.",false));
            parent.addView(text(c,"Exact values",true));table(c,parent,rows,view);return true;
        }
        if("grouped-metric-table".equals(kind)||"record-table".equals(kind)){table(c,parent,rows,view);return true;}
        return false;
    }
}
