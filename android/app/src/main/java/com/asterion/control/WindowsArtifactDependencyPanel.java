package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Owner-selected exact static dependency evidence. Uses the original paired
 * picker and binary reader. No binary execution, source reconstruction or
 * behavioral compatibility claims. */
final class WindowsArtifactDependencyPanel implements AutoCloseable {
    private static final String INVENTORY="asterion.control.static-artifact-inventory/1",FIT="asterion.control.static-dependency-fit/1";
    private record Source(String path,String canonical,String name,String sha,String locator,long size,JSONObject structure){
        JSONObject pin()throws Exception{return new JSONObject().put("path",path).put("expected_sha256",sha).put("locator_sha256",locator);}
        boolean matches(JSONObject raw)throws Exception{
            return path.equals(raw.getString("requestedPath"))&&canonical.equals(raw.getString("canonicalPath"))&&name.equals(raw.getString("name"))&&
                sha.equals(raw.getString("sha256"))&&locator.equals(raw.getString("locatorSha256"))&&size==raw.getLong("size");
        }
    }
    private record Report(String sha,JSONObject json){}
    private final Activity owner;
    private final Executor work;
    private final BooleanSupplier active;
    private final Consumer<String> notice;
    private final ControlCognitionRuntime runtime;
    private final WindowsTransientObservation.Scope scope;
    private final String scopePin;
    private final LinearLayout body;
    private final TextView consumerLabel,providerLabel,status;
    private final Button chooseConsumer,chooseProvider,compare;
    private AlertDialog dialog,child;
    private WindowsFilePicker picker;
    private volatile boolean closed;
    private boolean busy;
    private long generation;
    private Source consumer,provider;
    WindowsArtifactDependencyPanel(Activity owner,Executor work,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime)throws Exception{
        this.owner=owner;this.work=work;this.active=active;this.notice=notice;this.runtime=runtime;
        scope=new WindowsTransientObservation.Scope(owner);
        try{scopePin=ControlIntegrationServices.artifactReviewScope(owner);if(!scope.current())throw new SecurityException("Original paired artifact access unavailable");}
        catch(Exception unavailable){scope.close();throw unavailable;}
        body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(8));
        status=DesignSystem.text(owner,"Select the original consumer and an actual candidate library.",14,DesignSystem.TEXT,false);body.addView(status);
        consumerLabel=DesignSystem.text(owner,"Consumer · not selected",13,DesignSystem.MUTED,false);body.addView(consumerLabel);
        chooseConsumer=button("Choose consumer",()->choose(true));body.addView(chooseConsumer);
        providerLabel=DesignSystem.text(owner,"Candidate library · not selected",13,DesignSystem.MUTED,false);body.addView(providerLabel);
        chooseProvider=button("Choose candidate library",()->choose(false));body.addView(chooseProvider);
        compare=button("Review dependency fit",this::confirmComparison);body.addView(compare);
    }
    private int dp(int n){return DesignSystem.dp(owner,n);}
    private Button button(String text,Runnable run){Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;}
    private void secure(AlertDialog d){if(d.getWindow()!=null)d.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);}
    private boolean valid(){return !closed&&active.getAsBoolean()&&!owner.isFinishing()&&!owner.isDestroyed()&&scope.current();}
    void open(){
        if(!valid()){close();return;}
        ScrollView scroll=new ScrollView(owner);scroll.addView(body);
        dialog=new AlertDialog.Builder(owner).setTitle("Static Windows dependency review").setView(scroll).setNegativeButton("Close",null).create();
        dialog.setOnDismissListener(ignored->close());dialog.show();secure(dialog);
        scope.onRetire(()->owner.runOnUiThread(this::close));controls();
    }
    private void controls(){
        chooseConsumer.setEnabled(!busy);chooseProvider.setEnabled(!busy);
        compare.setEnabled(!busy&&consumer!=null&&provider!=null);
        consumerLabel.setText(label("Consumer",consumer));providerLabel.setText(label("Candidate library",provider));
    }
    private static String label(String prefix,Source source){
        if(source==null)return prefix+" · not selected";
        JSONObject structure=source.structure;
        StringBuilder text=new StringBuilder(prefix+" · "+source.name+"\n"+architecture(structure)+" · "+source.size+" bytes\nSHA-256: "+source.sha+"\n");
        text.append("Declared imports: ").append(structure.optLong("importsObserved")).append(" · exports: ").append(structure.optLong("exportsObserved"));
        if(Boolean.TRUE.equals(structure.opt("truncated")))text.append(" (observed subset)");
        if(!"declared_tables".equals(structure.opt("interfaceState")))text.append("\nInterface tables unresolved");
        return text.toString();
    }
    private void choose(boolean first){
        if(!valid()||busy)return;
        picker=WindowsFilePicker.showScoped(owner,work,this::valid,
            query->ControlIntegrationServices.artifactPicker(owner,query,this::valid),WindowsFilePicker.Mode.FILE,paths->{
                picker=null;if(valid()&&paths.size()==1)confirmIdentity(first,paths.get(0));
            });
    }
    private void confirmIdentity(boolean first,String path){
        if(!valid()||busy)return;
        child=new AlertDialog.Builder(owner).setTitle("Read exact local file identity?")
            .setMessage(path+"\n\nRead this selected regular file through the paired worker, verify its SHA-256 and observe declared structural tables. No binary execution, loading, extraction or file mutation.")
            .setNegativeButton("Cancel",null).setPositiveButton("Read identity",(d,w)->inventory(first,path)).create();
        child.show();secure(child);
    }
    private void inventory(boolean first,String path){
        if(!valid()||busy)return;busy=true;long issued=++generation;status.setText("Reading exact selected artifact identity…");controls();
        work.execute(()->{
            try{
                Report report=decode(ControlIntegrationServices.artifactInventory(owner,path,scopePin,this::valid),INVENTORY,scopePin);
                JSONObject original=report.json.getJSONObject("source"),structure=report.json.getJSONObject("structure");
                Source source=decodeSource(path,original,structure);
                owner.runOnUiThread(()->{
                    if(!valid()||issued!=generation)return;
                    busy=false;if(first)consumer=source;else provider=source;
                    status.setText("Exact file identity retained for this private review. Select both originals, then review the comparison.");controls();
                    describe(source);
                });
            }catch(Exception unavailable){owner.runOnUiThread(()->{if(valid()&&issued==generation){busy=false;status.setText("Selected file or original pairing unavailable. No binary was executed.");controls();}});}
        });
    }
    private static Source decodeSource(String path,JSONObject row,JSONObject structure)throws Exception{
        String sha=row.getString("sha256"),locator=row.getString("locatorSha256"),canonical=row.getString("canonicalPath"),name=row.getString("name");long size=row.getLong("size");
        if(!path.equals(row.opt("requestedPath"))||canonical.isBlank()||canonical.length()>4096||name.isBlank()||name.length()>2048||
            !NexusLibraryProtocol.sha(sha)||!NexusLibraryProtocol.sha(locator)||size<1||size>64L*1024*1024||structure.optString("format").isBlank())
            throw new SecurityException("Different original artifact identity");
        return new Source(path,canonical,name,sha,locator,size,new JSONObject(structure.toString()));
    }
    private static Report decode(JSONObject envelope,String schema,String scope)throws Exception{
        if(!Boolean.TRUE.equals(envelope.opt("ok"))||!schema.equals(envelope.opt("schema")))throw new SecurityException("Different worker artifact receipt");
        String raw=envelope.getString("report_json"),sha=envelope.getString("receipt_sha256");
        if(!NexusLibraryProtocol.sha(sha)||!sha.equals(NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8))))throw new SecurityException("Original report integrity changed");
        JSONObject report=new JSONObject(raw);
        if(!schema.equals(report.opt("schema"))||!scope.equals(report.opt("scopePin")))throw new SecurityException("Original artifact report scope changed");
        for(String flag:new String[]{"targetExecuted","sourceRecovered","loaderResolutionEstablished","compatibilityCertified","behaviorEquivalent","externalEffectsAuthorized"})
            if(!Boolean.FALSE.equals(report.opt(flag)))throw new SecurityException("Unsupported artifact effect");
        return new Report(sha,report);
    }
    private static String architecture(JSONObject structure){
        String format=structure.optString("format","Unresolved format");String machine=structure.optString("machine","unknown");
        String arch=switch(format+":"+machine){
            case "PE:332","ELF:3"->"x86";case "PE:34404","ELF:62"->"x86-64";
            case "PE:43620","ELF:183"->"ARM64";case "ELF:40","PE:452"->"ARM";
            case "ELF:243"->"RISC-V";default->"machine "+machine;
        };
        return format+" · "+arch+" · "+structure.optString("bits","unknown")+"-bit · "+structure.optString("endianness","unknown")+" endian";
    }
    private void describe(Source source){
        if(!valid())return;StringBuilder text=new StringBuilder(source.canonical+"\n"+label("Original",source));
        JSONArray deps=source.structure.optJSONArray("declaredDependencies");
        text.append("\n\nActual declared dependencies");
        if(deps==null||deps.length()==0)text.append("\nNo dependency names established.");
        else for(int i=0;i<deps.length();i++)text.append("\n• ").append(deps.optString(i));
        text.append("\n\nThis is the verified selected byte identity and observed declaration metadata, not proof of actual linking or behavior.");
        child=new AlertDialog.Builder(owner).setTitle("Original artifact identity").setMessage(text.toString()).setPositiveButton("Done",null).create();
        child.show();secure(child);
    }
    private void confirmComparison(){
        if(!valid()||busy||consumer==null||provider==null)return;
        Source left=consumer,right=provider;
        child=new AlertDialog.Builder(owner).setTitle("Review exact consumer and candidate library")
            .setMessage(left.canonical+"\nSHA-256 "+left.sha+"\n\n"+right.canonical+"\nSHA-256 "+right.sha+"\n\nReopen both exact reviewed byte identities and compare only declared dependency names, symbols, ordinals and structural attributes. Loader resolution and behavior are not established.")
            .setNegativeButton("Cancel",null).setPositiveButton("Compare declarations",(d,w)->run(left,right)).create();
        child.show();secure(child);
    }
    private void run(Source left,Source right){
        if(!valid()||busy||consumer!=left||provider!=right)return;
        busy=true;long issued=++generation;status.setText("Revalidating original byte identities and declared interfaces…");controls();
        work.execute(()->{
            try{
                Report report=decode(ControlIntegrationServices.artifactDependencyFit(owner,left.pin(),right.pin(),scopePin,this::valid),FIT,scopePin);
                if(!left.matches(report.json.getJSONObject("consumer"))||!right.matches(report.json.getJSONObject("provider")))throw new SecurityException("Selected original changed");
                String rendered=render(report.json);
                owner.runOnUiThread(()->{
                    if(!valid()||issued!=generation)return;
                    busy=false;status.setText("Exact static comparison observed. Actual loading and behavior remain unverified.");controls();
                    child=new AlertDialog.Builder(owner).setTitle("Observed static dependency fit").setMessage(rendered)
                        .setNeutralButton("Ask Control privately",(d,w)->question(report,rendered)).setPositiveButton("Done",null).create();child.show();secure(child);
                });
            }catch(Exception unavailable){owner.runOnUiThread(()->{if(valid()&&issued==generation){busy=false;status.setText("Exact original bytes, locator or declared evidence unavailable. Reselect any changed file; no operation repeated.");controls();}});}
        });
    }
    static String renderDeclaredIntake(JSONObject report,String expected)throws Exception{
        if(!expected.equals(report.opt("sha256"))||!Boolean.FALSE.equals(report.opt("target_executed"))||!Boolean.FALSE.equals(report.opt("source_recovered")))
            throw new SecurityException("Different exact artifact intake");
        JSONObject header=report.getJSONObject("header"),interfaces=report.getJSONObject("interfaces");
        JSONObject structure=new JSONObject().put("format",report.getString("format")).put("machine",header.opt("machine")).put("bits",header.opt("bits")).put("endianness",header.opt("endianness"));
        StringBuilder text=new StringBuilder("Exact original SHA-256 "+expected+"\n"+architecture(structure)+"\n"+report.optLong("size")+" bytes\nDeclared interface state: "+interfaces.optString("state","unavailable"));
        for(String table:new String[]{"dependencies","imports","exports"}){
            JSONArray rows=interfaces.optJSONArray(table);text.append("\n\n").append(table);
            if(rows==null){text.append("\nUnavailable; no missing interface inferred.");continue;}
            if(rows.length()==0)text.append("\nNo entries observed in this table.");
            for(int i=0;i<rows.length();i++){
                Object value=rows.get(i);if(value instanceof String name){text.append("\n• ").append(name);continue;}
                if(!(value instanceof JSONObject row))throw new SecurityException("Malformed declaration");
                text.append("\n• ");if(row.has("module"))text.append(row.getString("module")).append(" / ");
                if(row.has("name"))text.append(row.getString("name"));else text.append("ordinal ").append(row.optString("ordinal","unknown"));
                if(row.has("forwarded_to"))text.append(" · forwarded target not resolved: ").append(row.getString("forwarded_to"));
            }
        }
        if(Boolean.TRUE.equals(interfaces.opt("truncated")))text.append("\nObserved table subset only.");
        text.append("\nNo executable was loaded or run. Original source, signatures and behavioral compatibility are not established.");
        return text.toString();
    }
    private static String readable(String value){return value.replace('_',' ').replace('-',' ');}
    private static String render(JSONObject report)throws Exception{
        JSONObject consumer=report.getJSONObject("consumer"),provider=report.getJSONObject("provider");
        StringBuilder b=new StringBuilder("Consumer: "+consumer.getString("name")+"\n"+architecture(report.getJSONObject("consumerStructure"))+"\nSHA-256 "+consumer.getString("sha256")+
            "\n\nCandidate: "+provider.getString("name")+"\n"+architecture(report.getJSONObject("providerStructure"))+"\nSHA-256 "+provider.getString("sha256"));
        b.append("\n\nSelected module named in observed dependencies: ").append(Boolean.TRUE.equals(report.opt("selectedModuleObserved"))?"yes":"not established");
        b.append("\nFormat / machine / width / byte order match: ").append(Boolean.TRUE.equals(report.opt("sameFormat"))?"yes":"unresolved or different").append(" / ").append(Boolean.TRUE.equals(report.opt("sameMachine"))?"yes":"no or unknown").append(" / ").append(Boolean.TRUE.equals(report.opt("sameBitWidth"))?"yes":"no or unknown").append(" / ").append(Boolean.TRUE.equals(report.opt("sameEndianness"))?"yes":"no or unknown");
        b.append("\nAttribution: ").append(readable(report.getString("attribution")));
        JSONArray issues=report.getJSONArray("knownStructuralObstacles");if(issues.length()>0){b.append("\n\nStructural obstacles / open questions");for(int i=0;i<issues.length();i++)b.append("\n• ").append(readable(issues.getString(i)));}
        JSONArray rows=report.getJSONArray("symbolRows");if(rows.length()>256)throw new SecurityException("Invalid bounded interface observation");
        b.append("\n\nActual observed symbol requirements");
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String name=row.isNull("name")?"ordinal "+row.optString("ordinal","unknown"):row.getString("name");b.append("\n• ").append(name).append(" — ").append(readable(row.getString("state")));}
        if(rows.length()==0)b.append("\nNo comparable declared requirements observed.");
        JSONArray limits=report.getJSONArray("limits");b.append("\n\nLimits");for(int i=0;i<limits.length();i++)b.append("\n• ").append(limits.getString(i));
        return b.toString();
    }
    private void question(Report report,String evidence){
        if(!valid()||busy)return;EditText field=new EditText(owner);field.setHint("Question about the exact observed declarations");
        child=new AlertDialog.Builder(owner).setTitle("Discuss the exact static report")
            .setMessage("Only the reviewed report text and exact source identities enter a transient native conversation. No new read, execution, memory or action authority.").setView(field)
            .setNegativeButton("Cancel",null).setPositiveButton("Ask locally",(d,w)->{
                String question=field.getText().toString().strip();if(!question.isBlank()&&valid()&&!busy)ask(report,evidence,question);
            }).create();child.show();secure(child);
    }
    private void ask(Report report,String evidence,String question){
        busy=true;long issued=++generation;controls();
        work.execute(()->{try{
            String root="reviewed-paired-artifact:"+UUID.randomUUID(),id="artifact-dependency:"+UUID.randomUUID();
            String sha=NexusLibraryProtocol.hash(evidence.getBytes(StandardCharsets.UTF_8));
            JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",report.sha).put("sourceSha256",sha).put("kind","document").put("text",evidence);
            JSONObject answer=runtime.answerTextJob(new JSONObject().put("operation","cognition.interact").put("text",question).put("language","auto")
                .put("project","Control").put("objectiveId",id).put("requestId",id).put("conversation_id",id).put("reviewedSources",new JSONArray().put(source)),()->!valid());
            JSONObject grounding=answer.optJSONObject("grounding"),reviewed=answer.optJSONObject("reviewedEvidence");JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject receipt=receipts==null||receipts.length()!=1?null:receipts.optJSONObject(0);
            boolean exact="volatile-history-disabled".equals(answer.opt("retention"))&&receipt!=null&&root.equals(receipt.opt("sourceRoot"))&&report.sha.equals(receipt.opt("sourceRevision"))&&sha.equals(receipt.opt("sourceSha256"))&&grounding!=null&&Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"));
            String rendered=exact?ControlCognitivePresentation.interaction(answer).text():"Native interpretation was not established. The exact static report remains available.";
            owner.runOnUiThread(()->{if(!valid()||issued!=generation)return;busy=false;controls();child=new AlertDialog.Builder(owner).setTitle("Local interpretation of exact static evidence")
                .setMessage(rendered+"\n\nNo actual binary linking, runtime behavior or compatibility proved.").setNeutralButton("Exact report",(d,w)->{if(valid()){child=new AlertDialog.Builder(owner).setTitle("Observed static report").setMessage(evidence).setPositiveButton("Done",null).create();child.show();secure(child);}}).setPositiveButton("Done",null).create();child.show();secure(child);});
        }catch(Exception unavailable){owner.runOnUiThread(()->{if(valid()&&issued==generation){busy=false;controls();notice.accept("Native interpretation could not be established; static evidence remains valid.");}});}});
    }
    @Override public void close(){
        if(closed)return;closed=true;generation++;consumer=null;provider=null;
        if(picker!=null){picker.dismiss();picker=null;}
        if(child!=null&&child.isShowing())child.dismiss();child=null;
        if(dialog!=null&&dialog.isShowing())dialog.dismiss();scope.close();
    }
}
