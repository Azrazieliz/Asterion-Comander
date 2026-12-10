package com.asterion.control;

import android.app.Activity;
import android.app.Dialog;
import android.content.res.Configuration;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/** Full-screen native owner workspace: fixed navigation, one scroll surface,
 * and compact functional rows. No competing native alert message/list panels. */
final class OwnerWorkspace {
    final Activity owner;
    final Dialog dialog;
    final LinearLayout root,body,header,footer;
    final ScrollView scroll;
    OwnerWorkspace(Activity owner,String title){
        this.owner=owner;DesignSystem.configure(owner);
        boolean dark=(owner.getResources().getConfiguration().uiMode&Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_YES;
        dialog=new Dialog(owner,dark?android.R.style.Theme_Material_NoActionBar:android.R.style.Theme_Material_Light_NoActionBar);
        root=DesignSystem.vertical(owner);root.setBackgroundColor(DesignSystem.BG);
        root.setOnApplyWindowInsetsListener((view,insets)->{
            if(android.os.Build.VERSION.SDK_INT>=30){
                android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|android.view.WindowInsets.Type.displayCutout());
                android.graphics.Insets keyboard=insets.getInsets(android.view.WindowInsets.Type.ime());
                root.setPadding(bars.left,bars.top,bars.right,Math.max(bars.bottom,keyboard.bottom));
            }return insets;
        });
        header=DesignSystem.horizontal(owner);header.setPadding(dp(8),dp(8),dp(12),dp(8));
        TextView back=action("‹",dialog::dismiss);back.setTextSize(30);back.setContentDescription("Back");
        header.addView(back,new LinearLayout.LayoutParams(dp(48),dp(48)));
        TextView heading=text(title,21,DesignSystem.TEXT,true);heading.setPadding(dp(8),0,dp(8),0);
        header.addView(heading,new LinearLayout.LayoutParams(0,-2,1));add(root,header);
        scroll=new ScrollView(owner);scroll.setFillViewport(true);scroll.setClipToPadding(false);
        body=DesignSystem.vertical(owner);body.setPadding(dp(16),dp(8),dp(16),dp(18));scroll.addView(body);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        footer=DesignSystem.horizontal(owner);footer.setPadding(dp(16),dp(6),dp(16),dp(8));footer.setVisibility(View.GONE);add(root,footer);
        dialog.setContentView(root);
        root.setFocusableInTouchMode(true);root.requestFocus();
    }
    int dp(int value){return DesignSystem.dp(owner,value);}
    TextView text(String value,int sp,int color,boolean bold){return DesignSystem.text(owner,value,sp,color,bold);}
    void add(LinearLayout parent,View child){parent.addView(child,new LinearLayout.LayoutParams(-1,-2));}
    void gap(int size){body.addView(new View(owner),new LinearLayout.LayoutParams(1,dp(size)));}
    void heading(String name){TextView t=text(name,12,DesignSystem.MUTED,true);t.setPadding(0,dp(18),0,dp(8));add(body,t);}
    TextView action(String label,Runnable run){
        TextView t=text(label,14,DesignSystem.PURPLE,true);t.setGravity(Gravity.CENTER);
        t.setMinHeight(dp(48));t.setMinWidth(dp(48));t.setPadding(dp(10),dp(6),dp(10),dp(6));
        DesignSystem.clickable(t,owner,DesignSystem.SURFACE2,0,14);t.setFocusable(true);t.setOnClickListener(v->run.run());return t;
    }
    void topAction(String label,Runnable run){header.addView(action(label,run));}
    void bottomAction(String label,Runnable run){footer.setVisibility(View.VISIBLE);footer.addView(action(label,run),new LinearLayout.LayoutParams(0,-2,1));}
    void row(String icon,String title,String subtitle,Runnable action){
        LinearLayout row=DesignSystem.horizontal(owner);row.setPadding(dp(9),dp(11),dp(7),dp(11));row.setMinimumHeight(dp(56));
        DesignSystem.clickable(row,owner,DesignSystem.SURFACE,0,12);
        row.addView(new DesignSystem.Icon(owner,icon,DesignSystem.PURPLE),new LinearLayout.LayoutParams(dp(23),dp(23)));
        LinearLayout labels=DesignSystem.vertical(owner);labels.setPadding(dp(12),0,dp(8),0);add(labels,text(title,15,DesignSystem.TEXT,true));
        if(subtitle!=null&&!subtitle.isEmpty()){TextView detail=text(subtitle,12,DesignSystem.MUTED,false);detail.setPadding(0,dp(5),0,0);add(labels,detail);}
        row.addView(labels,new LinearLayout.LayoutParams(0,-2,1));
        row.addView(new DesignSystem.Icon(owner,"arrow",DesignSystem.MUTED),new LinearLayout.LayoutParams(dp(17),dp(17)));
        row.setContentDescription(title+(subtitle==null||subtitle.isEmpty()?"":", "+subtitle));row.setFocusable(true);row.setOnClickListener(v->action.run());
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.bottomMargin=dp(3);body.addView(row,lp);
    }
    void show(){
        if(owner.isFinishing()||owner.isDestroyed())return;
        dialog.show();root.requestApplyInsets();Window window=dialog.getWindow();
        if(window!=null){
            window.setLayout(-1,-1);window.setStatusBarColor(DesignSystem.BG);window.setNavigationBarColor(DesignSystem.BG);
            window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
            boolean dark=(owner.getResources().getConfiguration().uiMode&Configuration.UI_MODE_NIGHT_MASK)==Configuration.UI_MODE_NIGHT_YES;
            if(!dark)window.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        }
    }
}
