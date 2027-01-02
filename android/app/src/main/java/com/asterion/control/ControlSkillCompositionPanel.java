package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;
import java.util.function.IntSupplier;

/** Explicit Native Lab skill creator. The existing native composer owns
 * computation graph construction and exact port compatibility checks. */
final class ControlSkillCompositionPanel implements AutoCloseable {
    private final Activity host;private final Executor work;private final IntSupplier allocate;private final BooleanSupplier active;private final Consumer<String> notice;private final ControlCognitionRuntime runtime;
    private volatile long generation;private volatile boolean closed;private AlertDialog dialog;
    private record Save(int request,ControlImportedPortableSkill.Composed composed,byte[] bytes,String digest){}
    private Save pending;
    ControlSkillCompositionPanel(Activity host,Executor work,IntSupplier allocate,BooleanSupplier active,Consumer<String> notice,ControlCognitionRuntime runtime){this.host=host;this.work=work;this.allocate=allocate;this.active=active;this.notice=notice;this.runtime=runtime;}
    private boolean current(long token){return !closed&&generation==token;}
    private boolean visible(long token){return current(token)&&active.getAsBoolean();}
    private void retire(){generation++;if(dialog!=null)dialog.dismiss();dialog=null;}
    private void error(long token,String message){if(visible(token)){retire();notice.accept(message);}}
    boolean awaitingDestination(){return pending!=null;}
    void open(String project){
        if(closed||!active.getAsBoolean()||pending!=null)return;retire();long token=generation;
        work.execute(()->{try{JSONArray available=runtime.importedPortableSkillCandidates(project);host.runOnUiThread(()->{
            if(!visible(token))return;if(available.length()<2){notice.accept("Keep at least two exact native capsule candidates in this project first.");return;}choose(token,project,available,new JSONArray());
        });}catch(Exception unavailable){host.runOnUiThread(()->error(token,"Current inactive candidate catalog unavailable."));}});
    }
    private void choose(long token,String project,JSONArray available,JSONArray ordered){
        if(!visible(token))return;
        try{
            String[] labels=new String[available.length()];for(int i=0;i<labels.length;i++){JSONObject row=available.getJSONObject(i);labels[i]=row.getString("title")+" · "+row.getString("skillDigest").substring(0,12);}
            StringBuilder title=new StringBuilder("Ordered input skills · ").append(ordered.length());for(int i=0;i<ordered.length();i++)title.append(i==0?" — ":", ").append(ordered.getJSONObject(i).getString("title"));
            AlertDialog.Builder selection=new AlertDialog.Builder(host).setTitle(title.toString()).setNegativeButton("Cancel",null);
            if(ordered.length()<16)selection.setItems(labels,(d,w)->{if(!visible(token))return;ordered.put(available.optJSONObject(w));choose(token,project,available,ordered);});
            else selection.setMessage("The existing portable native graph accepts at most sixteen source capsules.");
            if(ordered.length()>0)selection.setNeutralButton("Undo last",(d,w)->{ordered.remove(ordered.length()-1);choose(token,project,available,ordered);});
            if(ordered.length()>=2)selection.setPositiveButton("Design links",(d,w)->prepare(token,project,ordered));
            dialog=selection.create();dialog.show();
        }catch(Exception changed){error(token,"Selected native candidates unavailable.");}
    }
    private void prepare(long token,String project,JSONArray ordered){
        if(!visible(token))return;work.execute(()->{try{JSONObject scope=runtime.reviewPrivateSkillComposition(project,ordered);host.runOnUiThread(()->{if(visible(token))design(token,scope);});}
        catch(Exception changed){host.runOnUiThread(()->error(token,"Exact selection changed or exceeds the current native composition grant."));}});
    }
    private static EditText field(Activity a,LinearLayout content,String hint){EditText e=new EditText(a);e.setHint(hint);content.addView(e);return e;}
    private static final class Draft{final JSONObject scope;final JSONArray links=new JSONArray();String name="",objective="";boolean infer;Draft(JSONObject s){scope=s;}}
    private void design(long token,JSONObject scope){design(token,new Draft(scope));}
    private void design(long token,Draft draft){
        if(!visible(token))return;
        LinearLayout form=new LinearLayout(host);form.setOrientation(LinearLayout.VERTICAL);form.setPadding(24,8,24,12);
        EditText name=field(host,form,"New skill identifier");name.setText(draft.name);
        EditText objective=field(host,form,"What should this composed calculation accomplish?");objective.setMinLines(2);objective.setText(draft.objective);
        CheckBox infer=new CheckBox(host);infer.setText("Allow native unique matching-port discovery");infer.setChecked(draft.infer);form.addView(infer);
        TextView links=new TextView(host);form.addView(links);Runnable recount=()->links.setText("Explicit links: "+draft.links.length()+"\n"+draft.links.toString());recount.run();
        Button add=new Button(host);add.setText("Add a typed dataflow link");form.addView(add);
        Button undo=new Button(host);undo.setText("Remove last explicit link");form.addView(undo);undo.setOnClickListener(v->{if(draft.links.length()>0){draft.links.remove(draft.links.length()-1);recount.run();}});
        android.widget.ScrollView scroll=new android.widget.ScrollView(host);scroll.addView(form);
        AlertDialog editor=new AlertDialog.Builder(host).setTitle("Compose native skill")
            .setMessage("Each link passes an observed output from an earlier original computation to a later input. Native Control validates actual type compatibility, input role and overlap. No capsule is executed or activated.").setView(scroll).setNegativeButton("Cancel",null).setPositiveButton("Review composition",null).create();dialog=editor;editor.show();
        Runnable remember=()->{draft.name=name.getText().toString().strip();draft.objective=objective.getText().toString();draft.infer=infer.isChecked();};
        add.setOnClickListener(v->{if(!visible(token))return;remember.run();editor.dismiss();producer(token,draft);});
        editor.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{remember.run();if(!draft.name.matches("[A-Za-z0-9_:-]{1,72}")){name.setError("Use an identifier with letters, digits, -, _ or :");return;}if(draft.objective.isBlank()){objective.setError("Enter the actual intended computation");return;}if(draft.links.length()==0&&!draft.infer){notice.accept("Add an explicit link or select native matching-port discovery.");return;}editor.dismiss();review(token,draft);});
    }
    private record Port(String path,String kind){}
    private static String key(String value){return value.replace("~","~0").replace("/","~1");}
    private static List<Port> ports(JSONObject shape){
        record Node(String path,JSONObject shape){}
        java.util.ArrayDeque<Node> pending=new java.util.ArrayDeque<>();pending.add(new Node("",shape));LinkedHashMap<String,String> seen=new LinkedHashMap<>();
        while(!pending.isEmpty()){
            Node node=pending.removeFirst();JSONObject value=node.shape();String kind=value.optString("kind","unobserved");seen.merge(node.path(),kind,(a,b)->a.equals(b)?a:"multiple observed variants");
            if("record".equals(kind)){JSONObject fields=value.optJSONObject("fields");if(fields!=null)for(var names=fields.keys();names.hasNext();){String field=names.next();JSONObject member=fields.optJSONObject(field);if(member!=null)pending.add(new Node(node.path()+"/"+key(field),member));}}
            if("union".equals(kind)){JSONArray variants=value.optJSONArray("variants");for(int i=0;variants!=null&&i<variants.length();i++){JSONObject variant=variants.optJSONObject(i);if(variant!=null)pending.add(new Node(node.path(),variant));}}
        }
        List<Port> output=new ArrayList<>();for(var item:seen.entrySet())output.add(new Port(item.getKey(),item.getValue()));return List.copyOf(output);
    }
    private static String[] labels(List<Port> ports){return ports.stream().map(p->(p.path().isEmpty()?"Whole stage value":p.path())+" · "+p.kind()).toArray(String[]::new);}
    private void producer(long token,Draft draft){
        JSONArray stages=draft.scope.optJSONArray("originalStages");String[] names=new String[Math.max(0,stages.length()-1)];for(int i=0;i<names.length;i++)names[i]=stages.optJSONObject(i).optString("alias");
        dialog=new AlertDialog.Builder(host).setTitle("Earlier producer stage").setItems(names,(d,i)->{
            if(!visible(token))return;JSONObject stage=stages.optJSONObject(i);List<Port> ports=ports(stage.optJSONObject("outputShape"));
            dialog=new AlertDialog.Builder(host).setTitle(stage.optString("alias")+" output").setItems(labels(ports),(dd,j)->consumer(token,draft,i,ports.get(j))).setNegativeButton("Back",(dd,j)->producer(token,draft)).create();dialog.show();
        }).setNegativeButton("Back",(d,i)->design(token,draft)).create();dialog.show();
    }
    private void consumer(long token,Draft draft,int from,Port output){
        if(!visible(token))return;JSONArray stages=draft.scope.optJSONArray("originalStages");String[] names=new String[stages.length()-from-1];for(int i=0;i<names.length;i++)names[i]=stages.optJSONObject(from+1+i).optString("alias");
        dialog=new AlertDialog.Builder(host).setTitle("Later consumer stage").setItems(names,(d,i)->{
            if(!visible(token))return;JSONObject to=stages.optJSONObject(from+1+i);List<Port> inputs=ports(to.optJSONObject("inputShape"));
            dialog=new AlertDialog.Builder(host).setTitle(to.optString("alias")+" input").setItems(labels(inputs),(dd,j)->{
                try{draft.links.put(new JSONObject().put("fromStage",stages.getJSONObject(from).getString("alias")).put("fromPath",output.path()).put("toStage",to.getString("alias")).put("toPath",inputs.get(j).path()));design(token,draft);}
                catch(Exception invalid){error(token,"Exact selected port unavailable.");}
            }).setNegativeButton("Back",(dd,j)->consumer(token,draft,from,output)).create();dialog.show();
        }).setNegativeButton("Back",(d,i)->producer(token,draft)).create();dialog.show();
    }
    private void review(long token,Draft draft){
        if(!visible(token))return;StringBuilder originals=new StringBuilder();JSONArray selected=draft.scope.optJSONArray("orderedOriginalCandidates");for(int i=0;i<selected.length();i++){JSONObject source=selected.optJSONObject(i);originals.append("\n").append(i+1).append(". ").append(source.optString("title")).append(" · ").append(source.optString("skillDigest"));}
        dialog=new AlertDialog.Builder(host).setTitle("Create an inactive native composition?")
            .setMessage(draft.objective+"\nIdentifier: "+draft.name+"\nOriginal capsules in execution order:"+originals+"\nExact original source scope: "+draft.scope.optString("scopeDigest")+"\nLinks: "+draft.links.toString()+"\nNative unique matching ports: "+(draft.infer?"allowed":"not selected")+"\n\nOnly the existing local native computation graph will be composed. No execution, qualification, learning or transfer is authorized.")
            .setNegativeButton("Back",(d,w)->design(token,draft)).setPositiveButton("Compose local executable",(d,w)->compose(token,draft)).create();dialog.show();
    }
    private void compose(long token,Draft draft){
        if(!visible(token))return;retire();long execution=generation;dialog=new AlertDialog.Builder(host).setTitle("Composing exact native graphs").setMessage("Native Control is checking the selected programs and typed links.").setNegativeButton("Cancel",(d,w)->retire()).create();dialog.setOnCancelListener(d->retire());dialog.show();
        work.execute(()->{try{ControlImportedPortableSkill.Composed made=runtime.composePrivateSkills(draft.scope,draft.name,draft.objective,draft.links,draft.infer,()->current(execution));
            JSONObject preview=made.preview();host.runOnUiThread(()->{if(!visible(execution))return;if(dialog!=null)dialog.dismiss();dialog=null;
                if(!made.ready()){notice.accept("Native links remain ambiguous. Choose the exact ports: "+preview.optJSONArray("actualUnresolvedPorts"));design(execution,draft);return;}result(execution,made,preview);});
        }catch(Exception|OutOfMemoryError unavailable){host.runOnUiThread(()->{if(!visible(execution))return;if(dialog!=null)dialog.dismiss();dialog=null;notice.accept("Native composition could not establish the selected connections. The originals remain unchanged.");design(execution,draft);});}});
    }
    private void result(long token,ControlImportedPortableSkill.Composed made,JSONObject preview){
        if(!visible(token))return;dialog=new AlertDialog.Builder(host).setTitle("Native executable composition created")
            .setMessage(preview.optString("title")+" · "+preview.optInt("stageCount")+" stages\nArtifact SHA-256: "+preview.optString("artifactSha256")+"\nActual typed inputs:\n"+preview.optJSONObject("externalInputShape")+"\nActual links:\n"+preview.optJSONArray("actualNativeBindings")+"\n\nNative-created graph only. No execution, independent invention, competence qualification or activation established. Keep an independent encrypted project copy or save the exact new capsule locally; both include original embedded stage evidence.")
            .setNegativeButton("Done",null).setNeutralButton("Save exact capsule…",(d,w)->save(token,made,preview)).setPositiveButton("Keep inactive candidate",(d,w)->retain(token,made)).create();dialog.show();
    }
    private void retain(long token,ControlImportedPortableSkill.Composed composed){
        if(!visible(token))return;work.execute(()->{try{if(!current(token))return;JSONObject retained=runtime.retainPrivateSkillComposition(composed,()->current(token));host.runOnUiThread(()->{if(visible(token)){retire();notice.accept(retained.optBoolean("alreadyRetained")?"Exact composition is already retained.":"New native composition retained inactive. Open candidate catalog to review a fresh isolated trial.");}});}
        catch(Exception unavailable){host.runOnUiThread(()->error(token,"Original composition source changed before retention."));}});
    }
    private void save(long token,ControlImportedPortableSkill.Composed composed,JSONObject preview){
        if(!visible(token)||pending!=null)return;work.execute(()->{byte[] bytes=null;try{bytes=runtime.privateSkillCompositionBytes(composed);final byte[] output=bytes;String pin=ControlWorkExportVerification.digest(bytes);if(!pin.equals(preview.opt("artifactSha256")))throw new SecurityException("Composition artifact changed");
            host.runOnUiThread(()->{if(!visible(token)||pending!=null){java.util.Arrays.fill(output,(byte)0);return;}try{
                int request=allocate.getAsInt();pending=new Save(request,composed,output,pin);host.startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE).putExtra(Intent.EXTRA_LOCAL_ONLY,true).putExtra(Intent.EXTRA_TITLE,"native-skill-"+preview.optString("title")+".json").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION),request);
            }catch(Exception unavailable){wipe();notice.accept("Local capsule destination unavailable.");}});bytes=null;
        }catch(Exception|OutOfMemoryError unavailable){host.runOnUiThread(()->error(token,"Exact new capsule or original sources changed before save."));}finally{if(bytes!=null)java.util.Arrays.fill(bytes,(byte)0);}});
    }
    private void wipe(){if(pending!=null){java.util.Arrays.fill(pending.bytes(),(byte)0);pending=null;}}
    private boolean grant(Uri uri,int flag){return uri!=null&&ControlPrivateLabSkill.portableLocalDestination(uri.getScheme(),uri.getAuthority())&&android.provider.DocumentsContract.isDocumentUri(host,uri)&&host.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),flag)==PackageManager.PERMISSION_GRANTED;}
    boolean receive(int request,int code,Intent data){
        if(pending==null||pending.request()!=request)return false;Save selected=pending;pending=null;
        if(closed||code!=Activity.RESULT_OK||data==null||data.getData()==null){java.util.Arrays.fill(selected.bytes(),(byte)0);return true;}
        Uri uri=data.getData();int flags=Intent.FLAG_GRANT_READ_URI_PERMISSION|Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
        if((data.getFlags()&flags)!=flags||!grant(uri,Intent.FLAG_GRANT_READ_URI_PERMISSION)||!grant(uri,Intent.FLAG_GRANT_WRITE_URI_PERMISSION)){java.util.Arrays.fill(selected.bytes(),(byte)0);notice.accept("Choose device-local storage with actual readback. Nothing saved.");return true;}
        long token=generation;work.execute(()->{try{
            NexusVerifiedStream.Gate gate=()->{if(!current(token)||Thread.currentThread().isInterrupted()||!grant(uri,Intent.FLAG_GRANT_READ_URI_PERMISSION)||!grant(uri,Intent.FLAG_GRANT_WRITE_URI_PERMISSION))throw new SecurityException("Local capsule save scope changed");};
            gate.check();runtime.verifyPrivateSkillComposition(selected.composed());gate.check();
            try(var output=host.getContentResolver().openOutputStream(uri,"wt")){if(output==null)throw new java.io.IOException("No destination");output.write(selected.bytes());output.flush();}
            try(var input=host.getContentResolver().openInputStream(uri)){ControlWorkExportVerification.verify(input,selected.bytes().length,selected.digest(),gate);}
            runtime.verifyPrivateSkillComposition(selected.composed());gate.check();host.runOnUiThread(()->{if(visible(token))notice.accept("Exact new native capsule saved and reopened. It remains inactive.");});
        }catch(Exception unavailable){host.runOnUiThread(()->{if(visible(token))notice.accept("Exact capsule save not verified. The selected destination may contain incomplete output.");});}
        finally{java.util.Arrays.fill(selected.bytes(),(byte)0);}});return true;
    }
    void suspend(){retire();}
    @Override public void close(){closed=true;retire();wipe();}
}
