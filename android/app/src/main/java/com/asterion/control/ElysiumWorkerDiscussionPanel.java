package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Handler;
import android.os.Looper;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** Private, volatile display of shared Control's reasoning about an actual
 * scheduler observation. The worker itself receives no message or command. */
final class ElysiumWorkerDiscussionPanel implements AutoCloseable {
    private final ControlCognitionRuntime runtime;
    private final ElysiumWorkerManifestation.Pin pin;
    private final AssistantConversation owner;
    private final String originalProject,originalConversation;
    private final BooleanSupplier uiScope;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService reads=Executors.newSingleThreadExecutor();
    private final AtomicBoolean closed=new AtomicBoolean();
    private final AlertDialog dialog;
    private final EditText question;
    private final TextView transcript;
    private volatile ControlCognitionRuntime.WorkerDiscussion discussion;
    private boolean busy;
    ElysiumWorkerDiscussionPanel(Activity activity,ControlCognitionRuntime runtime,ElysiumWorkerManifestation.Pin pin,AssistantConversation owner,BooleanSupplier uiScope,java.util.function.Consumer<ElysiumWorkerDiscussionPanel> dismissed){
        this.runtime=runtime;this.pin=pin;this.owner=owner;this.uiScope=uiScope;
        this.originalProject=owner.project;this.originalConversation=owner.id;
        if(!pin.project().equals(originalProject)||(!pin.conversation().isEmpty()&&!pin.conversation().equals(originalConversation)))throw new SecurityException("work_manifestation_owner_scope_changed");
        LinearLayout form=DesignSystem.vertical(activity);int margin=DesignSystem.dp(activity,20);form.setPadding(margin,margin,margin,margin);
        TextView explanation=new TextView(activity);explanation.setText("Discuss this exact active invocation with Control. It reads a verified status observation, not the worker's private thoughts. No action, worker message or conversation retention.");form.addView(explanation);
        transcript=new TextView(activity);transcript.setTextIsSelectable(true);transcript.setSaveEnabled(false);form.addView(transcript);
        question=new EditText(activity);question.setHint("Ask about this Work invocation");question.setSaveEnabled(false);question.setSingleLine(false);
        question.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);form.addView(question);
        ScrollView scroll=new ScrollView(activity);scroll.setSaveEnabled(false);scroll.addView(form);
        dialog=new AlertDialog.Builder(activity).setTitle("Discuss active Work with Elysium").setView(scroll).setNegativeButton("Close",null).setPositiveButton("Ask Control",null).create();
        dialog.setOnDismissListener(d->{close();dismissed.accept(this);});
    }
    void show(){
        dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        dialog.setOnShowListener(d->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->ask()));
        dialog.show();
    }
    private boolean ownerCurrent(){return !closed.get()&&AssistantSession.INSTANCE.conversation==owner&&originalProject.equals(owner.project)&&originalConversation.equals(owner.id);}
    boolean current(JSONObject snapshot){return ownerCurrent()&&pin.index(snapshot,true)>=0;}
    private void ask(){
        if(busy||!ownerCurrent()||!uiScope.getAsBoolean())return;
        String text=question.getText().toString();if(text.isBlank())return;
        busy=true;question.setEnabled(false);dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
        try{reads.execute(()->{
            ControlCognitivePresentation.Reply reply=null;
            try{
                ControlCognitionRuntime.WorkerDiscussion exact=discussion;
                if(exact==null){exact=runtime.openWorkerDiscussion(pin,originalProject,originalConversation,this::ownerCurrent);discussion=exact;if(!ownerCurrent()){exact.close();return;}}
                reply=exact.ask(text);
                if(!exact.current())reply=null;
            }catch(Exception|LinkageError unavailable){/* Do not present an unauthenticated or expired observation. */}
            ControlCognitivePresentation.Reply answer=reply;
            ui.post(()->{
                if(!ownerCurrent()||!uiScope.getAsBoolean()){close();return;}
                if(answer==null){transcript.setText("The exact observation is unavailable or changed. Close this discussion and review the current Work invocation.");question.getText().clear();return;}
                // Display only the native presentation, never a worker's
                // supposed response or a raw action proposal.
                transcript.append((transcript.length()==0?"":"\n\n")+"You: "+text+"\nControl: "+answer.text());
                question.getText().clear();question.setEnabled(true);dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(true);busy=false;
            });
        });}catch(RuntimeException unavailable){close();}
    }
    public void close(){
        if(!closed.compareAndSet(false,true))return;
        ControlCognitionRuntime.WorkerDiscussion exact=discussion;discussion=null;if(exact!=null)exact.close();
        reads.shutdownNow();ui.removeCallbacksAndMessages(null);question.getText().clear();transcript.setText("");
        if(dialog.isShowing())dialog.dismiss();
    }
}
