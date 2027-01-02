package com.asterion.control;

import android.app.Activity;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.util.concurrent.Executor;

/** Show a fresh, read-only inspection of the native engine used by Chat. */
final class ModelStatusWorkspace {
    private ModelStatusWorkspace(){}
    static void show(Activity owner,Executor executor){
        OwnerWorkspace page=new OwnerWorkspace(owner,"Native runtime");
        final boolean[] running={false};
        Runnable refresh=()->{
            if(running[0]||owner.isDestroyed()||!page.dialog.isShowing())return;
            running[0]=true;page.body.removeAllViews();
            page.add(page.body,page.text("Checking the local kernel…",15,DesignSystem.MUTED,false));
            try{executor.execute(()->{
                NativeControlKernel.Inspection state=null;String error="";
                try{state=NativeControlKernel.inspect();}
                catch(Exception|LinkageError failure){
                    error=switch(String.valueOf(failure.getMessage())){
                        case "native_runtime_unavailable"->"The native library could not be loaded.";
                        case "incompatible_native_report"->"Chat and the installed library use incompatible interfaces.";
                        case "inconsistent_native_revisions"->"The two runtime reports could not establish a shared WP09 revision.";
                        default->"The native inspection did not finish. Refresh to try again.";
                    };
                }
                final NativeControlKernel.Inspection result=state;final String reason=error;
                owner.runOnUiThread(()->{
                    running[0]=false;if(owner.isDestroyed()||!page.dialog.isShowing())return;
                    page.body.removeAllViews();
                    if(result==null){page.add(page.body,page.text("Native runtime check unavailable",19,DesignSystem.WARNING,true));page.gap(8);page.add(page.body,page.text(reason,13,DesignSystem.MUTED,false));return;}
                    render(page,result,executor);
                });
            });}catch(java.util.concurrent.RejectedExecutionException stopped){running[0]=false;page.body.removeAllViews();page.add(page.body,page.text("Native runtime check unavailable",16,DesignSystem.WARNING,true));}
        };
        page.topAction("Refresh",refresh);page.show();refresh.run();
    }
    private static String reported(Boolean value,String yes,String no){
        return value==null?"Unknown":value?yes:no;
    }
    private static String qualification(Boolean value){
        return reported(value,"Qualified","Unverified");
    }
    private static void render(OwnerWorkspace page,NativeControlKernel.Inspection data,Executor executor){
        LinearLayout hero=DesignSystem.card(page.owner);
        page.add(hero,page.text("Native kernel responded",22,DesignSystem.TEAL,true));
        TextView detail=page.text("The foundation and cognition checks returned the same WP09 revision.",
            14,DesignSystem.MUTED,false);
        detail.setPadding(0,page.dp(8),0,0);page.add(hero,detail);page.add(page.body,hero);
        page.heading("Current process");
        value(page,"Operating system",data.system()==null?"Unknown":data.system());
        value(page,"Architecture",data.architecture()==null?"Unknown":data.architecture());
        value(page,"External intelligence",reported(data.external(),"Enabled","None reported"));
        page.heading("Reported qualification");
        value(page,"General language",reported(data.language(),"Acquired","Unverified"));
        value(page,"Voice",reported(data.voice(),"Acquired","Unverified"));
        value(page,"Acceleration",qualification(data.acceleration()));
        value(page,"Target device",qualification(data.deviceQualified()));
        value(page,"General intelligence",qualification(data.intelligenceQualified()));
        page.add(page.body,page.text("This check reads runtime reports. It does not record audio or run a device benchmark.",
            13,DesignSystem.MUTED,false));
        page.heading("Build");
        value(page,"Control revision",data.revision()==null?"Unrecorded":data.revision());
        value(page,"WP09 revision",data.sharedRevision()==null?"Unrecorded":data.sharedRevision());
        value(page,"Source identity",reported(data.pinned(),"Pinned","Unpinned"));
        page.heading("Retained native language model");
        page.row("activity","Review current project's dialogue model","Exact eligible checkpoint and previous independently measured numerical evidence",()->reviewDialogueModel(page,executor));
    }
    private static void reviewDialogueModel(OwnerWorkspace page,Executor executor){
        AssistantConversation original=AssistantSession.INSTANCE.conversation;
        if(original==null||original.privateWindows()||BrowserResearchText.PROJECT.equals(original.project)){new android.app.AlertDialog.Builder(page.owner).setMessage("The current transient or private conversation does not expose retained model reviews.").setPositiveButton("Close",null).show();return;}
        String project=original.project,conversation=original.id;ControlCognitionRuntime runtime=ControlCognitionRuntime.existing();
        if(runtime==null){new android.app.AlertDialog.Builder(page.owner).setMessage("No current native Work runtime is available to inspect. Open Chat or Work and review again. No model was loaded.").setPositiveButton("Close",null).show();return;}
        try{executor.execute(()->{
            String result;try{org.json.JSONObject model=runtime.reviewOrdinaryDialogueModel(project,conversation);result=model.optBoolean("eligible")?ControlNativeModelReview.describe(model):"No currently eligible retained learned dialogue checkpoint in "+project+". This does not establish absence of other local language mechanisms or any previous research candidate.";}
            catch(Exception unavailable){result="The exact retained model or its source evidence could not be established. No model was loaded or assessed.";}
            String detail=result;page.owner.runOnUiThread(()->{
                if(page.owner.isDestroyed()||page.owner.isFinishing()||!page.dialog.isShowing()||AssistantSession.INSTANCE.conversation!=original||!project.equals(original.project)||!conversation.equals(original.id)||ControlCognitionRuntime.existing()!=runtime)return;
                TextView body=page.text(detail,14,DesignSystem.TEXT,false);body.setTextIsSelectable(true);body.setPadding(page.dp(18),page.dp(12),page.dp(18),page.dp(12));android.widget.ScrollView scroll=new android.widget.ScrollView(page.owner);scroll.addView(body);
                android.app.AlertDialog review=new android.app.AlertDialog.Builder(page.owner).setTitle("Current eligible learned model · "+project).setView(scroll).setPositiveButton("Close",null).create();review.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);review.show();
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){}
    }
    private static void value(OwnerWorkspace page,String title,String value){
        LinearLayout row=DesignSystem.horizontal(page.owner);row.setMinimumHeight(page.dp(48));row.setPadding(page.dp(4),page.dp(8),page.dp(4),page.dp(8));
        row.addView(page.text(title,14,DesignSystem.MUTED,false),new LinearLayout.LayoutParams(0,-2,1));
        TextView detail=page.text(value,14,DesignSystem.TEXT,true);detail.setGravity(android.view.Gravity.END);detail.setTextIsSelectable(true);
        row.addView(detail,new LinearLayout.LayoutParams(0,-2,1));page.add(page.body,row);
    }
}
