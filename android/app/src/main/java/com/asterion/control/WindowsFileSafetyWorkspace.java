package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.SharedPreferences;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** Owner-selected existing Windows scanner. No local competing antivirus,
 * file transfer, execution, quarantine or restore authority is granted here. */
final class WindowsFileSafetyWorkspace {
    interface Scan {JSONObject request(String path,String profile)throws Exception;}
    static record Receipt(String heading,String detail){}
    interface Rpc {JSONObject request(String method,String path,JSONObject body)throws Exception;}
    static record DurableReceipt(String fingerprint,String phase,boolean stop,boolean verified,boolean metadataMatches,JSONObject result){
        boolean active(){return Set.of("claimed","recording","running","waiting").contains(phase);}
    }
    private static final String SCANS="/api/v1/phone/file-safety/scans";
    private static final String ID="id",PAIR="pair",PATH="path",PROFILE="profile",FINGERPRINT="fingerprint",CANCEL="cancel";

    private final Activity owner;
    private final Executor browseWorker,scanWorker;
    private final BooleanSupplier current;
    private final WindowsFilePicker.Browse browse;
    private final Scan scan;
    private final SharedPreferences retained;
    private final String pairingPin;
    private final BooleanSupplier durableCurrent,reverse;
    private final Rpc rpc;
    private DurableReceipt durableReceipt;
    private android.widget.Button check,cancel,clear;

    private AlertDialog dialog;
    private TextView status;
    private android.widget.Button select,evidence;
    private boolean busy;
    private String summary="Choose an authorized file and review its actual scanner result. No files are modified.";
    private JSONObject lastReceipt;

    WindowsFileSafetyWorkspace(Activity owner,Executor browseWorker,Executor scanWorker,BooleanSupplier current,WindowsFilePicker.Browse browse,Scan scan,
        SharedPreferences retained,String pairingPin,BooleanSupplier durableCurrent,BooleanSupplier reverse,Rpc rpc){
        this.owner=owner;this.browseWorker=browseWorker;this.scanWorker=scanWorker;this.current=current;this.browse=browse;this.scan=scan;
        this.retained=retained;this.pairingPin=pairingPin;this.durableCurrent=durableCurrent;this.reverse=reverse;this.rpc=rpc;
    }
    String pairingPin(){return pairingPin;}
    private String retainedId(){return retained.getString(ID,"");}
    private boolean retainedMatches(String id){return id.matches("[a-f0-9]{32}")&&id.equals(retainedId())&&pairingPin.equals(retained.getString(PAIR,""))&&durableCurrent.getAsBoolean();}
    static DurableReceipt durableReview(JSONObject value,String id,String profile,String expectedFingerprint){
        if(value==null||!id.matches("[a-f0-9]{32}")||!validProfile(profile)||!id.equals(value.opt("id"))||
            !"windows_security_scan".equals(value.opt("kind"))||!profile.equals(value.opt("requested_profile"))||
            !Boolean.FALSE.equals(value.opt("replay_allowed"))||!(value.opt("stop_requested") instanceof Boolean stop)||
            !(value.opt("result_verified") instanceof Boolean verified)||!(value.opt("source_metadata_matches") instanceof Boolean metadata)||
            !(value.opt("request_fingerprint") instanceof String fingerprint)||!fingerprint.matches("[a-f0-9]{64}")||
            (!expectedFingerprint.isEmpty()&&!expectedFingerprint.equals(fingerprint))||
            !(value.opt("phase") instanceof String phase)||!Set.of("claimed","recording","running","waiting","finished","failed","cancelled","outcome_unknown").contains(phase))
            throw new IllegalArgumentException("Invalid retained scan identity");
        JSONObject result=value.optJSONObject("result");
        if(verified!="finished".equals(phase)||verified&&(stop||result==null)||(!verified&&value.opt("result")!=JSONObject.NULL))
            throw new IllegalArgumentException("Invalid retained scanner outcome");
        if(verified)review(result,profile);
        return new DurableReceipt(fingerprint,phase,stop,verified,metadata,result);
    }

    private boolean visible(){return !owner.isFinishing()&&!owner.isDestroyed();}
    private boolean available(){return visible()&&current.getAsBoolean();}
    static boolean validPath(String value){
        return value!=null&&!value.isBlank()&&value.length()<=2048&&value.codePoints().noneMatch(code->Character.isISOControl(code)||code>=0xd800&&code<=0xdfff);
    }
    static boolean validProfile(String value){return Set.of("auto","quick","standard","deep").contains(value==null?"":value);}
    private static long integer(JSONObject row,String key){
        Object raw=row.opt(key);
        return raw instanceof Integer||raw instanceof Long?((Number)raw).longValue():-1;
    }
    static Receipt review(JSONObject value,String requestedProfile){
        if(value==null||!validProfile(requestedProfile))throw new IllegalArgumentException("Invalid scanner receipt");
        if(Boolean.FALSE.equals(value.opt("ok"))){
            return switch(value.optString("reason")){
                case "file_too_large" -> new Receipt("Scan not completed","The file exceeds the worker's supported scan size. No safety verdict established.");
                case "file_changed_during_scan" -> new Receipt("Scan not completed","The source changed during inspection. No stable file verdict established.");
                default -> new Receipt("Scan not confirmed","The worker did not report a completed scan. No safety verdict established.");
            };
        }
        String profile=value.optString("profile"),verdict=value.optString("verdict"),engine=value.optString("antivirus"),
            hash=value.optString("file_sha256"),type=value.optString("detected_type");
        long size=integer(value,"size");
        JSONArray findings=value.optJSONArray("findings");
        if(!Boolean.TRUE.equals(value.opt("ok"))||!Set.of("quick","standard","deep").contains(profile)||
            (!"auto".equals(requestedProfile)&&!requestedProfile.equals(profile))||
            !hash.matches("[a-f0-9]{64}")||size<0||!type.matches("[a-z_]{1,80}")||
            !Set.of("not_available","malware_detected","scanned_no_signature","scanner_error").contains(engine)||
            !"read_only_static_and_optional_local_signature".equals(value.opt("coverage"))||
            !Boolean.FALSE.equals(value.opt("cloud_upload"))||!Boolean.FALSE.equals(value.opt("safe_guarantee"))||
            findings==null||findings.length()>2000)throw new IllegalArgumentException("Invalid scanner receipt");
        ArrayList<String> details=new ArrayList<>();boolean signature=false;
        for(int i=0;i<findings.length();i++){
            if(!(findings.opt(i) instanceof String finding)||!finding.matches("[a-z0-9_]{1,120}"))
                throw new IllegalArgumentException("Invalid finding");
            if("antivirus_signature_match".equals(finding))signature=true;
            details.add(finding.replace('_',' '));
        }
        String heading=switch(verdict){
            case "malicious" -> {
                if(!signature||!"malware_detected".equals(engine))throw new IllegalArgumentException("Unreconciled signature verdict");
                yield "Malicious signature detected";
            }
            case "suspicious" -> {
                if(details.isEmpty()||signature||"malware_detected".equals(engine))throw new IllegalArgumentException("Unreconciled findings");
                yield "Suspicious findings";
            }
            case "incomplete" -> {
                if(!details.isEmpty()||"quick".equals(profile)||"scanned_no_signature".equals(engine)||"malware_detected".equals(engine))throw new IllegalArgumentException("Unreconciled incomplete scan");
                yield "Incomplete scan coverage";
            }
            case "no_known_threat_detected" -> {
                if(!details.isEmpty()||"malware_detected".equals(engine)||(!"quick".equals(profile)&&!"scanned_no_signature".equals(engine)))
                    throw new IllegalArgumentException("Unreconciled no-known-threat verdict");
                yield "No known threat detected";
            }
            default -> throw new IllegalArgumentException("Unknown scanner verdict");
        };
        String detail="Profile: "+profile+"\nDetected type: "+type.replace('_',' ')+"\nSize: "+size+" bytes\nSHA-256: "+hash+
            "\nLocal signature engine: "+engine.replace('_',' ')+"\nCoverage: read-only static inspection and optional installed local signatures."+
            (details.isEmpty()?"\nNo structural findings reported.":"\n\nFindings:\n• "+String.join("\n• ",details))+
            "\n\nThis result does not guarantee safety. No cloud upload or file change is authorized.";
        return new Receipt(heading,detail);
    }
    private int dp(int value){return DesignSystem.dp(owner,value);}
    void open(){
        if(!available())return;
        if(dialog!=null&&dialog.isShowing()){refresh();return;}
        LinearLayout form=DesignSystem.vertical(owner);form.setPadding(dp(18),dp(10),dp(18),dp(10));
        status=DesignSystem.text(owner,"",14,DesignSystem.TEXT,false);status.setTextIsSelectable(true);form.addView(status);
        select=new android.widget.Button(owner);select.setAllCaps(false);select.setText("Choose Windows file");
        select.setOnClickListener(v->choose());form.addView(select);
        evidence=new android.widget.Button(owner);evidence.setAllCaps(false);evidence.setText("View exact scan receipt");
        evidence.setOnClickListener(v->showEvidence());form.addView(evidence);
        check=new android.widget.Button(owner);check.setAllCaps(false);check.setText("Check retained scan");check.setOnClickListener(v->readRetained());form.addView(check);
        cancel=new android.widget.Button(owner);cancel.setAllCaps(false);cancel.setText("Request cancellation");cancel.setOnClickListener(v->confirmCancel());form.addView(cancel);
        clear=new android.widget.Button(owner);clear.setAllCaps(false);clear.setText("Clear local scan monitor");clear.setOnClickListener(v->confirmClear());form.addView(clear);
        if(!retainedId().isEmpty()&&durableReceipt==null&&!busy)summary="A retained Windows scan is available. Check the original request; no scan is automatically resubmitted.";

        android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.addView(form);
        AlertDialog sheet=new AlertDialog.Builder(owner).setTitle("Windows file safety").setView(scroll).setPositiveButton("Close",null).create();
        dialog=sheet;sheet.setOnDismissListener(d->{if(dialog==sheet)dialog=null;});sheet.show();refresh();
    }
    private void refresh(){
        if(!visible()||dialog==null||!dialog.isShowing())return;
        boolean hasRetained=!retainedId().isEmpty(),matches=retainedMatches(retainedId());
        status.setText(hasRetained&&!matches?"Original retained scan pairing or route is unavailable. Reconnect to review it; clearing the local monitor does not cancel the original scan.":summary);
        select.setEnabled(!busy&&available()&&!hasRetained&&(!reverse.getAsBoolean()||durableCurrent.getAsBoolean()));
        evidence.setEnabled(!busy&&available()&&lastReceipt!=null&&(!hasRetained||matches));
        check.setVisibility(hasRetained?android.view.View.VISIBLE:android.view.View.GONE);
        cancel.setVisibility(hasRetained?android.view.View.VISIBLE:android.view.View.GONE);
        clear.setVisibility(hasRetained?android.view.View.VISIBLE:android.view.View.GONE);
        check.setEnabled(!busy&&matches);
        cancel.setEnabled(!busy&&matches&&durableReceipt!=null&&durableReceipt.active()&&!durableReceipt.stop()&&!retained.getBoolean(CANCEL,false));
        clear.setEnabled(!busy&&hasRetained);
    }
    private void choose(){
        if(!available()||busy||!retainedId().isEmpty())return;
        if(dialog!=null)dialog.dismiss();
        WindowsFilePicker.show(owner,browseWorker,()->available()&&!busy,browse,WindowsFilePicker.Mode.FILE,
            paths->{if(paths.size()==1&&validPath(paths.get(0)))profile(paths.get(0));},
            this::manual);
    }
    private void manual(){
        if(!available()||busy)return;
        EditText path=new EditText(owner);path.setSingleLine(true);path.setHint("Authorized Windows file path");path.setSaveEnabled(false);
        new AlertDialog.Builder(owner).setTitle("Choose Windows file").setView(path)
            .setPositiveButton("Review scan",(d,w)->{
                String value=path.getText().toString().trim();if(validPath(value))profile(value);else open();
            }).setNegativeButton("Cancel",(d,w)->open()).show();
    }
    private void profile(String path){
        if(!available()||busy||!validPath(path))return;
        String[] profiles={"auto","quick","standard","deep"};
        new AlertDialog.Builder(owner).setTitle("Inspect this file")
            .setItems(new String[]{"Automatic profile","Quick static inspection","Standard scan","Deep scan"},(d,i)->{
                if(!available()||busy||i<0||i>=profiles.length)return;
                String selected=profiles[i];
                new AlertDialog.Builder(owner).setTitle("Scan this Windows file?")
                    .setMessage(path+"\nProfile: "+selected+"\n\nRead-only inspection on the paired Windows worker. Optional installed local antivirus; no upload, execution, quarantine or deletion. The scan can take time.")
                    .setPositiveButton("Scan",(x,y)->start(path,selected)).setNegativeButton("Cancel",(x,y)->open()).show();
            }).setNegativeButton("Cancel",(d,w)->open()).show();
    }
    private void showEvidence(){
        if(!available()||busy||lastReceipt==null||(!retainedId().isEmpty()&&!retainedMatches(retainedId())))return;
        try{
            TextView detail=DesignSystem.text(owner,lastReceipt.toString(2),12,DesignSystem.TEXT,false);
            detail.setTextIsSelectable(true);android.widget.ScrollView scroll=new android.widget.ScrollView(owner);scroll.addView(detail);
            new AlertDialog.Builder(owner).setTitle("Exact Windows scanner receipt").setView(scroll).setPositiveButton("Close",null).show();
        }catch(Exception invalid){}
    }
    private void start(String path,String profile){
        if(!available()||busy||!retainedId().isEmpty()||!validPath(path)||!validProfile(profile))return;
        if(reverse.getAsBoolean()){startDurable(path,profile);return;}
        busy=true;lastReceipt=null;summary="Waiting for the scanner on the original paired Windows worker. Closing this view does not cancel the read-only request.";
        open();
        try{scanWorker.execute(()->{
            try{
                if(!available())throw new SecurityException("Original route unavailable");
                JSONObject result=scan.request(path,profile);Receipt receipt=review(result,profile);
                owner.runOnUiThread(()->{
                    busy=false;
                    if(!available()){summary="Original pairing or route changed. No scan result was accepted.";refresh();return;}
                    lastReceipt=result;summary=receipt.heading()+"\n\n"+path+"\n\n"+receipt.detail();refresh();
                });
            }catch(Exception failure){owner.runOnUiThread(()->{
                busy=false;summary="Windows scan not confirmed. No verdict is established and no file change was requested. Do not retry until you intend another scan.";refresh();
            });}
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){
            busy=false;summary="Scan could not be started.";refresh();
        }
    }
    private void startDurable(String path,String profile){
        if(!durableCurrent.getAsBoolean()||!retainedId().isEmpty())return;
        String id=java.util.UUID.randomUUID().toString().replace("-","");
        // Persist the exact reviewed request before dispatch. No retry path
        // ever dispatches POST again, including after process death or lost ACK.
        if(!retained.edit().putString(ID,id).putString(PAIR,pairingPin).putString(PATH,path)
          .putString(PROFILE,profile).remove(FINGERPRINT).remove(CANCEL).commit()){
            summary="The selected scan could not be retained. No request submitted.";open();return;
        }
        try{durableExchange(id,"POST",SCANS,new JSONObject().put("request_id",id).put("path",path).put("profile",profile));}
        catch(Exception failure){summary="Scan submission unknown. Check the retained request without replaying it.";open();}
    }
    private void readRetained(){
        String id=retainedId();
        if(!available()||busy||!retainedMatches(id))return;
        durableExchange(id,"GET",SCANS+"/"+id,null);
    }
    private void confirmCancel(){
        String id=retainedId();
        DurableReceipt receipt=durableReceipt;
        if(!available()||busy||!retainedMatches(id)||receipt==null||!receipt.active()||receipt.stop()||retained.getBoolean(CANCEL,false))return;
        new AlertDialog.Builder(owner).setTitle("Request cancellation of this scan?")
          .setMessage("Stop only the selected read-only scan. Its final outcome must still be checked. No file is deleted or modified.")
          .setPositiveButton("Request cancellation",(d,w)->{
              if(!available()||busy||!retainedMatches(id)||durableReceipt!=receipt||retained.getBoolean(CANCEL,false))return;
              if(!retained.edit().putBoolean(CANCEL,true).commit())return;
              try{durableExchange(id,"POST",SCANS+"/"+id+"/cancel",new JSONObject().put("request_fingerprint",receipt.fingerprint()));}
              catch(Exception ignored){summary="Cancellation not confirmed. Check the same retained request; do not replay cancellation.";refresh();}
          }).setNegativeButton("Keep scanning",null).show();
    }
    private void confirmClear(){
        String id=retainedId();
        if(busy||id.isEmpty())return;
        new AlertDialog.Builder(owner).setTitle("Clear local scan monitor?")
          .setMessage("This forgets the local receipt only. It does not cancel or replay a Windows scan; an unverified request may still be running.")
          .setPositiveButton("Clear local monitor",(d,w)->{
              if(busy||!id.equals(retainedId()))return;
              if(!retained.edit().remove(ID).remove(PAIR).remove(PATH).remove(PROFILE).remove(FINGERPRINT).remove(CANCEL).commit())return;
              durableReceipt=null;lastReceipt=null;
              summary="Local scan monitor cleared. No remote action was requested.";refresh();
          }).setNegativeButton("Keep monitor",null).show();
    }
    private void durableExchange(String id,String method,String route,JSONObject body){
        if(busy||!retainedMatches(id))return;
        String profile=retained.getString(PROFILE,""),source=retained.getString(PATH,""),pin=retained.getString(FINGERPRINT,"");
        busy=true;lastReceipt=null;summary="Checking original retained scan "+id+"…";open();
        try{scanWorker.execute(()->{
            try{
                if(!available()||!retainedMatches(id))throw new SecurityException("Original scan scope unavailable");
                JSONObject result=rpc.request(method,route,body);
                DurableReceipt receipt=durableReview(result,id,profile,pin);
                owner.runOnUiThread(()->{
                    busy=false;
                    if(!available()||!retainedMatches(id)){durableReceipt=null;refresh();return;}
                    if(!retained.edit().putString(FINGERPRINT,receipt.fingerprint()).commit()){
                        durableReceipt=null;summary="Original receipt could not be durably retained. No verdict accepted.";refresh();return;
                    }
                    durableReceipt=receipt;lastReceipt=result;
                    if(receipt.verified()){
                        Receipt report=review(receipt.result(),profile);
                        summary=report.heading()+"\n\n"+source+"\n\n"+report.detail()+"\n\n"+
                            (receipt.metadataMatches()?"Historical result for the original scanned bytes; matching source metadata is not fresh content verification.":"Historical result only: current source metadata no longer matches the original scanned file.");
                    }else{
                        summary="Original scan "+id+"\n"+source+"\nProfile: "+profile+"\nState: "+receipt.phase()+
                            (receipt.stop()?" · cancellation requested":"")+"\nNo verified scanner verdict. Check the retained request; submission will not be replayed.";
                    }
                    refresh();
                });
            }catch(Exception failure){owner.runOnUiThread(()->{
                busy=false;durableReceipt=null;lastReceipt=null;
                summary="Original scan outcome not confirmed. Check the retained request; no automatic replay and no safety verdict.";refresh();
            });}
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){
            busy=false;durableReceipt=null;summary="Original request retained; unable to check it. No verdict confirmed.";refresh();
        }
    }

}
