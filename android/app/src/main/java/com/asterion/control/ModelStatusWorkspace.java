package com.asterion.control;

import android.app.Activity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONObject;
import org.json.JSONArray;
import java.util.concurrent.Executor;

/** Owner-facing read-only model state. This screen never loads weights,
 * changes the inference backend, runs a benchmark, or guesses readiness. */
final class ModelStatusWorkspace {
    private ModelStatusWorkspace(){}
    static void show(Activity owner,Executor executor){
        OwnerWorkspace page=new OwnerWorkspace(owner,"Assistant model");
        final boolean[] running={false};
        Runnable refresh=()->{
            if(running[0]||owner.isDestroyed()||!page.dialog.isShowing())return;
            running[0]=true;page.body.removeAllViews();
            page.add(page.body,page.text("Reading installed model state…",15,DesignSystem.MUTED,false));
            try{executor.execute(()->{
                JSONObject state=null;String error="";
                try{state=OnDeviceLlm.status(owner.getApplicationContext());}
                catch(Exception|LinkageError failure){error=failure.getClass().getSimpleName();}
                final JSONObject result=state;final String reason=error;
                owner.runOnUiThread(()->{
                    running[0]=false;if(owner.isDestroyed()||!page.dialog.isShowing())return;
                    page.body.removeAllViews();
                    if(result==null){page.add(page.body,page.text("Model status unavailable",19,DesignSystem.WARNING,true));page.gap(8);page.add(page.body,page.text(reason,13,DesignSystem.MUTED,false));return;}
                    render(page,result);
                });
            });}catch(java.util.concurrent.RejectedExecutionException stopped){running[0]=false;page.body.removeAllViews();page.add(page.body,page.text("Model status unavailable",16,DesignSystem.WARNING,true));}
        };
        page.topAction("Refresh",refresh);page.show();refresh.run();
    }
    private static void render(OwnerWorkspace page,JSONObject data){
        boolean runtime=data.optBoolean("native_library_loaded"),loaded=data.optBoolean("model_loaded"),verified=data.optBoolean("model_sha_verified");
        boolean bundled=data.optBoolean("model_bundled_in_apk"),file=data.optBoolean("model_private_file_present");
        boolean present=bundled||file;JSONArray tiers=data.optJSONArray("signed_memory_tiers");
        if(tiers!=null)for(int i=0;i<tiers.length();i++){JSONObject tier=tiers.optJSONObject(i);if(tier!=null)present|=tier.optBoolean("pack_present");}
        boolean active=data.optBoolean("inference_active");
        String state=active?"Generating":loaded&&verified?"Loaded":!runtime?"Runtime unavailable":present?"Installed · not loaded":"Model files missing";
        LinearLayout hero=DesignSystem.card(page.owner);
        page.add(hero,page.text(state,24,loaded&&verified?DesignSystem.TEAL:runtime&&present?DesignSystem.TEXT:DesignSystem.WARNING,true));
        TextView name=page.text(data.optString("model_name","Model unavailable"),15,DesignSystem.TEXT,true);name.setPadding(0,page.dp(12),0,0);page.add(hero,name);
        TextView detail=page.text(loaded&&verified?"Resident model verified for this session":present?"Model pack detected; verification/loading occurs when needed":"No usable local pack was detected",13,DesignSystem.MUTED,false);detail.setPadding(0,page.dp(6),0,0);page.add(hero,detail);page.add(page.body,hero);
        page.heading("Current configuration");
        value(page,"Reasoning effort",data.optString("reasoning_effort","Unavailable"));
        value(page,"Configured context",data.has("model_context_tokens")?data.optInt("model_context_tokens")+" tokens":"Unavailable");
        value(page,"Configured compute",data.optString("configured_backend","Unavailable"));
        value(page,"Local runtime",runtime?"Available":"Unavailable");
        value(page,"Model files",bundled?"Bundled in app":file?"Private model file detected":present?"Signed pack detected":"Unavailable");
        String failure=data.optString("last_failure_code","");
        if(!failure.isBlank()){page.heading("Last failure");page.add(page.body,page.text(failure.replace('_',' '),14,DesignSystem.WARNING,false));}
        JSONObject last=data.optJSONObject("last_completed_generation");
        page.heading("Last completed response");
        if(last==null)page.add(page.body,page.text("No completed response recorded in this process.",13,DesignSystem.MUTED,false));
        else{
            value(page,"Engine",last.optString("engine","Unavailable"));
            if(last.has("request_total_ms"))value(page,"Elapsed time",last.optLong("request_total_ms")+" ms");
            if(last.has("answer_complete"))value(page,"Response",last.optBoolean("answer_complete")?"Completed":"Incomplete");
        }
        page.gap(12);
        LinearLayout technical=DesignSystem.vertical(page.owner);technical.setVisibility(View.GONE);
        TextView toggle=page.action("Technical details",()->technical.setVisibility(technical.getVisibility()==View.VISIBLE?View.GONE:View.VISIBLE));page.add(page.body,toggle);
        page.add(technical,page.text("Source: "+data.optString("model_source","Unavailable")+"\nVerified resident weights: "+(verified?"Yes":"No")+
            "\nMaximum input: "+data.optInt("max_input_chars")+" characters\nConfigured precision: "+data.optString("weight_precision","Unavailable"),12,DesignSystem.MUTED,false));page.add(page.body,technical);
    }
    private static void value(OwnerWorkspace page,String title,String value){
        LinearLayout row=DesignSystem.horizontal(page.owner);row.setMinimumHeight(page.dp(48));row.setPadding(page.dp(4),page.dp(8),page.dp(4),page.dp(8));
        row.addView(page.text(title,14,DesignSystem.MUTED,false),new LinearLayout.LayoutParams(0,-2,1));
        TextView detail=page.text(value,14,DesignSystem.TEXT,true);detail.setGravity(android.view.Gravity.END);detail.setTextIsSelectable(true);
        row.addView(detail,new LinearLayout.LayoutParams(0,-2,1));page.add(page.body,row);
    }
}
