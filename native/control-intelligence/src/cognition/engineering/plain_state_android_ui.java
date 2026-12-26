package __PACKAGE__;

import android.app.Activity;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.LinkedHashMap;
import java.util.Map;

/** Reusable Android widget lowering. The generated MainActivity owns all
 * original states, action choices, field roles, navigation, and event binding. */
final class FlowUi {
    static final class Palette {
        final int bg, surface, ink, muted, accent, onAccent, line;
        Palette(int bg,int surface,int ink,int muted,int accent,int onAccent,int line) {
            this.bg=bg; this.surface=surface; this.ink=ink; this.muted=muted;
            this.accent=accent; this.onAccent=onAccent; this.line=line;
        }
    }
    static final class ActionView {
        final Button button; final String event; final boolean expectedEnabled;
        ActionView(Button button,String event,boolean expectedEnabled) {
            this.button=button;this.event=event;this.expectedEnabled=expectedEnabled;
        }
    }
    static final class Screen {
        final Activity activity; final Palette palette; final String state, layout;
        final LinearLayout root, body, metrics, actions; final ScrollView scroll;
        final Map<String,ActionView> originalActions=new LinkedHashMap<>();
        final Map<String,TextView> originalFields=new LinkedHashMap<>();
        final Map<String,String> fieldExpected=new LinkedHashMap<>();
        final TextView heading, status;
        final boolean wide;
        Screen(Activity a,Palette p,String product,String stateId,String state,String layout,String explanation,
               String receipt,Runnable showMap) {
            this.activity=a;this.palette=p;this.state=stateId;this.layout=layout;
            wide=a.getResources().getConfiguration().screenWidthDp>=600;
            root=new LinearLayout(a);root.setOrientation(LinearLayout.VERTICAL);root.setBackgroundColor(p.bg);
            root.setOnApplyWindowInsetsListener((v,insets)->{
                if(Build.VERSION.SDK_INT>=30){
                    android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|android.view.WindowInsets.Type.displayCutout());
                    v.setPadding(bars.left,bars.top,bars.right,bars.bottom);
                }else{v.setPadding(insets.getSystemWindowInsetLeft(),insets.getSystemWindowInsetTop(),insets.getSystemWindowInsetRight(),insets.getSystemWindowInsetBottom());}
                return insets;
            });
            LinearLayout top=new LinearLayout(a);top.setOrientation(LinearLayout.HORIZONTAL);top.setGravity(Gravity.CENTER_VERTICAL);
            top.setPadding(dp(a,20),dp(a,12),dp(a,16),dp(a,12));top.setBackgroundColor(p.surface);
            TextView branding=text(a,product,20,p.ink,true);top.addView(branding,new LinearLayout.LayoutParams(0,-2,1));
            Button map=button(a,p,"Workflow map",false,true);map.setContentDescription("Inspect original workflow map");
            map.setOnClickListener(v->showMap.run());top.addView(map,new LinearLayout.LayoutParams(-2,-2));
            root.addView(top,new LinearLayout.LayoutParams(-1,-2));
            View divider=new View(a);divider.setBackgroundColor(p.line);root.addView(divider,new LinearLayout.LayoutParams(-1,dp(a,1)));
            scroll=new ScrollView(a);scroll.setFillViewport(true);scroll.setClipToPadding(false);scroll.setPadding(dp(a,20),dp(a,22),dp(a,20),dp(a,24));
            body=new LinearLayout(a);body.setOrientation(LinearLayout.VERTICAL);scroll.addView(body,new ScrollView.LayoutParams(-1,-2));root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
            TextView label=text(a,layout.equals("terminal")?"ORIGINAL PATH COMPLETE":layout.equals("monitor")?"ACTIVE WORKFLOW STATE":"CURRENT WORKFLOW STEP",12,p.muted,true);body.addView(label);
            heading=text(a,state,layout.equals("terminal")?34:32,p.ink,true);if(Build.VERSION.SDK_INT>=28)heading.setAccessibilityHeading(true);heading.setFocusable(true);heading.setPadding(0,dp(a,8),0,dp(a,8));body.addView(heading);
            TextView lead=text(a,explanation,16,p.muted,false);lead.setLineSpacing(dp(a,2),1.1f);body.addView(lead,params(a,-1,-2,0,0,0,18));
            status=text(a,receipt,14,p.muted,false);status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
            if(!receipt.isEmpty())body.addView(status,params(a,-1,-2,0,0,0,12));
            metrics=new LinearLayout(a);metrics.setOrientation(LinearLayout.VERTICAL);
            actions=new LinearLayout(a);actions.setOrientation(LinearLayout.VERTICAL);
            if(layout.equals("monitor")){body.addView(metrics,params(a,-1,-2,0,0,0,16));body.addView(actions);}
            else if(layout.equals("decision")&&wide){
                LinearLayout columns=new LinearLayout(a);columns.setOrientation(LinearLayout.HORIZONTAL);columns.setGravity(Gravity.TOP);
                LinearLayout.LayoutParams ap=new LinearLayout.LayoutParams(0,-2,3);ap.rightMargin=dp(a,14);columns.addView(actions,ap);
                columns.addView(metrics,new LinearLayout.LayoutParams(0,-2,2));body.addView(columns);
            } else if(layout.equals("terminal")){body.addView(metrics);body.addView(actions);}
            else {body.addView(actions,params(a,-1,-2,0,0,0,16));body.addView(metrics);}
        }
        void field(String id,String label,String role,String value){
            LinearLayout card=card(activity,palette);card.setContentDescription(label+", "+role+", "+value);
            TextView cap=text(activity,label,13,palette.muted,true);card.addView(cap);
            TextView number=text(activity,value,layout.equals("monitor")?30:22,palette.ink,true);
            card.addView(number,params(activity,-1,-2,0,5,0,3));
            TextView why=text(activity,role,12,palette.muted,false);card.addView(why);
            metrics.addView(card,params(activity,-1,-2,0,0,0,10));originalFields.put(id,number);fieldExpected.put(id,value);
        }
        void action(String event,String label,String target,String[] conditions,String[] outcomes,
                    boolean allowed,String reason,Runnable invoke){
            LinearLayout card=card(activity,palette);card.setTag(event);
            TextView title=text(activity,label,layout.equals("decision")?21:18,palette.ink,true);card.addView(title);
            TextView targetLine=text(activity,"Next: "+target,14,palette.muted,false);card.addView(targetLine,params(activity,-1,-2,0,4,0,8));
            for(String condition:conditions){TextView c=text(activity,condition,14,palette.muted,false);c.setPadding(dp(activity,8),dp(activity,5),0,dp(activity,5));card.addView(c);}
            for(String outcome:outcomes){TextView c=text(activity,outcome,14,palette.ink,false);card.addView(c,params(activity,-1,-2,0,3,0,3));}
            if(!allowed&&!reason.isEmpty()){TextView c=text(activity,reason,13,palette.muted,false);card.addView(c,params(activity,-1,-2,0,4,0,6));}
            Button b=button(activity,palette,label,true,allowed);b.setTag(event);b.setContentDescription(label+"; transitions to "+target+(allowed?"":"; unavailable under original condition"));
            b.setOnClickListener(v->invoke.run());card.addView(b,params(activity,-1,-2,0,12,0,0));
            actions.addView(card,params(activity,-1,-2,0,0,0,12));originalActions.put(event,new ActionView(b,event,allowed));
        }
        void terminal(String text){
            LinearLayout card=card(activity,palette);TextView title=text(activity,"Path ended",21,palette.ink,true);card.addView(title);
            card.addView(FlowUi.text(activity,text,16,palette.muted,false),params(activity,-1,-2,0,7,0,0));actions.addView(card);
        }
        void attach(){activity.setContentView(root);root.requestApplyInsets();root.post(()->heading.requestFocus());}
        JSONObject inspect(String[] expectedEvents,String[] expectedFields){
            JSONObject result=new JSONObject();JSONArray controls=new JSONArray(),fields=new JSONArray(),issues=new JSONArray();
            for(String expected:expectedEvents){ActionView a=originalActions.get(expected);if(a==null){issues.put("missing original event "+expected);continue;}
                Button b=a.button;int[] location=new int[2];b.getLocationInWindow(location);
                boolean present=b.isShown()&&b.getWidth()>0&&b.getHeight()>0;
                boolean touch=b.getHeight()>=dp(activity,48);boolean enabled=b.isEnabled()==a.expectedEnabled;
                double measuredContrast=contrast(b.getCurrentTextColor(),a.expectedEnabled?palette.accent:palette.surface);
                if(!present||!touch||!enabled||a.expectedEnabled&&measuredContrast<4.5)issues.put("event layout/status/contrast unresolved: "+expected);
                JSONObject row=new JSONObject();put(row,"originalEvent",expected);put(row,"actualText",b.getText().toString());
                put(row,"actualEnabled",b.isEnabled());put(row,"actualOriginalGuardStatusMatches",enabled);
                put(row,"actualMeasuredWidthPx",b.getWidth());put(row,"actualMeasuredHeightPx",b.getHeight());
                put(row,"actualWindowX",location[0]);put(row,"actualWindowY",location[1]);put(row,"actualSourceControlPresent",present);
                put(row,"actualMinimumTouchTargetMet",touch);put(row,"actualTextToButtonPaletteContrast",measuredContrast);controls.put(row);
            }
            for(String expected:expectedFields){TextView v=originalFields.get(expected);
                boolean present=v!=null&&v.getWidth()>0&&v.getHeight()>0&&v.getText().toString().equals(fieldExpected.get(expected));
                JSONObject f=new JSONObject();put(f,"originalField",expected);put(f,"actualOriginalFieldRenderedAndValueMatched",present);fields.put(f);
                if(!present)issues.put("field layout/value unresolved: "+expected);
            }
            if(originalActions.size()!=expectedEvents.length)issues.put("unexpected event control count");
            put(result,"schema","asterion.control.actual-native-state-interface-measurement/1");put(result,"currentSourceState",state);put(result,"currentGeneratedLayout",layout);
            put(result,"actualAndroidRenderObserved",root.isLaidOut());put(result,"actualMeasuredSourceEventControls",controls);put(result,"actualMeasuredSourceFields",fields);
            put(result,"actualViewportWidthPx",root.getWidth());put(result,"actualViewportHeightPx",root.getHeight());put(result,"actualMeasuredIssues",issues);
            put(result,"actualCurrentScreenMeasuredPass",issues.length()==0&&root.isLaidOut());put(result,"actualAndroidFullWorkflowQualified",false);put(result,"professionalQualityEstablished",false);
            return result;
        }
    }
    static int dp(Activity a,int v){return Math.round(v*a.getResources().getDisplayMetrics().density);}
    static TextView text(Activity a,String s,int sp,int color,boolean bold){
        TextView v=new TextView(a);v.setText(s);v.setTextColor(color);v.setTextSize(sp);
        if(bold)v.setTypeface(Typeface.create("sans-serif-medium",Typeface.NORMAL));v.setBreakStrategy(android.text.Layout.BREAK_STRATEGY_HIGH_QUALITY);return v;
    }
    static LinearLayout.LayoutParams params(Activity a,int w,int h,int l,int t,int r,int b){
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(w,h);p.setMargins(dp(a,l),dp(a,t),dp(a,r),dp(a,b));return p;
    }
    static GradientDrawable background(Activity a,int fill,int line,int radius){
        GradientDrawable d=new GradientDrawable();d.setColor(fill);d.setCornerRadius(dp(a,radius));if(line!=0)d.setStroke(dp(a,1),line);return d;
    }
    static LinearLayout card(Activity a,Palette p){
        LinearLayout v=new LinearLayout(a);v.setOrientation(LinearLayout.VERTICAL);v.setPadding(dp(a,16),dp(a,15),dp(a,16),dp(a,15));v.setBackground(background(a,p.surface,p.line,12));return v;
    }
    static Button button(Activity a,Palette p,String label,boolean primary,boolean enabled){
        Button b=new Button(a);b.setAllCaps(false);b.setText(label);b.setTextSize(15);b.setMinHeight(dp(a,48));b.setMinimumHeight(dp(a,48));
        b.setPadding(dp(a,14),dp(a,9),dp(a,14),dp(a,9));
        b.setTextColor(primary&&enabled?p.onAccent:enabled?p.ink:p.muted);
        b.setBackground(background(a,primary&&enabled?p.accent:p.surface,p.line,9));b.setEnabled(enabled);return b;
    }
    private static double luminance(int color){
        double[] x={Color.red(color)/255.0,Color.green(color)/255.0,Color.blue(color)/255.0};
        for(int i=0;i<3;i++)x[i]=x[i]<=.04045?x[i]/12.92:Math.pow((x[i]+.055)/1.055,2.4);
        return x[0]*.2126+x[1]*.7152+x[2]*.0722;
    }
    private static double contrast(int a,int b){double x=luminance(a),y=luminance(b);return(Math.max(x,y)+.05)/(Math.min(x,y)+.05);}
    static void put(JSONObject obj,String key,Object value){try{obj.put(key,value);}catch(org.json.JSONException e){throw new IllegalStateException(e);}}
}
