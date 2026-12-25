package com.asterion.control;
import android.app.Activity;
import android.app.AlertDialog;
import android.widget.EditText;
import android.widget.LinearLayout;
import org.json.JSONObject;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Contextual owner review of a bounded public research objective. Once
 * explicitly queued, the existing durable Work system owns the continuation. */
final class ControlPublicResearchPanel {
    private final Activity owner;private final Executor work;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private boolean busy;
    ControlPublicResearchPanel(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.owner=owner;this.work=work;this.active=active;this.notice=notice;this.runtime=runtime;}
    private EditText field(LinearLayout content,String hint,String value,boolean numeric){EditText input=new EditText(owner);input.setHint(hint);if(!value.isEmpty())input.setText(value);if(numeric)input.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);content.addView(input);return input;}
    void open(String project){if(busy)return;LinearLayout form=new LinearLayout(owner);form.setOrientation(LinearLayout.VERTICAL);form.setPadding(24,12,24,12);EditText objective=field(form,"Research question or objective","",false),seed=field(form,"Initial public HTTPS source","",false),pages=field(form,"Maximum total pages (1–16)","6",true),depth=field(form,"Maximum link depth (0–4)","2",true);
        new AlertDialog.Builder(owner).setTitle("Discover and compare public sources").setMessage("Select one public origin. Control chooses related links from observed source evidence, only within the reviewed origin and limits. It will never follow an outside-origin link without separate authority.").setView(form).setNegativeButton("Cancel",null).setPositiveButton("Review scope",(d,w)->{try{JSONObject scope=ControlPublicResearchWork.scope(objective.getText().toString().trim(),seed.getText().toString().trim(),Integer.parseInt(pages.getText().toString()),Integer.parseInt(depth.getText().toString()));prepare(project,scope);}catch(Exception invalid){notice.accept("Provide a useful objective, valid public HTTPS seed, and bounded page/depth limits.");}}).show();}
    private void prepare(String project,JSONObject scope){busy=true;work.execute(()->{try{JSONObject reviewed=runtime.preparePublicResearch(scope);String origin=scope.getString("origin"),objective=scope.getString("originalObjective"),seed=scope.getJSONArray("seedUrls").getString(0);String preview=objective+"\n\nOrigin: "+origin+"\nSeed: "+seed+"\nMaximum pages: "+scope.getInt("maxPages")+"; link depth: "+scope.getInt("maxDepth")+"\n\nOnly read-only, robots-aware public document captures from this origin. Cross-origin redirects stop, other origins are proposals only. No account data, forms, or publication. Actual receipts and claim comparison are retained in Work.";
        owner.runOnUiThread(()->{busy=false;if(!active.getAsBoolean())return;new AlertDialog.Builder(owner).setTitle("Authorize exact public research scope").setMessage(preview).setNegativeButton("Cancel",null).setPositiveButton("Queue research",(d,w)->queue(project,reviewed)).show();});}catch(Exception failure){owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean())notice.accept("The exact public discovery scope or paired crawler is unavailable.");});}});}
    private void queue(String project,JSONObject reviewed){busy=true;work.execute(()->{try{runtime.submitPublicResearch(reviewed,project);owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean())notice.accept("Scoped public research queued in Work. Control will follow the exact reviewed origin and show actual source evidence, not assumed truth.");});}catch(Exception failure){owner.runOnUiThread(()->{busy=false;if(active.getAsBoolean())notice.accept("The reviewed crawler authority changed or Work admission failed. No source was fetched by this action.");});}});}
}
