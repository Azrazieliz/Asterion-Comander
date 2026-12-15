package com.asterion.control;

import android.content.ClipData;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.widget.Toast;
import java.util.HashSet;
import org.asterion.runtime.DocumentWorkspaceActivity;

/**
 * Control's private host for the staged Asterion Files SDK. WP09 retains its
 * own reader, copy-on-edit, revision checks, editor and verified Save As.
 * This boundary owns only explicit Storage Access Framework selections.
 */
public final class ControlFilesActivity extends DocumentWorkspaceActivity {
    private static final String FLOOR="control.files.nextPicker";
    private static final int FIRST=0x5000, LAST=0xffff;
    private static final int READ=Intent.FLAG_GRANT_READ_URI_PERMISSION,
        WRITE=Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
    private record Selection(int request,int sdkRequest,boolean output,boolean multiple){}
    private record Document(String provider,String id){}
    private int nextPicker=FIRST;
    private Selection pending;
    private static final int RUN_TYPED=0x1870;
    private ControlFilesRunDialog calculation;
    private ControlFilesRunDialog.Handoff rotating;
    // The SDK switches from the source URI to a private working file on
    // Edit a copy. Keep the original ineligible as a write target after that.
    private final HashSet<Document> originals=new HashSet<>();

    @Override public void onCreate(Bundle saved){
        // No incoming URI or caller-supplied privileges. Only an explicit
        // picker action from this Activity may open an external document.
        setIntent(new Intent(this,ControlFilesActivity.class));
        if(saved!=null)nextPicker=Math.max(FIRST,saved.getInt(FLOOR,FIRST));
        super.onCreate(saved);
        if(!NativeControlKernel.available()){
            notice("Asterion Files needs the native runtime.");finish();
        }else if(getLastNonConfigurationInstance() instanceof ControlFilesRunDialog.Handoff handoff){
            calculation=new ControlFilesRunDialog(this,null);
            if(!calculation.restore(handoff))retireCalculation();
        }
    }
    @Override protected void home(){
        super.home();setTitle("Asterion Files");
        action("Run a calculation",()->{
            if(isFinishing()||isDestroyed()||pending!=null||calculation!=null)return;
            calculation=new ControlFilesRunDialog(this,null);
            calculation.choose();
        });
        label("Choose a local package to run its supported calculations on this device. Nothing is sent to Nexus.");
        label("Originals open read-only. Edit a copy to keep a local working document. Save As exports a separate file, not a Nexus Library entry.");
    }
    @Override protected void onSaveInstanceState(Bundle out){
        super.onSaveInstanceState(out);
        // Never restore a pending SDK callback without its original session.
        out.putInt(FLOOR,nextPicker);
    }
    void chooseOperatorFile(ControlFilesRunDialog dialog){
        if(dialog!=calculation||pending!=null||isFinishing()||isDestroyed())return;
        startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*"),RUN_TYPED);
    }
    boolean canReadOperator(Uri uri){
        try{return !isFinishing()&&!isDestroyed()&&checked(uri,false)!=null;}
        catch(RuntimeException denied){return false;}
    }
    void forgetCalculation(ControlFilesRunDialog owner){if(calculation==owner)calculation=null;}
    private void retireCalculation(){
        if(calculation!=null){calculation.cancel();calculation=null;}
    }
    @Override protected void onStop(){
        rotating=isChangingConfigurations()&&!isFinishing()&&calculation!=null
            ?calculation.takeForm():null;
        retireCalculation();
        super.onStop();
    }
    @Override public Object onRetainNonConfigurationInstance(){
        ControlFilesRunDialog.Handoff handoff=rotating;rotating=null;
        return handoff;
    }
    private void notice(String message){Toast.makeText(this,message,Toast.LENGTH_LONG).show();}
    private void cancel(int request,String message){
        if(request!=RUN_TYPED)super.onActivityResult(request,RESULT_CANCELED,null);
        if(!isFinishing()&&!isDestroyed())notice(message);
    }

    /** Give each SDK picker a single-use Android result code. The SDK's
     * internal operation codes repeat and must never revive an old result. */
    @Override public void startActivityForResult(Intent choice,int request){
        boolean output=Intent.ACTION_CREATE_DOCUMENT.equals(choice.getAction());
        if(!output&&!Intent.ACTION_OPEN_DOCUMENT.equals(choice.getAction())){
            super.startActivityForResult(choice,request);return;
        }
        if(isFinishing()||isDestroyed())return;
        if(pending!=null||nextPicker>LAST){
            cancel(request,pending!=null?"Finish the current file selection first.":"Reopen Files to choose another document.");
            return;
        }
        retireCalculation();
        boolean multiple=!output&&choice.getBooleanExtra(Intent.EXTRA_ALLOW_MULTIPLE,false);
        Selection selection=new Selection(nextPicker++,request,output,multiple);
        pending=selection;
        choice.addCategory(Intent.CATEGORY_OPENABLE).setFlags(output?READ|WRITE:READ);
        try{super.startActivityForResult(choice,selection.request());}
        catch(RuntimeException unavailable){
            pending=null;cancel(request,"The document picker is unavailable.");
        }
    }
    private Document checked(Uri uri,boolean output){
        int access=output?READ|WRITE:READ;
        if(uri==null||!"content".equals(uri.getScheme())||uri.getAuthority()==null||uri.getAuthority().isBlank()
                ||!DocumentsContract.isDocumentUri(this,uri)
                ||checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),access)
                    !=PackageManager.PERMISSION_GRANTED)return null;
        String id=DocumentsContract.getDocumentId(uri);
        if(id==null||id.isEmpty())return null;
        Document doc=new Document(uri.getAuthority(),id);
        return output&&originals.contains(doc)?null:doc;
    }
    private Intent admitted(Selection selection,Intent data){
        if(data==null)return null;
        Uri direct=data.getData();
        ClipData clips=data.getClipData();
        int count=clips==null?1:clips.getItemCount();
        if(count<1||(!selection.multiple()&&count!=1))return null;
        HashSet<Document> inputs=new HashSet<>();
        ClipData accepted=null;
        Uri first=null;
        for(int i=0;i<count;i++){
            Uri uri=clips==null?direct:clips.getItemAt(i).getUri();
            if(i==0&&direct!=null&&!direct.equals(uri))return null;
            Document doc=checked(uri,selection.output());
            if(doc==null||!inputs.add(doc))return null;
            if(i==0)first=uri;
            if(count>1){
                if(i==0)accepted=ClipData.newRawUri("Document",uri);
                else accepted.addItem(new ClipData.Item(uri));
            }
        }
        Intent clean=new Intent();
        if(accepted!=null)clean.setClipData(accepted);else clean.setData(first);
        if(!selection.output())originals.addAll(inputs);
        return clean;
    }
    @Override protected void onActivityResult(int request,int result,Intent data){
        Selection selection=pending;
        if(selection==null||selection.request()!=request||isFinishing()||isDestroyed())return;
        pending=null;
        if(result!=RESULT_OK){
            if(selection.sdkRequest()!=RUN_TYPED)super.onActivityResult(selection.sdkRequest(),RESULT_CANCELED,null);
            return;
        }
        Intent checked=null;
        try{checked=admitted(selection,data);}catch(RuntimeException malformed){ /* Provider changed or was revoked. */ }
        if(checked==null){
            cancel(selection.sdkRequest(),selection.output()
                ?"Choose a new document with read and write access. Control did not write the file."
                :"Choose a readable document using the system picker.");
            return;
        }
        if(selection.sdkRequest()==RUN_TYPED){
            calculation=new ControlFilesRunDialog(this,checked.getData());
            calculation.open();
        }else super.onActivityResult(selection.sdkRequest(),RESULT_OK,checked);
    }
}
