package com.asterion.control;

import android.app.AlertDialog;
import android.content.Context;
import android.net.Uri;
import android.os.CancellationSignal;
import android.text.InputType;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.IOException;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.SynchronousQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;
import java.util.function.Supplier;
import org.asterion.runtime.ControlWorkingDocument;
import org.asterion.runtime.DocumentPackage;
import org.asterion.runtime.NativePackage;

import static com.asterion.control.ControlFilesOperator.*;

/** One foreground selection, one explicitly confirmed operation at a time.
 * No writable handle, persisted URI grant, private key or Nexus channel. */
final class ControlFilesRunDialog {
    private static final ThreadPoolExecutor IO=new ThreadPoolExecutor(0,2,20,TimeUnit.SECONDS,
        new SynchronousQueue<>(),r->{Thread t=new Thread(r,"Control Files read");t.setDaemon(true);return t;});
    private final ControlFilesActivity owner;
    private final Uri source;
    private final CancellationSignal stop=new CancellationSignal();
    private volatile NativePackage active;
    private ControlWorkingDocument working;
    private AlertDialog current;
    // The supplier can see widgets only while their form is live. A handoff
    // contains immutable field text, declaration and private file identity only.
    private Supplier<Draft> editing;
    private record Draft(ControlWorkingDocument document,Entry entry,Map<String,String> fields){}
    static final class Handoff {
        private Draft draft;
        private Handoff(Draft draft){this.draft=draft;}
        private Draft take(){Draft saved=draft;draft=null;return saved;}
    }

    ControlFilesRunDialog(ControlFilesActivity owner,Uri source){this.owner=owner;this.source=source;}

    Handoff takeForm(){
        if(source!=null||working==null||editing==null||!visible(current))return null;
        Draft saved=editing.get();editing=null;
        return new Handoff(saved);
    }
    boolean restore(Handoff handoff){
        Draft saved=handoff.take();
        if(saved==null||source!=null||working!=null||stop.isCanceled())return false;
        working=saved.document();
        // This is another inspection, never a continuation of Run.
        AlertDialog verifying=read("Check working document",
            file->ControlFilesOperator.recheck(file,saved.entry()),entry->form(entry,saved.fields()));
        if(visible(verifying))editing=()->saved; // Another rotation while checking.
        return true;
    }

    void cancel(){
        if(stop.isCanceled())return;
        editing=null;
        stop.cancel();
        NativePackage file=active;
        if(file!=null)file.cancel();
        AlertDialog dialog=current;current=null;
        if(dialog!=null)dialog.dismiss();
        owner.forgetCalculation(this);
    }

    private boolean visible(AlertDialog dialog){
        return !stop.isCanceled()&&!owner.isFinishing()&&!owner.isDestroyed()
            &&current==dialog&&dialog!=null&&dialog.isShowing();
    }
    private boolean mayContinue(AlertDialog dialog){
        if(!visible(dialog))return false;
        if(source==null||owner.canReadOperator(source))return true;
        notice("Read access ended. Choose the file again.");return false;
    }
    private AlertDialog show(AlertDialog.Builder builder){
        editing=null; // Selection, execution, receipt and error screens never resume.
        AlertDialog next=builder.create(),previous=current;current=next;
        if(previous!=null)previous.dismiss();
        next.setOnDismissListener(d->{if(current==next)cancel();});
        next.show();return next;
    }
    private void notice(String message){
        show(new AlertDialog.Builder(owner).setTitle("Asterion Files").setMessage(message).setPositiveButton("Close",null));
    }
    private void check(){
        stop.throwIfCanceled();
        if(source!=null&&!owner.canReadOperator(source))throw new SecurityException();
    }
    private interface Operation<T>{T read(Source source)throws Exception;}
    private interface Task<T>{T perform(Context context)throws Exception;}
    private <T> T apply(NativePackage file,Operation<T> operation)throws Exception{
        active=file;
        try{return operation.read(q->{check();String reply=file.request(q);check();return reply;});}
        finally{active=null;}
    }
    private <T> AlertDialog read(String title,Operation<T> operation,Consumer<T> render){
        ControlWorkingDocument selected=working;
        return load(title,context->{
            if(selected!=null&&source==null)return selected.read(context,stop,file->apply(file,operation));
            if(source==null||selected!=null)throw new SecurityException();
            try(DocumentPackage document=DocumentPackage.openBounded(context,source,64L<<20,stop)){
                return apply(document.runtime(),operation);
            }
        },render);
    }
    private <T> AlertDialog load(String title,Task<T> task,Consumer<T> render){
        AlertDialog waiting=show(new AlertDialog.Builder(owner).setTitle(title).setMessage("Reading on this device…")
            .setNegativeButton("Cancel",(d,w)->{if(current==d)cancel();}));
        Context context=owner.getApplicationContext();
        try{
            IO.execute(()->{
                try{
                    check();
                    T value=task.perform(context);
                    check();
                    owner.runOnUiThread(()->{
                        if(mayContinue(waiting))render.accept(value);
                    });
                }catch(Exception|LinkageError failure){
                    if(stop.isCanceled())return;
                    String message=failure instanceof Changed?"The document changed. Choose it again to review the current calculation."
                        :failure instanceof SecurityException&&source==null?"Working document changed or unavailable. Choose it again."
                        :failure instanceof SecurityException?"Read access ended. Choose the file again."
                        :failure instanceof UnsupportedOperationException?"This package does not support a read-only calculation."
                        :failure instanceof IOException?"The package or calculation could not be verified. No result was accepted."
                        :"Calculation unavailable. No result was accepted.";
                    owner.runOnUiThread(()->{if(visible(waiting))notice(message);});
                }
            });
        }catch(RejectedExecutionException occupied){notice("Files is busy. Please try again.");}
        return waiting;
    }

    void choose(){
        show(new AlertDialog.Builder(owner).setTitle("Run a calculation")
            .setItems(new String[]{"Working documents","Device storage"},(d,i)->{
                if(current!=d||!visible(current))return;
                if(i==1){owner.chooseOperatorFile(this);return;}
                if(i!=0)return;
                load("Working documents",app->ControlWorkingDocument.list(app,stop),documents->{
                    if(documents.isEmpty()){notice("No saved working documents to calculate from.");return;}
                    String[] names=new String[documents.size()];
                    for(int n=0;n<names.length;n++)names[n]=documents.get(n).name();
                    show(new AlertDialog.Builder(owner).setTitle("Working documents").setItems(names,(picker,row)->{
                        if(current!=picker||!visible(current)||working!=null)return;
                        working=documents.get(row);open();
                    }).setNegativeButton("Cancel",null));
                });
            }).setNegativeButton("Cancel",null));
    }

    void open(){
        read("Find calculations",ControlFilesOperator::catalog,entries->{
            if(entries.isEmpty()){notice("No supported standalone calculations in this package.");return;}
            if(entries.size()==1){form(entries.get(0),Map.of());return;}
            String[] labels=new String[entries.size()];
            for(int i=0;i<entries.size();i++)labels[i]=entries.get(i).name();
            show(new AlertDialog.Builder(owner).setTitle(entries.get(0).pin().document())
                .setItems(labels,(d,i)->{if(current==d&&mayContinue(current))form(entries.get(i),Map.of());})
                .setNegativeButton("Cancel",null));
        });
    }

    private LinearLayout panel(){
        LinearLayout layout=new LinearLayout(owner);layout.setOrientation(LinearLayout.VERTICAL);
        int p=(int)(20*owner.getResources().getDisplayMetrics().density);
        layout.setPadding(p,p/2,p,p/2);return layout;
    }
    private ScrollView scroll(LinearLayout layout){ScrollView view=new ScrollView(owner);view.addView(layout);return view;}
    private TextView label(LinearLayout layout,String text){
        TextView view=new TextView(owner);view.setText(text);view.setTextIsSelectable(true);layout.addView(view);return view;
    }
    private String sourceLabel(Entry entry){
        String location=working==null?"":working.name()+"\n";
        return location+entry.pin().document()+" · revision "+entry.pin().revision().substring(0,12);
    }
    private void form(Entry entry,Map<String,String> previous){
        LinearLayout fields=panel();
        label(fields,sourceLabel(entry));
        label(fields,"Read-only calculation on this device. The selected revision is checked again when you run.");
        Map<String,Supplier<String>> input=new LinkedHashMap<>();
        Map<String,EditText> editors=new LinkedHashMap<>();
        for(var item:entry.inputs().entrySet()){
            String name=item.getKey(),type=item.getValue(),saved=previous.getOrDefault(name,"");
            if(type.equals("bool")){
                CheckBox box=new CheckBox(owner);box.setText(name);box.setChecked(saved.equals("true"));
                fields.addView(box);input.put(name,()->Boolean.toString(box.isChecked()));
            }else{
                boolean number=type.equals("int");
                String caption=name+(number?" · whole number":" · text");
                EditText edit=new EditText(owner);edit.setContentDescription(caption);edit.setHint(caption);
                edit.setInputType(number?InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED
                    :InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_MULTI_LINE|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
                edit.setText(saved);fields.addView(edit);editors.put(name,edit);input.put(name,()->edit.getText().toString());
            }
        }
        AlertDialog dialog=show(new AlertDialog.Builder(owner).setTitle(entry.name()).setView(scroll(fields))
            .setPositiveButton("Run",null).setNegativeButton("Cancel",null));
        Supplier<Map<String,String>> snapshot=()->{
            Map<String,String> fieldsNow=new LinkedHashMap<>();
            input.forEach((name,field)->fieldsNow.put(name,field.get()));
            return Map.copyOf(fieldsNow);
        };
        if(source==null&&working!=null)editing=()->new Draft(working,entry,snapshot.get());
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!mayContinue(dialog))return;
            Map<String,String> form=snapshot.get();
            try{
                Map<String,Object> values=ControlFilesOperator.values(entry,form);
                read("Run "+entry.name(),source->ControlFilesOperator.run(source,entry,values),r->result(r,form));
            }catch(InvalidInput invalid){
                EditText field=editors.get(invalid.field);
                if(field!=null){
                    field.setError(entry.inputs().get(invalid.field).equals("int")
                        ?"Enter a whole number between −9007199254740991 and 9007199254740991."
                        :"Enter valid text up to 8192 characters.");
                    field.requestFocus();
                }
            }
        });
    }

    private void result(Result result,Map<String,String> form){
        LinearLayout body=panel();Entry entry=result.entry();
        label(body,sourceLabel(entry));label(body,"Result");
        label(body,result.value().equals("")?"(empty text)":String.valueOf(result.value())).setTextSize(24);
        if(!result.inputs().isEmpty()){
            label(body,"Inputs");
            result.inputs().forEach((key,value)->label(body,key+": "+value));
        }
        label(body,"Native steps: "+result.steps());
        show(new AlertDialog.Builder(owner).setTitle(entry.name()).setView(scroll(body))
            .setNegativeButton("Close",null)
            .setPositiveButton("Change inputs",(d,w)->{if(current==d&&mayContinue(current))form(entry,form);})
            .setNeutralButton("Source",(d,w)->{
                if(current!=d||!mayContinue(current))return;
                LinearLayout details=panel();
                if(working!=null)label(details,"Working document: "+working.name());
                label(details,"Package: "+entry.pin().document()+" ("+entry.pin().profile()+")");
                label(details,"Revision");label(details,entry.pin().revision());
                label(details,"Calculation: "+entry.name());label(details,entry.objectHash());
                show(new AlertDialog.Builder(owner).setTitle("Calculation source").setView(scroll(details))
                    .setPositiveButton("Back",(b,i)->{if(current==b&&mayContinue(current))result(result,form);}));
            }));
    }
}
