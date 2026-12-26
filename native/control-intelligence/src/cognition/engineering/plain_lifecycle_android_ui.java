package __PACKAGE__;

import android.app.Activity;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.View;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;

/** Reusable Android rendering primitives, not an operation/entity interpreter. */
final class LedgerUi {
    static final class Palette {
        final int bg,panel,text,muted,accent,accentText,line;
        Palette(int bg,int panel,int text,int muted,int accent,int accentText,int line){this.bg=bg;this.panel=panel;this.text=text;this.muted=muted;this.accent=accent;this.accentText=accentText;this.line=line;}
    }
    private final Activity host;private final Palette palette;private final LinearLayout body;
    private final ArrayList<View> controls=new ArrayList<>();
    LedgerUi(Activity host,Palette palette,String title,String subtitle,Runnable back){
        this.host=host;this.palette=palette;LinearLayout root=new LinearLayout(host);root.setOrientation(LinearLayout.VERTICAL);root.setBackgroundColor(palette.bg);
        root.setOnApplyWindowInsetsListener((view,insets)->{if(android.os.Build.VERSION.SDK_INT>=30){android.graphics.Insets edges=insets.getInsets(WindowInsets.Type.systemBars());view.setPadding(edges.left,edges.top,edges.right,edges.bottom);}else{view.setPadding(insets.getSystemWindowInsetLeft(),insets.getSystemWindowInsetTop(),insets.getSystemWindowInsetRight(),insets.getSystemWindowInsetBottom());}return insets;});
        LinearLayout header=new LinearLayout(host);header.setOrientation(LinearLayout.VERTICAL);header.setPadding(dp(20),dp(14),dp(20),dp(12));root.addView(header);
        if(back!=null){Button b=button("← Overview",false,back);header.addView(b);}
        header.addView(text(title,27,palette.text,true));if(!subtitle.isBlank())header.addView(text(subtitle,14,palette.muted,false));
        ScrollView scroll=new ScrollView(host);scroll.setFillViewport(true);root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));body=new LinearLayout(host);body.setOrientation(LinearLayout.VERTICAL);body.setPadding(dp(20),dp(6),dp(20),dp(24));scroll.addView(body,new ScrollView.LayoutParams(-1,-2));host.setContentView(root);
    }
    int dp(int n){return Math.round(n*host.getResources().getDisplayMetrics().density);}
    TextView text(String value,int sp,int color,boolean bold){TextView v=new TextView(host);v.setText(value);v.setTextSize(sp);v.setTextColor(color);if(bold)v.setTypeface(Typeface.DEFAULT,Typeface.BOLD);return v;}
    private GradientDrawable shape(int color,int edge,int radius){GradientDrawable b=new GradientDrawable();b.setColor(color);b.setCornerRadius(dp(radius));b.setStroke(dp(1),edge);return b;}
    LinearLayout group(String label){LinearLayout card=new LinearLayout(host);card.setOrientation(LinearLayout.VERTICAL);card.setPadding(dp(16),dp(14),dp(16),dp(14));card.setBackground(shape(palette.panel,palette.line,16));LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.bottomMargin=dp(12);body.addView(card,lp);if(!label.isBlank())card.addView(text(label,18,palette.text,true));return card;}
    Button button(String label,boolean primary,Runnable action){Button b=new Button(host);b.setAllCaps(false);b.setText(label);b.setTextColor(primary?palette.accentText:palette.text);b.setBackground(shape(primary?palette.accent:palette.panel,primary?palette.accent:palette.line,10));b.setMinHeight(dp(48));b.setMinimumHeight(dp(48));b.setPadding(dp(14),dp(8),dp(14),dp(8));b.setOnClickListener(v->action.run());controls.add(b);return b;}
    void action(LinearLayout group,String label,boolean primary,Runnable action){Button b=button(label,primary,action);LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.topMargin=dp(8);group.addView(b,p);}
    void description(LinearLayout group,String value){TextView v=text(value,14,palette.muted,false);v.setPadding(0,dp(6),0,dp(6));group.addView(v);}
    EditText field(LinearLayout group,String label,String hint,String value){group.addView(text(label,13,palette.text,true));EditText e=new EditText(host);e.setTextColor(palette.text);e.setHintTextColor(palette.muted);e.setSingleLine(true);e.setText(value);e.setHint(hint);e.setPadding(dp(12),0,dp(12),0);e.setBackground(shape(palette.bg,palette.line,8));e.setMinHeight(dp(48));e.setMinimumHeight(dp(48));LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.topMargin=dp(4);p.bottomMargin=dp(12);group.addView(e,p);controls.add(e);return e;}
    void row(LinearLayout group,String label,String details,Runnable open){LinearLayout row=new LinearLayout(host);row.setOrientation(LinearLayout.VERTICAL);row.setPadding(dp(12),dp(12),dp(12),dp(12));row.setBackground(shape(palette.bg,palette.line,10));row.addView(text(label,16,palette.text,true));row.addView(text(details,13,palette.muted,false));LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.topMargin=dp(8);group.addView(row,p);if(open!=null){row.setOnClickListener(v->open.run());row.setFocusable(true);row.setContentDescription(label+". "+details);controls.add(row);}}
    void message(String value){if(!value.isBlank())description(group("Current result"),value);}
    private static double lum(int c){double[] v={Color.red(c)/255.,Color.green(c)/255.,Color.blue(c)/255.};for(int i=0;i<3;i++)v[i]=v[i]<=.04045?v[i]/12.92:Math.pow((v[i]+.055)/1.055,2.4);return .2126*v[0]+.7152*v[1]+.0722*v[2];}
    private static double contrast(int a,int b){double x=lum(a),y=lum(b);return(Math.max(x,y)+.05)/(Math.min(x,y)+.05);}
    void observe(java.util.function.Consumer<JSONObject> observer){body.post(()->{try{JSONArray rows=new JSONArray();float density=host.getResources().getDisplayMetrics().density;for(View v:controls){if(!v.isAttachedToWindow())continue;JSONObject row=new JSONObject().put("heightDp",v.getHeight()/density).put("widthDp",v.getWidth()/density).put("targetHeightAtLeast48Dp",v.getHeight()/density>=48).put("actuallyMeasured",true);if(v instanceof TextView){TextView t=(TextView)v;row.put("actualText",t.getText().toString()).put("actualTextSizeSp",t.getTextSize()/host.getResources().getDisplayMetrics().scaledDensity);}rows.put(row);}observer.accept(new JSONObject().put("actualNativeMeasuredControls",rows).put("paletteTextContrast",contrast(palette.text,palette.panel)).put("paletteAccentContrast",contrast(palette.accentText,palette.accent)).put("independentProductQualityEstablished",false));}catch(Exception ignored){}});}
}
