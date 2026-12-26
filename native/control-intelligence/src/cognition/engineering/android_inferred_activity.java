package __GENERATED_PACKAGE__;

import android.app.Activity;
import android.os.Bundle;
import android.graphics.Color;
import android.view.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Actual Android lifecycle/navigation shell for the generated source-owned
 * mechanism. Distinct inferred routes own different original input ports,
 * review, output presentations and (when present) durable state. */
public final class MainActivity extends Activity {
    private AppModel model;private AppStore store;private TypedEditors widgets;private ResultPresentation presentation;
    private LinearLayout shell,body;private TextView status;private JSONObject plan,current;
    private Map<String,Object> lastResult;private final Map<String,TypedEditors.Editor> editors=new LinkedHashMap<>();
    private final List<JSONObject> routes=new ArrayList<>();private String routeId;private boolean busy;
    private android.os.Handler jobHandler;private String shownJob="";private final Runnable jobPoll=()->pollSourceJob();
    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);try{
            model=new AppModel(this);store=new AppStore(this,model);plan=model.plan;widgets=new TypedEditors(this,plan.getJSONObject("theme"));presentation=new ResultPresentation(this,widgets,plan);
            getWindow().setStatusBarColor(widgets.accent);current=store.snapshot();lastResult=store.lastResult(current);
            Map<String,Object> draft=new LinkedHashMap<>();if(saved!=null&&saved.getString("draft")!=null){Object d=AppModel.fromJson(new JSONObject(saved.getString("draft")));if(d instanceof Map<?,?> m)for(var e:m.entrySet())draft.put(String.valueOf(e.getKey()),e.getValue());}
            JSONArray declared=plan.getJSONArray("routes");for(int i=0;i<declared.length();i++){JSONObject r=declared.getJSONObject(i);routes.add(r);if("input".equals(r.getString("kind"))||"initial-state".equals(r.getString("kind"))){JSONArray fields=r.getJSONArray("fields");for(int j=0;j<fields.length();j++){String k=fields.getString(j);if(!editors.containsKey(k))editors.put(k,widgets.make(AppModel.human(k),plan.getJSONObject("editableInputInterface").getJSONObject("fields").getJSONObject(k),draft.get(k),"/"+k));}}}
            routeId=saved==null?firstRoute():saved.getString("route",firstRoute());render();
        }catch(Exception e){failure(e);}
    }
    @Override public void onResume(){super.onResume();if(model!=null&&SourceJobs.supported(model)){if(jobHandler==null)jobHandler=new android.os.Handler(getMainLooper());jobHandler.post(jobPoll);}if(store!=null&&!busy){try{JSONObject snapshot=store.snapshot();if(snapshot.optLong("revision")!=current.optLong("revision")){current=snapshot;lastResult=store.lastResult(current);if(routeId==null||!available(route(routeId)))routeId=firstRoute();render();}}catch(Exception e){if(status!=null)status.setText("State unavailable: "+e.getMessage());}}}
    @Override public void onPause(){super.onPause();if(jobHandler!=null)jobHandler.removeCallbacks(jobPoll);}
    @SuppressWarnings("unchecked") private void pollSourceJob(){
        if(isDestroyed()||model==null||!SourceJobs.supported(model))return;
        try{JSONObject job=SourceJobs.snapshot(this);String id=job.optString("jobId"),state=job.optString("state");
            if(!id.isEmpty()){
                if("completed".equals(state)&&!id.equals(shownJob)){shownJob=id;busy=false;current=store.snapshot();lastResult=(Map<String,Object>)AppModel.fromJson(job.get("result"));routeId="results";render();status.setText("Reviewed source request completed");}
                else if("failed".equals(state)||"cancelled".equals(state)){if(busy){busy=false;render();}if(status!=null)status.setText(state.equals("failed")?"Source request not saved: "+job.optString("error"):"Source request cancelled");}
                else if(!"completed".equals(state)){if(!busy){busy=true;render();}if(status!=null)status.setText("Source request: "+AppModel.human(state));}
            }
        }catch(Exception e){if(status!=null)status.setText("Job state unavailable: "+e.getMessage());}
        if(jobHandler!=null)jobHandler.postDelayed(jobPoll,1200);
    }
    private JSONObject route(String id){for(JSONObject r:routes)if(r.optString("id").equals(id))return r;return new JSONObject();}
    private boolean available(JSONObject r){
        String kind=r.optString("kind");if("initial-state".equals(kind))return !store.initialized(current);
        if("output".equals(kind))return lastResult!=null;
        if("durable-state".equals(kind))return model.stateField!=null&&store.initialized(current);
        return "input".equals(kind)||"review".equals(kind);
    }
    private String firstRoute(){for(JSONObject r:routes)if(available(r))return r.optString("id");return "results";}
    private List<JSONObject> accessible(){List<JSONObject> list=new ArrayList<>();for(JSONObject r:routes)if(available(r))list.add(r);return list;}
    private String previousInput(){
        List<JSONObject> list=accessible();String prev=null;for(JSONObject r:list){if(r.optString("id").equals(routeId))return prev;prev=r.optString("id");}return prev;
    }
    private String nextInput(){
        boolean found=false;for(JSONObject r:accessible()){if(r.optString("id").equals(routeId)){found=true;continue;}if(found&&("initial-state".equals(r.optString("kind"))||"input".equals(r.optString("kind"))||"review".equals(r.optString("kind"))))return r.optString("id");}
        return null;
    }
    private void show(String id){if(!busy&&available(route(id))){routeId=id;render();}}
    private void attach(View v){if(v.getParent() instanceof ViewGroup p)p.removeView(v);body.addView(v);}
    private void render(){
        try{
            JSONObject r=route(routeId);if(!available(r)){routeId=firstRoute();r=route(routeId);}
            JSONObject theme=plan.getJSONObject("theme");shell=widgets.column();shell.setBackgroundColor(TypedEditors.color(theme,"background",Color.WHITE));shell.setPadding(widgets.dp(18),widgets.dp(12),widgets.dp(18),widgets.dp(10));
            TextView branding=widgets.text(plan.getString("title"),24,widgets.fg);branding.setTypeface(null,android.graphics.Typeface.BOLD);shell.addView(branding);branding.setContentDescription("Application title");
            TextView heading=widgets.text(r.getString("title"),21,widgets.fg);heading.setPadding(0,widgets.dp(6),0,widgets.dp(5));heading.setContentDescription("Current screen: "+r.getString("title"));shell.addView(heading);
            HorizontalScrollView navigation=new HorizontalScrollView(this);LinearLayout tab=new LinearLayout(this);tab.setOrientation(LinearLayout.HORIZONTAL);
            for(JSONObject rr:accessible()){String id=rr.optString("id"),label=rr.optString("title");Button item=widgets.button(label,()->show(id));item.setEnabled(!busy&&!id.equals(routeId));item.setContentDescription("Navigate to "+label);tab.addView(item);}navigation.addView(tab);shell.addView(navigation);
            status=widgets.text(busy?"Processing…":"",15,widgets.muted);status.setPadding(0,widgets.dp(5),0,widgets.dp(5));status.setContentDescription("Application status");shell.addView(status);
            ScrollView scroll=new ScrollView(this);body=widgets.column();scroll.addView(body);shell.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
            String kind=r.getString("kind");JSONArray fields=r.getJSONArray("fields");
            if("input".equals(kind)||"initial-state".equals(kind)){for(int i=0;i<fields.length();i++){TypedEditors.Editor e=editors.get(fields.getString(i));if(e!=null)attach(e.view());}
                if(SourceJobs.supported(model)){JSONObject network=plan.getJSONObject("sourceBoundEffectArchitecture").getJSONObject("network");body.addView(widgets.text("Read-only source: "+network.getString("approvedOrigin")+" • "+network.getString("originalPathTemplate"),14,widgets.muted));}}
            else if("review".equals(kind)){for(int i=0;i<fields.length();i++){String k=fields.getString(i);TypedEditors.Editor editor=editors.get(k);if(editor!=null)body.addView(presentation.value(AppModel.human(k),editor.draft(),"/"+k));}}
            else if("output".equals(kind)&&lastResult!=null){for(int i=0;i<fields.length();i++){String k=fields.getString(i);body.addView(presentation.value(AppModel.human(k),lastResult.get(k),"/"+k));}}
            else if("durable-state".equals(kind)&&store.initialized(current)){body.addView(presentation.value(AppModel.human(model.stateField),store.currentState(current),"/"+model.stateField));body.addView(widgets.text("Saved revision "+current.optLong("revision"),13,widgets.muted));}
            LinearLayout footer=widgets.column();
            if("output".equals(kind)||"durable-state".equals(kind)){Button change=widgets.button("New input",()->show(firstRoute()));change.setEnabled(!busy);footer.addView(change);}
            else{String prev=previousInput(),next=nextInput();if(prev!=null){Button back=widgets.button("Previous",()->show(prev));back.setEnabled(!busy);footer.addView(back);}
                Button primary=widgets.button(next!=null?"Continue":plan.getString("primaryAction"),()->{if(next!=null)show(next);else submit();});primary.setEnabled(!busy);primary.setBackgroundTintList(android.content.res.ColorStateList.valueOf(widgets.accent));primary.setTextColor(Color.WHITE);footer.addView(primary);}
            if(SourceJobs.supported(model)&&busy){Button cancel=widgets.button("Cancel source request",()->{try{SourceJobs.cancel(this);busy=false;render();status.setText("Source request cancelled");}catch(Exception e){status.setText(e.getMessage());}});footer.addView(cancel);}
            shell.addView(footer);setContentView(shell);
        }catch(Exception e){failure(e);}
    }
    private void submit(){
        if(busy)return;Map<String,Object> input=new LinkedHashMap<>();try{for(var x:editors.entrySet()){if(x.getKey().equals(model.stateField)&&store.initialized(current))continue;input.put(x.getKey(),x.getValue().value());}}
        catch(Exception e){status.setText(e.getMessage());return;}
        if(SourceJobs.supported(model)){try{JSONObject n=plan.getJSONObject("sourceBoundEffectArchitecture").getJSONObject("network");new android.app.AlertDialog.Builder(this).setTitle("Run this reviewed source request?").setMessage("GET "+n.getString("originalServiceBaseUrl")+n.getString("originalPathTemplate")+"\nOnly the source-declared parameters will be sent. The result is checked before any private state change.").setNegativeButton("Cancel",null).setPositiveButton("Allow this read",(d,w)->{try{SourceJobs.enqueue(this,model,input,current.optLong("revision"));busy=true;render();status.setText("Source request queued");}catch(Exception e){status.setText(e.getMessage());}}).show();}catch(Exception e){status.setText(e.getMessage());}return;}
        busy=true;render();
        AppStore.EXECUTOR.execute(()->{try{Map<String,Object> output=store.evaluate(input);JSONObject persisted=store.snapshot();
            runOnUiThread(()->{if(isDestroyed()||isFinishing())return;busy=false;current=persisted;lastResult=output;routeId="results";render();status.setText("Completed");});
        }catch(Exception e){runOnUiThread(()->{if(isDestroyed()||isFinishing())return;busy=false;render();status.setText("Not saved: "+e.getMessage());});}});
    }
    @Override public void onSaveInstanceState(Bundle out){super.onSaveInstanceState(out);try{Map<String,Object> draft=new LinkedHashMap<>();for(var x:editors.entrySet())draft.put(x.getKey(),x.getValue().draft());out.putString("draft",String.valueOf(AppModel.toJson(draft)));out.putString("route",routeId);}catch(Exception e){out.putString("route",routeId);}}
    @Override public void onBackPressed(){String prev=previousInput();if(!busy&&prev!=null)show(prev);else super.onBackPressed();}
    private void failure(Exception e){TextView text=new TextView(this);text.setText("The original application interface could not be opened: "+e.getMessage());text.setPadding(30,40,30,30);setContentView(text);}
}
