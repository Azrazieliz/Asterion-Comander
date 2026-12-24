package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.widget.EditText;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
/** Optional one owner-reviewed compound repository objective action. Native
 * plans distinct lanes from exact original clauses and selected immutable
 * repository snapshots. Existing encrypted Work scheduler executes them. */
final class ControlParallelObjectivePanel{
    private final Activity owner;private final Executor work;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    ControlParallelObjectivePanel(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.owner=owner;this.work=work;this.active=active;this.notice=notice;this.runtime=runtime;}
    void open(String project){work.execute(()->{try{JSONArray bundles=runtime.parallelReviewedObjectiveBundles(project);owner.runOnUiThread(()->{
        if(!active.getAsBoolean())return;if(bundles.length()==0){selectSources(project);return;}String[] labels=new String[bundles.length()+1];labels[0]="New compound objective";for(int i=0;i<bundles.length();i++){JSONObject row=bundles.optJSONObject(i);String original=row.optString("originalObjective");labels[i+1]=original.substring(0,Math.min(90,original.length()))+" · "+row.optInt("settledLaneCount")+"/"+row.optInt("laneCount")+" settled";}
        new AlertDialog.Builder(owner).setTitle("Native parallel Work").setItems(labels,(d,w)->{if(w==0)selectSources(project);else{JSONObject row=bundles.optJSONObject(w-1);if(row!=null)progress(project,row.optString("bundleDigest"));}}).setNegativeButton("Cancel",null).show();
    });}catch(Exception invalid){owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept("Retained Work bundles are unavailable.");});}});}
    private void selectSources(String project){work.execute(()->{try{JSONArray sources=runtime.reviewedRepositoryChoices(project);owner.runOnUiThread(()->{
        if(!active.getAsBoolean())return;if(sources.length()==0){notice.accept("Index and review the original repository sources first.");return;}
        String[] names=new String[sources.length()];boolean[] selected=new boolean[sources.length()];for(int i=0;i<names.length;i++){JSONObject source=sources.optJSONObject(i);names[i]=source.optString("name");}
        new AlertDialog.Builder(owner).setTitle("Select exact original source scopes for concurrent Work").setMultiChoiceItems(names,selected,(d,i,value)->selected[i]=value).setNegativeButton("Cancel",null).setPositiveButton("Describe one compound objective",(d,w)->{
            try{JSONArray choices=new JSONArray();for(int i=0;i<selected.length;i++)if(selected[i]){JSONObject source=sources.getJSONObject(i);choices.put(new JSONObject().put("taskId",source.getString("taskId")).put("snapshotDigest",source.getString("snapshotDigest")));}if(choices.length()==0){notice.accept("Choose the exact original repository scope(s).");return;}objective(project,choices);}catch(Exception failed){notice.accept("Selected source scope is unavailable.");}
        }).show();
    });}catch(Exception unavailable){owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept("Reviewed source snapshots are unavailable.");});}});}
    private void objective(String project,JSONArray choices){EditText input=new EditText(owner);input.setHint("Describe independent objectives and name the relevant reviewed repositories");
        new AlertDialog.Builder(owner).setTitle("Plan genuine parallel native Work").setMessage("Control derives source-scoped work lanes from the original objective. Distinct scopes may run concurrently under actual device resources; the same source scope remains protected from conflicting edits.").setView(input).setNegativeButton("Cancel",null).setPositiveButton("Prepare exact lane plan",(d,w)->{String original=input.getText().toString().trim();if(original.isEmpty())return;String root="owner-reviewed-parallel:"+UUID.randomUUID();plan(project,choices,original,root);}).show();}
    private void plan(String project,JSONArray choices,String original,String root){work.execute(()->{try{JSONObject plan=runtime.prepareParallelReviewedObjective(project,choices,original,root);
        owner.runOnUiThread(()->{if(!active.getAsBoolean())return;if(!"review-required".equals(plan.opt("state"))){notice.accept("Control did not establish independent, uniquely scoped original objectives. "+plan.optString("reason"));return;}
            try{JSONObject body=plan.getJSONObject("body");JSONArray lanes=body.getJSONArray("lanes");StringBuilder summary=new StringBuilder();for(int i=0;i<lanes.length();i++){JSONObject lane=lanes.getJSONObject(i);summary.append(lane.getString("id")).append(" · ").append(lane.getString("sourceCapabilityTitle")).append("\n").append(lane.getString("originalSubobjective")).append("\n").append(lane.getJSONObject("sourceScope").getString("name")).append("\n\n");}
            summary.append("Candidate source-independent work groups: ").append(body.getJSONArray("candidateFrontiers")).append(". Actual concurrency depends on live resource admission. No original file or publication authority.");
            new AlertDialog.Builder(owner).setTitle("Review exact scoped Work lanes").setMessage(summary.toString()).setNegativeButton("Cancel",null).setPositiveButton("Run these reviewed lanes",(d,w)->queue(project,choices,original,root,plan)).show();
            }catch(Exception invalid){notice.accept("Native reviewed Work plan changed.");}});
    }catch(Exception unavailable){owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept("Native compound objective planning is unavailable.");});}});}
    private void queue(String project,JSONArray choices,String original,String root,JSONObject plan){work.execute(()->{try{JSONObject receipt=runtime.submitParallelReviewedObjective(project,choices,original,root,plan);String digest=receipt.getString("bundleDigest");JSONObject progress=runtime.parallelReviewedObjectiveProgress(project,digest);
        owner.runOnUiThread(()->{if(!active.getAsBoolean())return;String text=receipt.optJSONArray("queued").length()+" exact Work lanes queued; "+receipt.optJSONArray("blocked").length()+" could not be admitted. Existing Work tracks progress and results. ";
            if(progress.optBoolean("actualSimultaneousWorkerActivityObserved"))text+="Simultaneous actual worker activity was observed.";
            new AlertDialog.Builder(owner).setTitle("Native Work bundle queued").setMessage(text).setNeutralButton("Actual lane progress",(d,w)->progress(project,digest)).setPositiveButton("Done",null).show();});
    }catch(Exception unavailable){owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept("The exact owner-reviewed compound Work scope changed before queueing.");});}});}
    private void progress(String project,String digest){work.execute(()->{try{JSONObject value=runtime.parallelReviewedObjectiveProgress(project,digest);JSONArray lanes=value.getJSONArray("lanes");StringBuilder text=new StringBuilder();for(int i=0;i<lanes.length();i++){JSONObject lane=lanes.getJSONObject(i);text.append(lane.optString("laneId")).append(" · ").append(lane.optString("capability")).append("\n").append(lane.optString("status")).append(" · ").append(lane.optLong("actualAttempts")).append(" actual attempts\n\n");}
        if(value.optBoolean("actualSimultaneousWorkerActivityObserved"))text.append("Actual overlapping worker activity observed. This is not a claim of independent intelligence qualification.");
        owner.runOnUiThread(()->{if(active.getAsBoolean())new AlertDialog.Builder(owner).setTitle("Actual native Work lane progress").setMessage(text.toString()).setNeutralButton("Refresh",(d,w)->progress(project,digest)).setPositiveButton("Done",null).show();});
    }catch(Exception unavailable){owner.runOnUiThread(()->{if(active.getAsBoolean())notice.accept("Exact Work lane progress is unavailable.");});}});}
}
