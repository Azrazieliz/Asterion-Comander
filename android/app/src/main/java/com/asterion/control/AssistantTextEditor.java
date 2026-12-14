package com.asterion.control;

import android.app.AlertDialog;
import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;

/** Inert owner-edited text with a native exact-source patch, not an HTML,
 * script, JSON or formula executor. Export still needs the document picker. */
final class AssistantTextEditor {
    private static final ThreadPoolExecutor WORK=new ThreadPoolExecutor(1,1,30,TimeUnit.SECONDS,
        new ArrayBlockingQueue<>(2),r->{Thread thread=new Thread(r,"Control text artifact");thread.setDaemon(true);return thread;});
    static {WORK.allowCoreThreadTimeOut(true);}
    static void open(Context context,AssistantArtifact artifact,Consumer<AssistantArtifact> export,int text,int muted){
        String original;
        try{original=artifact.inertText();}
        catch(RuntimeException invalid){new AlertDialog.Builder(context).setMessage("Exact UTF-8 text preview unavailable.").setPositiveButton("Close",null).show();return;}
        LinearLayout outer=DesignSystem.vertical(context);
        outer.setPadding(16,12,16,12);
        TextView notice=DesignSystem.text(context,"Literal UTF-8 source. Edited bytes must match your text before export. Nothing is executed.",13,muted,false);
        outer.addView(notice);
        EditText editor=new EditText(context);
        editor.setSaveEnabled(false);editor.setFreezesText(false);
        editor.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        editor.setTypeface(android.graphics.Typeface.MONOSPACE);editor.setTextColor(text);editor.setGravity(android.view.Gravity.TOP);
        editor.setMinLines(6);editor.setMaxLines(14);
        editor.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(AssistantTextPatch.MAX_BYTES)});
        editor.setText(original);outer.addView(editor,new LinearLayout.LayoutParams(-1,-2));
        AlertDialog dialog=new AlertDialog.Builder(context).setTitle("Edit "+artifact.filename).setView(outer)
            .setNegativeButton("Close",null).setPositiveButton("Save edited file",null).create();
        Handler ui=new Handler(Looper.getMainLooper());
        boolean[] closed={false},busy={false};
        dialog.setOnDismissListener(d->{closed[0]=true;editor.setText("");});
        dialog.show();
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(closed[0]||busy[0])return;
            String revised=editor.getText().toString();
            AssistantTextPatch.Patch patch;
            try{patch=AssistantTextPatch.between(original,revised);}
            catch(RuntimeException invalid){notice.setText(original.equals(revised)?"Make a change first.":"Text must be nonempty exact UTF-8 within the artifact extent.");return;}
            busy[0]=true;editor.setEnabled(false);dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(false);
            notice.setText("Verifying the exact source edit…");
            Runnable failure=()->{if(!closed[0]){busy[0]=false;editor.setEnabled(true);
                dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(true);notice.setText("The edited revision could not be verified. No file was written.");}};
            try{WORK.execute(()->{
                try{
                    JSONArray bytes=new JSONArray();byte[] raw=artifact.data();
                    try{for(byte value:raw)bytes.put(value&255);}finally{java.util.Arrays.fill(raw,(byte)0);}
                    JSONObject request=new JSONObject().put("schema","asterion.control.artifact-request/1")
                        .put("operation","artifact.text.edit").put("sourceId","assistant-answer-text")
                        .put("expectedSha256",artifact.sha256).put("format",artifact.mime).put("text",bytes)
                        .put("edits",new JSONArray().put(new JSONObject().put("start",patch.start()).put("end",patch.end())
                            .put("expected",patch.expected()).put("replacement",patch.replacement())));
                    JSONObject result=NativeControlKernel.callArtifactHost(request);
                    JSONObject pin=result.getJSONObject("source");
                    if(!"asterion.control.text-result/1".equals(result.getString("schema"))||
                        !"artifact.text.edit".equals(result.getString("operation"))||
                        !artifact.sha256.equals(pin.getString("sha256"))||!artifact.mime.equals(result.getString("format"))||
                        !Boolean.FALSE.equals(pin.opt("authorityGranted"))||!Boolean.FALSE.equals(result.opt("executesContent"))||
                        !Boolean.TRUE.equals(result.opt("complete"))||!Boolean.TRUE.equals(result.opt("changed")))
                        throw new SecurityException("Text result does not match the source");
                    JSONArray edited=result.getJSONArray("editedBytes");
                    if(edited.length()<=0||edited.length()>AssistantTextPatch.MAX_BYTES)throw new SecurityException("Edited extent");
                    byte[] data=new byte[edited.length()];
                    try{
                        for(int i=0;i<data.length;i++){Object n=edited.get(i);if(!(n instanceof Integer)||((Integer)n)<0||((Integer)n)>255)
                            throw new SecurityException("Invalid edited byte");data[i]=(byte)(int)(Integer)n;}
                        AssistantArtifact next=AssistantArtifact.editedText(artifact,data,result.getString("editedSha256"),revised);
                        ui.post(()->{if(closed[0])return;dialog.dismiss();export.accept(next);});
                    }finally{java.util.Arrays.fill(data,(byte)0);}
                }catch(Exception|LinkageError invalid){ui.post(failure);}
            });}catch(RuntimeException rejected){failure.run();}
        });
    }
}
