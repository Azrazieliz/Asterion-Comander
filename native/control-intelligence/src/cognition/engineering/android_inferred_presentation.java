package __GENERATED_PACKAGE__;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Source-observed output presentation. Card, table and interval variants
 * are selected by generated visual plan, not a fixed application-domain UI. */
final class ResultPresentation {
    final Context context;final TypedEditors style;final Map<String,JSONObject> visual=new HashMap<>();
    ResultPresentation(Context c,TypedEditors style,JSONObject plan){
        context=c;this.style=style;JSONObject v=plan.optJSONObject("derivedVisualPresentation");JSONArray views=v==null?null:v.optJSONArray("views");
        if(views!=null)for(int i=0;i<views.length();i++){JSONObject x=views.optJSONObject(i);if(x!=null)visual.put(x.optString("path"),x);}
    }
    private static String ptr(String k){return k.replace("~","~0").replace("/","~1");}
    LinearLayout card(String label){
        LinearLayout c=style.column();c.setPadding(style.dp(16),style.dp(12),style.dp(16),style.dp(14));GradientDrawable bg=new GradientDrawable();bg.setColor(style.card);bg.setCornerRadius(style.dp(18));c.setBackground(bg);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.setMargins(0,0,0,style.dp(10));c.setLayoutParams(lp);
        TextView title=style.text(label,14,style.muted);title.setTypeface(null,Typeface.BOLD);c.addView(title);return c;
    }
    View value(String label,Object value,String path){
        LinearLayout c=card(label);
        if(value instanceof Map<?,?> m){for(var e:m.entrySet())c.addView(value(AppModel.human(String.valueOf(e.getKey())),e.getValue(),path+"/"+ptr(String.valueOf(e.getKey()))));return c;}
        if(value instanceof List<?> rows){
            JSONObject v=visual.get(path);if(v!=null&&"interval-timeline".equals(v.optString("kind"))&&timeline(c,rows,v))return c;
            if(v!=null&&("record-table".equals(v.optString("kind"))||"grouped-metric-table".equals(v.optString("kind")))&&table(c,rows,v))return c;
            if(rows.isEmpty())c.addView(style.text("No items",15,style.muted));else for(int i=0;i<Math.min(rows.size(),256);i++)c.addView(value("Item "+(i+1),rows.get(i),path+"/"+i));
            if(rows.size()>256)c.addView(style.text("Showing 256 of "+rows.size()+" items",14,style.muted));return c;
        }
        TextView text=style.text(value==null?"—":value instanceof Boolean b?(b?"Yes":"No"):String.valueOf(value),value instanceof Number?28:20,style.fg);
        text.setTextIsSelectable(true);c.addView(text);return c;
    }
    private boolean table(LinearLayout c,List<?> rows,JSONObject config){
        JSONArray cols=config.optJSONArray("columns");if(cols==null||cols.length()==0||rows.stream().anyMatch(x->!(x instanceof Map)))return false;
        HorizontalScrollView scroll=new HorizontalScrollView(context);scroll.setFillViewport(true);TableLayout table=new TableLayout(context);
        TableRow header=new TableRow(context);for(int j=0;j<cols.length();j++){JSONObject col=cols.optJSONObject(j);if(col==null)return false;TextView v=style.text(col.optString("label"),13,style.muted);v.setTypeface(null,Typeface.BOLD);v.setPadding(style.dp(8),style.dp(6),style.dp(12),style.dp(6));header.addView(v);}table.addView(header);
        for(Object value:rows.subList(0,Math.min(rows.size(),256))){Map<?,?> row=(Map<?,?>)value;TableRow tr=new TableRow(context);
            for(int j=0;j<cols.length();j++){JSONObject col=cols.optJSONObject(j);Object nested=col.has("nestedRecord")?row.get(col.optString("nestedRecord")):row;
                Object cell=nested instanceof Map<?,?>m?m.get(col.optString("field")):null;TextView t=style.text(cell==null?"—":String.valueOf(cell),15,style.fg);t.setPadding(style.dp(8),style.dp(8),style.dp(12),style.dp(8));tr.addView(t);}table.addView(tr);}
        scroll.addView(table);c.addView(scroll);return true;
    }
    private boolean timeline(LinearLayout c,List<?> rows,JSONObject config){
        if(rows.isEmpty()||rows.stream().anyMatch(x->!(x instanceof Map)))return false;String start=config.optString("startField"),end=config.optString("endField"),label=config.optString("labelField");double lo=Double.POSITIVE_INFINITY,hi=Double.NEGATIVE_INFINITY;
        for(Object x:rows){Map<?,?>r=(Map<?,?>)x;if(!(r.get(start) instanceof Number a)||!(r.get(end) instanceof Number z))return false;lo=Math.min(lo,a.doubleValue());hi=Math.max(hi,z.doubleValue());}if(!Double.isFinite(lo)||!Double.isFinite(hi)||hi<=lo)return false;
        double span=hi-lo;c.addView(style.text(lo+" — "+hi,13,style.muted));
        for(Object x:rows.subList(0,Math.min(rows.size(),128))){Map<?,?>r=(Map<?,?>)x;double a=((Number)r.get(start)).doubleValue(),z=((Number)r.get(end)).doubleValue();if(z<a)return false;Object name=r.get(label);c.addView(style.text((name==null?"Interval":name.toString())+"  "+a+"–"+z,14,style.fg));
            LinearLayout axis=new LinearLayout(context);axis.setOrientation(LinearLayout.HORIZONTAL);axis.setLayoutParams(new LinearLayout.LayoutParams(-1,style.dp(12)));View leading=new View(context),bar=new View(context),trailing=new View(context);
            bar.setBackgroundColor(style.accent);axis.addView(leading,new LinearLayout.LayoutParams(0,-1,(float)Math.max(0,(a-lo)/span)));axis.addView(bar,new LinearLayout.LayoutParams(0,-1,(float)Math.max(0.001,(z-a)/span)));axis.addView(trailing,new LinearLayout.LayoutParams(0,-1,(float)Math.max(0,(hi-z)/span)));c.addView(axis);}
        return true;
    }
}
