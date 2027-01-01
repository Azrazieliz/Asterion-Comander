package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.WindowManager;
import android.widget.ScrollView;
import android.widget.TextView;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Exact owner-selected source snapshots for the active Elysium embodiment.
 * No document URI or grant is persisted; no source is admitted until the
 * owner sees and confirms the selected source. */
public final class ElysiumSourceSelectionActivity extends Activity {
    private static final String TOKEN="asterion.elysium.source.selection",VOICE="voice",CHARACTER="character";
    record CharacterSelection(String original,boolean includeDisplayedRepresentation,Uri persistentReference){}
    private record Pending(String kind,BooleanSupplier current,Consumer<ElysiumVoiceCandidate> voice,Consumer<CharacterSelection> character,ElysiumFloatingCharacter.ReviewedPresentation displayed){}
    private static final ConcurrentHashMap<String,Pending> requests=new ConcurrentHashMap<>();
    private String token;private volatile String profile;private volatile Uri voiceProfileUri;
    private volatile Pending pending;
    private static final int FIRST=71,CALIBRATION=72;
    static String chooseVoice(Context context,BooleanSupplier current,Consumer<ElysiumVoiceCandidate> receiver){return choose(context,new Pending(VOICE,current,receiver,null,null));}
    static String chooseCharacter(Context context,BooleanSupplier current,ElysiumFloatingCharacter.ReviewedPresentation displayed,Consumer<CharacterSelection> receiver){return choose(context,new Pending(CHARACTER,current,null,receiver,displayed));}
    private static String choose(Context context,Pending pending){
        if(!pending.current().getAsBoolean())return null;
        String token=UUID.randomUUID().toString();requests.put(token,pending);
        try{context.startActivity(new Intent(context,ElysiumSourceSelectionActivity.class).putExtra(TOKEN,token).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));return token;}
        catch(RuntimeException denied){requests.remove(token);return null;}
    }
    static void retire(String token){if(token!=null)requests.remove(token);}
    private boolean current(){return token!=null&&pending!=null&&requests.get(token)==pending&&pending.current().getAsBoolean()&&!isFinishing();}
    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);
        token=getIntent().getStringExtra(TOKEN);pending=token==null?null:requests.get(token);
        // No retained source bodies or source chooser are restored following
        // process death/rotation. The owner can reopen the exact live lease.
        if(saved!=null||!current()){finish();return;}
        pick(FIRST);
    }
    private void pick(int stage){
        try{
            Intent i=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE);
            i.putExtra(Intent.EXTRA_MIME_TYPES,CHARACTER.equals(pending.kind())?new String[]{"text/plain","text/markdown","application/json"}:new String[]{"application/json","text/plain"});
            i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);startActivityForResult(i,stage);
        }catch(RuntimeException unavailable){fail("The local source picker is unavailable.");}
    }
    @Override protected void onActivityResult(int requestCode,int resultCode,Intent data){
        super.onActivityResult(requestCode,resultCode,data);
        if(!current()||resultCode!=RESULT_OK||data==null||data.getData()==null){finish();return;}
        Uri uri=data.getData();boolean character=CHARACTER.equals(pending.kind());
        new Thread(()->{
            try{
                long available=ProjectSourceText.availableHeap()/16;
                long maximum=Math.min(character?Math.max(1,available):Math.min(800_000L,available),Integer.MAX_VALUE-8L);
                String source=readExact(uri,maximum);
                if(character){runOnUiThread(()->reviewCharacter(source,uri));return;}
                if(requestCode==FIRST&&"asterion.control.original-source-relative-prosody/1".equals(ElysiumVoiceCandidate.schema(source))){
                    runOnUiThread(()->{if(!current()){finish();return;}profile=source;voiceProfileUri=uri;new AlertDialog.Builder(this).setTitle("Independent calibration required")
                        .setMessage("Select the independently measured calibration file for this exact generic prosody profile. The profile is not a character voice.").setNegativeButton("Cancel",(d,i)->finish()).setPositiveButton("Select calibration",(d,i)->pick(CALIBRATION)).setOnCancelListener(d->finish()).show();});return;
                }
                ElysiumVoiceCandidate selected=requestCode==CALIBRATION?ElysiumVoiceCandidate.prosody(profile,source):ElysiumVoiceCandidate.articulation(source);
                selected.bindSelectedDocumentOrigins(requestCode==CALIBRATION?voiceProfileUri:null,requestCode==CALIBRATION?uri:null,requestCode==CALIBRATION?null:uri);
                runOnUiThread(()->reviewVoice(selected));
            }catch(Exception|OutOfMemoryError unavailable){runOnUiThread(()->fail("This exact source could not be admitted. Select its original native artifact or a UTF-8 character description."));}
        },"Elysium reviewed source selection").start();
    }
    private static final class EphemeralBuffer extends ByteArrayOutputStream{
        @Override public void close(){java.util.Arrays.fill(buf,(byte)0);reset();}
    }
    private String readExact(Uri uri,long maximum)throws Exception{
        if(maximum<1)throw new ProjectSourceText.ResourceLimit("source selection memory unavailable");
        if(!"content".equals(uri.getScheme()))throw new SecurityException("an explicitly selected document provider source is required");
        try(InputStream in=getContentResolver().openInputStream(uri);EphemeralBuffer out=new EphemeralBuffer()){
            if(in==null)throw new SecurityException("source unavailable");byte[] buffer=new byte[16384];
            try{for(int n;(n=in.read(buffer))>=0;){if(n==0)continue;if(!current()||(long)out.size()+n>maximum)throw new ProjectSourceText.ResourceLimit("source selection exceeds current physical grant");out.write(buffer,0,n);}
                byte[] original=out.toByteArray();try{return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(original)).toString();}
                finally{java.util.Arrays.fill(original,(byte)0);}
            }finally{java.util.Arrays.fill(buffer,(byte)0);}
        }
    }
    private void reviewVoice(ElysiumVoiceCandidate selected){
        if(!current()){selected.close();finish();return;}
        String calibration=selected.independentCalibrationPin();
        AlertDialog confirm=new AlertDialog.Builder(this).setTitle("Use this generic synthesis candidate?")
            .setMessage(selected.label()+"\n\nExact source SHA-256: "+selected.sourcePin()+(calibration==null?"":"\nIndependent calibration SHA-256: "+calibration)+"\n\nApplies only to this live Elysium voice dialogue. No character or human-speaker identity, quality qualification, training, or lasting model activation.")
            .setNegativeButton("Cancel",(d,i)->{selected.close();finish();}).setPositiveButton("Use source",(d,i)->{
                if(current()){Pending target=requests.remove(token);if(target!=null)target.voice().accept(selected);else selected.close();}else selected.close();finish();
            }).setOnCancelListener(d->{selected.close();finish();}).create();confirm.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);confirm.show();
    }
    private void reviewCharacter(String original,Uri uri){
        if(!current()||original.isBlank()){finish();return;}
        TextView prose=new TextView(this);prose.setPadding(24,16,24,16);prose.setTextIsSelectable(true);prose.setText(original);ScrollView scroll=new ScrollView(this);
        android.widget.LinearLayout content=new android.widget.LinearLayout(this);content.setOrientation(android.widget.LinearLayout.VERTICAL);
        android.widget.CheckBox bind=new android.widget.CheckBox(this);ElysiumFloatingCharacter.ReviewedPresentation displayed=pending.displayed();
        if(displayed!=null&&displayed.current().getAsBoolean()){
            bind.setText("Also include the exact currently displayed K01 representation: "+displayed.displayName()+" (revision "+displayed.revision()+")");bind.setChecked(false);content.addView(bind);
        }
        android.widget.CheckBox retain=new android.widget.CheckBox(this);if(ElysiumCharacterKnowledgeReference.hasExistingReadGrant(this,uri)){
            retain.setText("Remember only this exact character source reference for future Elysium conversations (no text or conversation history saved)");retain.setEnabled(displayed==null||bind.isChecked());retain.setChecked(false);content.addView(retain);bind.setOnCheckedChangeListener((button,checked)->{retain.setEnabled(checked);if(!checked)retain.setChecked(false);});
        }
        content.addView(prose);scroll.addView(content);
        AlertDialog confirm=new AlertDialog.Builder(this).setTitle("Use this character Knowledge source for this dialogue?")
            .setMessage("The full original text enters the same native Control intelligence as a reviewed, conditional description. It does not establish a real person or a speaker identity, change the core intelligence, grant actions, or persist this conversation.")
            .setView(scroll).setNegativeButton("Cancel",(d,i)->finish()).setPositiveButton("Use source",(d,i)->{
                if(current()){
                    if(bind.isChecked()&&(displayed==null||!displayed.current().getAsBoolean())){fail("The displayed character representation changed; select the source again.");return;}
                    Pending target=requests.remove(token);if(target!=null)target.character().accept(new CharacterSelection(original,bind.isChecked(),retain.isChecked()&&ElysiumCharacterKnowledgeReference.hasExistingReadGrant(this,uri)?uri:null));
                }finish();
            }).setOnCancelListener(d->finish()).create();confirm.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);confirm.show();
    }
    private void fail(String text){if(isFinishing())return;new AlertDialog.Builder(this).setTitle("Source not selected").setMessage(text).setPositiveButton("Close",(d,i)->finish()).setOnCancelListener(d->finish()).show();}
    @Override protected void onDestroy(){retire(token);profile=null;voiceProfileUri=null;pending=null;super.onDestroy();}
}
