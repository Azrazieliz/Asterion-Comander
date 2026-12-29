package __GENERATED_PACKAGE__;

import android.app.*;
import android.os.*;
import android.view.*;
import android.widget.*;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

/** Native Android route coordinator. Generated route components express
 * the actual source-derived workflow graph and data bindings. */
public final class MainActivity extends Activity {
    AppModel model; StateStore store; StateEditors editors; LinearLayout body; TextView heading, status;
    final ExecutorService worker=Executors.newSingleThreadExecutor();
    final Map<String,JSONObject> views=new LinkedHashMap<>();
    final Map<String,Selection> selections=new HashMap<>();
    Map<String,Object> state; List<Map<String,Object>> jobs=List.of(); String statePin,route="overview"; String prefillPin;
    Map<String,Object> prefills=AppModel.map(); String prefillRoute;
    Object lastResult; boolean busy,destroyed,async; int page;
    record Selection(String pin,Object value){}
    interface Operation{void run()throws Exception;}
    static abstract class RouteComponent{
        abstract String id();
        abstract void render(MainActivity host,JSONObject route)throws Exception;
    }
    Handler main=new Handler(Looper.getMainLooper());
    final Runnable refreshJobs=new Runnable(){public void run(){if(destroyed)return;if(async&&!busy)load(false);main.postDelayed(this,2500L);}};
    @Override public void onCreate(Bundle b){super.onCreate(b);
        try{
            model=new AppModel(this);store=new StateStore(this,model);editors=new StateEditors(this);async=model.interfacePlan.getBoolean("asyncCommands");
            JSONArray list=model.interaction.getJSONArray("actualSpecificNestedRoutes");for(int i=0;i<list.length();i++){JSONObject v=list.getJSONObject(i);views.put(v.getString("id"),v);}
            if(b!=null)route=b.getString("originalRoute",model.interaction.getString("initialRoute"));
            else route=model.interaction.getString("initialRoute");if(!views.containsKey(route))route="overview";
            if(async)SourceJobService.prepare(this);
            LinearLayout root=editors.column();root.setPadding(editors.dp(16),editors.dp(18),editors.dp(16),editors.dp(8));
            heading=new TextView(this);heading.setTextSize(25);heading.setTypeface(null,android.graphics.Typeface.BOLD);root.addView(heading);
            LinearLayout nav=new LinearLayout(this);nav.addView(editors.button("Overview",()->navigate("overview")));nav.addView(editors.button("History",()->navigate("history")));nav.addView(editors.button("Refresh",()->load(true)));root.addView(nav);
            status=new TextView(this);status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);root.addView(status);
            ScrollView scroll=new ScrollView(this);body=editors.column();scroll.addView(body);root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);load(true);main.postDelayed(refreshJobs,2500L);
        }catch(Exception e){TextView error=new TextView(this);error.setText(message(e));setContentView(error);}
    }
    @Override protected void onSaveInstanceState(Bundle out){super.onSaveInstanceState(out);out.putString("originalRoute",route);}
    @Override protected void onDestroy(){destroyed=true;main.removeCallbacks(refreshJobs);worker.shutdown();super.onDestroy();}
    @Override public void onBackPressed(){JSONObject v=views.get(route);String parent=v==null?"overview":v.optString("parent","overview");if("overview".equals(route))super.onBackPressed();else navigate(views.containsKey(parent)?parent:"overview");}
    String message(Exception e){return e.getMessage()==null?"Original source outcome could not be established":e.getMessage();}
    void submitWork(Operation work){if(busy)return;busy=true;worker.submit(()->{try{work.run();}catch(Exception e){main.post(()->{if(!destroyed){busy=false;status.setText(message(e));}});}});}
    void load(boolean redraw){if(busy||destroyed)return;submitWork(()->{
        Map<String,Object> current=store.snapshot();List<Map<String,Object>> queued=async?store.jobs():List.of();String pin=current==null?null:AppModel.pin(current);
        main.post(()->{if(destroyed)return;boolean changed=!Objects.equals(statePin,pin);boolean jobsChanged=!Objects.equals(jobs,queued);state=current;jobs=queued;statePin=pin;busy=false;
            if(changed){selections.clear();if(prefillPin!=null&&!Objects.equals(prefillPin,pin)){prefillPin=null;prefillRoute=null;prefills=AppModel.map();}}
            if(redraw||changed||jobsChanged)status.setText(current==null?"Initial state required":"Committed revision "+AppModel.revision(current));
            // Polling must not wipe a form being actively edited. If its
            // original state changed, submission still uses frozen revision.
            if(redraw||changed&&!isCommand()||jobsChanged&&route.equals("history"))render();
        });
    });}
    boolean isCommand(){JSONObject v=views.get(route);return v!=null&&"command".equals(v.optString("kind"));}
    void navigate(String id){if(!views.containsKey(id)){status.setText("Original route unavailable");return;}if(!Objects.equals(id,route)){page=0;lastResult=null;}route=id;render();}
    void render(){if(body==null)return;body.removeAllViews();try{
        if(state==null){heading.setText(model.interaction.getString("actualOriginalApplicationTitle"));initial();return;}
        JSONObject view=views.get(route);if(view==null){route="overview";view=views.get(route);}
        if("selected-record".equals(view.optJSONObject("dataBinding")==null?"":view.getJSONObject("dataBinding").optString("scope"))&&!selections.containsKey(view.getJSONObject("dataBinding").getString("collectionRoute"))){note("The exact selected record is no longer available. Open its collection again.");link(view.optString("parent","overview"));heading.setText(view.getString("title"));return;}
        heading.setText(view.getString("title"));RouteComponent component=GeneratedRoutes.find(route);if(component==null)throw new IllegalStateException("Original route component unavailable");component.render(this,view);
    }catch(Exception e){note(message(e));}}
    void note(String text){TextView v=new TextView(this);v.setText(text);v.setTextSize(16);v.setPadding(0,editors.dp(7),0,editors.dp(7));body.addView(v);}
    void button(String text,Runnable run){body.addView(editors.button(text,run));}
    void link(String id){if(views.containsKey(id))button(views.get(id).optString("title",id),()->navigate(id));}
    void links(JSONArray rows){if(rows==null)return;Set<String> seen=new LinkedHashSet<>();for(int i=0;i<rows.length();i++){String r=rows.optString(i,"");if(!r.isEmpty()&&seen.add(r))link(r);}}
    void related(JSONObject view){JSONArray rows=view.optJSONArray("relatedCommands");if(rows==null)return;for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row!=null)link(row.optString("route"));}}
    Object projection(JSONObject view){JSONObject binding=view.optJSONObject("dataBinding");if(binding==null)return AppModel.MISSING;String scope=binding.optString("scope");Object base=scope.equals("envelope")?state:scope.equals("state")?state.get("data"):selections.containsKey(binding.optString("collectionRoute"))?selections.get(binding.optString("collectionRoute")).value():AppModel.MISSING;return AppModel.get(base,binding.optString("path"));}
    String summarize(Object x)throws Exception{if(x==AppModel.MISSING)return "Not present";if(x==null)return "None";if(x instanceof Map<?,?> m)return m.size()+" fields";if(x instanceof List<?> a)return a.size()+" items";return x instanceof String s?s:AppModel.encode(x);}
    void summary(Object x)throws Exception{if(x instanceof Map<?,?> m){for(var e:m.entrySet())note(AppModel.human((String)e.getKey())+": "+summarize(e.getValue()));}else note(summarize(x));}
    void initial()throws Exception{note("Supply the original initial state. No initial values are assumed.");StateEditors.Editor e=editors.make("Initial state",model.stateShape,AppModel.MISSING);body.addView(e.view());button("Initialize",()->{try{Object initial=e.value();submitWork(()->{store.initialize(initial);main.post(()->{if(!destroyed){busy=false;load(true);}});});}catch(Exception error){status.setText(message(error));}});}
    void overview(JSONObject v)throws Exception{JSONArray tasks=v.optJSONArray("primaryTaskWorkflowRoutes");if(tasks!=null&&tasks.length()>0){note("Workflows");links(tasks);}note("Current source-backed state");JSONArray slots=v.optJSONArray("stateViews");if(slots!=null)for(int i=0;i<slots.length();i++){JSONObject slot=views.get(slots.getString(i));if(slot!=null){note(slot.getString("title")+": "+summarize(projection(slot)));link(slot.getString("id"));}}links(v.optJSONArray("children"));}
    void workflowGroup(JSONObject v)throws Exception{JSONArray children=v.optJSONArray("children");if(children!=null)for(int i=0;i<children.length();i++){String child=children.getString(i);JSONObject target=views.get(child);if(target!=null&&target.has("dataBinding"))note(target.getString("title")+": "+summarize(projection(target)));link(child);}JSONArray related=v.optJSONArray("commandRoutes");Set<String> existing=new HashSet<>();if(children!=null)for(int i=0;i<children.length();i++)existing.add(children.getString(i));if(related!=null)for(int i=0;i<related.length();i++)if(!existing.contains(related.getString(i)))link(related.getString(i));}
    void taskFlow(JSONObject v)throws Exception{
        note("Follow the original source dependencies. Every action is individually reviewed and submitted; an earlier receipt does not prove the whole objective is complete.");
        List<?> receipts=AppModel.array(state.get("receipts"));Map<String,Object> latest=receipts.isEmpty()?null:AppModel.record(receipts.get(receipts.size()-1));
        JSONArray stages=v.getJSONArray("actualOriginalOperationDependencyStages");JSONArray transitions=v.getJSONArray("actualOriginalSuggestedTransitions");
        for(int i=0;i<stages.length();i++){JSONObject stage=stages.getJSONObject(i);TextView title=new TextView(this);title.setText("Step group "+(i+1));title.setTypeface(null,android.graphics.Typeface.BOLD);title.setTextSize(20);title.setPadding(0,editors.dp(16),0,editors.dp(6));body.addView(title);
            JSONArray groups=stage.getJSONArray("actualIndependentAlternativeGroups");
            for(int j=0;j<groups.length();j++){JSONObject group=groups.getJSONObject(j);note(group.getString("title"));if(group.optBoolean("actualMutuallyDependentAlternativeStage"))note("Related operations can revisit one another; no mandatory order inferred.");
                JSONArray ops=group.getJSONArray("actualOperationSourceRoles");for(int k=0;k<ops.length();k++){JSONObject op=ops.getJSONObject(k);String id=op.getString("route"),name=op.getString("originalCommand");long count=receipts.stream().filter(r->name.equals(AppModel.record(r).get("operation"))).count();
                    note(count==0?"No committed receipt yet":count+" committed receipt"+(count==1?"":"s"));button("Review "+views.get(id).getString("title"),()->navigate(id));
                    if(latest==null||AppModel.revision(latest)!=AppModel.revision(state))continue;
                    for(int e=0;e<transitions.length();e++){JSONObject edge=transitions.getJSONObject(e);JSONObject from=views.get(edge.getString("from"));if(from==null||!id.equals(edge.getString("to"))||!Objects.equals(from.optString("actualOriginalCommand"),latest.get("operation")))continue;
                        JSONArray transfers=edge.optJSONArray("actualResultToArgumentReviewBindings");if(transfers==null||transfers.length()==0)continue;Map<String,Object> values=AppModel.map();boolean valid=true;
                        for(int t=0;t<transfers.length();t++){JSONObject binding=transfers.getJSONObject(t);Object value=AppModel.get(latest.get("result"),binding.getString("sourceFieldPath"));if(value==AppModel.MISSING||!AppModel.matches(binding.getJSONObject("actualOriginalTargetArgumentShape"),value)){valid=false;break;}AppModel.put(values,binding.getString("targetArgumentPath"),value);}
                        if(valid&&!values.isEmpty()){String pin=statePin;button("Review with latest "+from.getString("title")+" result",()->{if(!Objects.equals(pin,statePin)){status.setText("Original result revision expired");return;}prefillRoute=id;prefills=values;prefillPin=pin;navigate(id);});}
                    }
                }
            }
        }
        link(v.getString("parent"));
    }
    void roleWorkspace(JSONObject v){note("Original audience workflow");links(v.optJSONArray("stateViews"));links(v.optJSONArray("commandRoutes"));}
    void recordDetail(JSONObject v)throws Exception{Object data=projection(v);summary(data);links(v.optJSONArray("children"));related(v);String parent=v.optString("parent");JSONObject collection=views.get(parent);if(collection!=null&&data!=AppModel.MISSING&&selections.containsKey(parent))prefill(collection,data);}
    void valueInspection(JSONObject v)throws Exception{summary(projection(v));links(v.optJSONArray("children"));related(v);}
    void collection(JSONObject v)throws Exception{
        Object value=projection(v);if(!(value instanceof List<?> rows)){note(summarize(value));return;}int pages=Math.max(1,(rows.size()+19)/20);page=Math.max(0,Math.min(page,pages-1));note(rows.size()+" items · "+(page+1)+"/"+pages);
        String id=v.getString("id"),detail=v.getString("rowDetailRoute"),pin=statePin;
        for(int i=page*20;i<Math.min(rows.size(),(page+1)*20);i++){Object row=rows.get(i);StringBuilder label=new StringBuilder("Item "+(i+1));JSONArray columns=v.optJSONArray("recordColumns");if(columns!=null)for(int j=0;j<columns.length();j++){JSONObject c=columns.getJSONObject(j);Object x=AppModel.get(row,c.getString("path"));if(x!=AppModel.MISSING)label.append("\n").append(c.getString("title")).append(": ").append(summarize(x));}else label.append(": ").append(summarize(row));
            button(label.toString(),()->{if(!Objects.equals(pin,statePin)){status.setText("Original record selection expired");return;}selections.put(id,new Selection(pin,row));navigate(detail);});}
        if(page>0)button("Previous items",()->{page--;render();});if(page+1<pages)button("Next items",()->{page++;render();});related(v);
    }
    void prefill(JSONObject collection,Object row)throws Exception{
        JSONArray offerings=collection.optJSONArray("prefillAffordances");if(offerings==null)return;for(int i=0;i<offerings.length();i++){JSONObject offer=offerings.getJSONObject(i);String target=offer.getString("commandRoute");Map<String,Object> values=AppModel.map();JSONArray bindings=offer.getJSONArray("actualSelectedRowArgumentProjections");for(int j=0;j<bindings.length();j++){JSONObject binding=bindings.getJSONObject(j);Object x=AppModel.get(row,binding.getString("sourceFieldPath"));if(x!=AppModel.MISSING)AppModel.put(values,binding.getString("targetArgumentPath"),x);}
            String pin=statePin;button("Review "+views.get(target).getString("title")+" with selected record",()->{if(!Objects.equals(pin,statePin)){status.setText("Original record selection expired");return;}prefillRoute=target;prefills=values;prefillPin=pin;navigate(target);});}
    }
    void command(JSONObject v)throws Exception{
        String name=v.getString("actualOriginalCommand"),id=v.getString("id");long revision=AppModel.revision(state);String selected=Objects.equals(prefillRoute,id)?prefillPin:null;
        JSONArray bindings=v.optJSONArray("stateContextBindings");if(bindings!=null)for(int i=0;i<bindings.length();i++){JSONObject d=bindings.getJSONObject(i);note((d.optBoolean("write")?"Updates ":"Reads ")+AppModel.human(d.getString("sourceStateSlot"))+": "+summarize(AppModel.get(state.get("data"),d.getString("sourceProjection"))));}
        if(selected!=null)note("Review proposed original record or prior result values before submitting. State must still match the selected revision.");
        StateEditors.Editor args=editors.make("Original command inputs",model.ops.getJSONObject(name),Objects.equals(prefillRoute,id)?prefills:AppModel.MISSING);body.addView(args.view());
        button(v.getString("title"),()->{try{Object payload=args.value();Map<String,Object> cmd=AppModel.map("id",UUID.randomUUID().toString(),"operation",name,"expectedRevision",revision,"arguments",payload);execute(cmd,selected,false);}catch(Exception e){status.setText(message(e));}});
        if(async)button("Queue "+v.getString("title"),()->{try{Object payload=args.value();Map<String,Object> cmd=AppModel.map("id",UUID.randomUUID().toString(),"operation",name,"expectedRevision",revision,"arguments",payload);execute(cmd,selected,true);}catch(Exception e){status.setText(message(e));}});
        if(lastResult!=null){note("Original transition result");summary(lastResult);}links(v.optJSONArray("nextOperationRoutes"));
    }
    void execute(Map<String,Object> cmd,String selected,boolean queue){
        submitWork(()->{
            if(queue){long seq=store.enqueue(cmd,selected);String scheduling=null;try{SourceJobService.wake(this);}catch(Exception e){scheduling=message(e);}final String error=scheduling;main.post(()->{if(!destroyed){busy=false;status.setText(error==null?"Original queued command "+seq:error);navigate("history");load(true);}});return;}
            Map<String,Object> reply=store.execute(cmd,selected);Map<String,Object> updated=AppModel.record(reply.get("state"));String pin=AppModel.pin(updated);
            main.post(()->{if(destroyed)return;busy=false;if(!Objects.equals(statePin,pin))selections.clear();state=updated;statePin=pin;prefillRoute=null;prefillPin=null;prefills=AppModel.map();lastResult=reply;status.setText("Original outcome: "+reply.get("status"));render();});
        });
    }
    void history(JSONObject v)throws Exception{
        if(async){note("Background jobs");for(Map<String,Object> job:jobs){note(job.get("seq")+" · "+job.get("status")+" · "+AppModel.record(job.get("command")).get("operation"));if(job.get("error")!=null)note(String.valueOf(job.get("error")));if("failed".equals(job.get("status")))button("Retry original queued command",()->new AlertDialog.Builder(this).setTitle("Retry exact original queued command?").setMessage("The failed command blocks later queued commands until reviewed. Retry preserves its original identity and revision.").setNegativeButton("Cancel",null).setPositiveButton("Retry",(d,w)->submitWork(()->{store.retry(((Number)job.get("seq")).longValue());SourceJobService.wake(this);main.post(()->{if(!destroyed){busy=false;load(true);}});})).show());if(job.get("result")!=null)summary(job.get("result"));}}
        List<?> receipts=AppModel.array(state.get("receipts"));int pages=Math.max(1,(receipts.size()+19)/20);page=Math.max(0,Math.min(page,pages-1));note("Committed commands · "+receipts.size());
        for(int j=page*20;j<Math.min(receipts.size(),(page+1)*20);j++){Map<String,Object> receipt=AppModel.record(receipts.get(receipts.size()-1-j));note("Revision "+receipt.get("revision")+" · "+receipt.get("operation"));summary(receipt.get("result"));
            button("Review exact receipt replay",()->new AlertDialog.Builder(this).setTitle("Replay original command receipt?").setMessage("Uses the identical original command ID, revision, and arguments. Does not create a new command.").setNegativeButton("Cancel",null).setPositiveButton("Replay",(d,w)->execute(AppModel.map("id",receipt.get("id"),"operation",receipt.get("operation"),"expectedRevision",receipt.get("expectedRevision"),"arguments",receipt.get("arguments")),null,false)).show());}
        if(page>0)button("Previous receipts",()->{page--;render();});if(page+1<pages)button("Next receipts",()->{page++;render();});if(lastResult!=null){note("Original replay outcome");summary(lastResult);}
    }
}
