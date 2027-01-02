package com.asterion.control;

import android.content.Context;
import android.os.Bundle;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

/** Actual AppBridge journal/dispatch policy with a controlled signed provider.
 * No phone, private data or actual paired credentials are used. */
public final class NexusPreferenceRecoveryHost {
    private static final String PKG=NexusPreferenceWire.PACKAGE,ACTION=NexusPreferenceWire.PREFIX+"statement";
    private static final String AUTH="123e4567-e89b-12d3-a456-426614174000";
    private static void check(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static class Receiver implements android.content.ContentResolver {
        final Map<String,JSONObject> receipts=new HashMap<>();
        final Map<String,String> payloads=new HashMap<>();
        int calls,applied,exactStatus;boolean interruptBefore,interruptAfter,wrongProof,unresolved,collision;
        private Bundle wrap(JSONObject row){Bundle out=new Bundle();out.putString("result_json",row.toString());return out;}
        public synchronized Bundle call(android.net.Uri uri,String method,String arg,Bundle extras){
            try{
                check(uri.value().equals("content://"+PKG+".asterion.bridge"),"Unexpected authority");
                if("asterion.v1.capabilities".equals(method))return wrap(new JSONObject().put("ok",true).put("package",PKG).put("pack_version",2)
                    .put("actions",new JSONArray().put(new JSONObject().put("name",ACTION).put("intent","preference.statement").put("module","preferences"))));
                String id=extras.getString("request_id","");
                if("asterion.v1.invoke".equals(method)){
                    calls++;check(ACTION.equals(extras.getString("action","")),"Wrong action");
                    String body=extras.getString("payload_json","");NexusPreferenceWire.requireMutation(ACTION,new JSONObject(body));
                    if(interruptBefore){interruptBefore=false;throw new IllegalStateException("Fixture disconnected before receiver admission");}
                    if(!receipts.containsKey(id)){
                        applied++;payloads.put(id,NexusLibraryProtocol.hash(body.getBytes(StandardCharsets.UTF_8)));
                        JSONObject result=new JSONObject().put("revision",8L);
                        receipts.put(id,new JSONObject().put("ok",true).put("status","completed").put("request_id",id).put("action",ACTION).put("package",PKG)
                            .put("preference_receipt",result).put("result_sha256",NexusLibraryProtocol.hash(result.toString().getBytes(StandardCharsets.UTF_8))));
                    }
                    if(interruptAfter){interruptAfter=false;throw new IllegalStateException("Fixture lost completed receipt after admission");}
                    return wrap(receipts.get(id));
                }
                check("asterion.v1.status".equals(method),"Unexpected partner method");
                String pin=extras.getString("payload_sha256","");boolean exact=!pin.isEmpty();if(exact)exactStatus++;
                JSONObject row=new JSONObject().put("ok",false).put("status","outcome_unknown").put("request_id",id).put("action",ACTION).put("package",PKG);
                if(collision&&exact)return wrap(row.put("status","request_id_collision"));
                if(unresolved)return wrap(row);
                if(receipts.containsKey(id)){
                    check(!exact||pin.equals(payloads.get(id)),"Receiver recovery changed original payload");return wrap(receipts.get(id));
                }
                if(exact){check(ACTION.equals(extras.getString("action","")),"Missing exact receiver action");
                    return wrap(row.put("status","not_found").put("preference_delivery_absent",true).put("payload_sha256",wrongProof?"f".repeat(64):pin));}
                return wrap(row);
            }catch(RuntimeException failure){throw failure;}catch(Exception invalid){throw new AssertionError(invalid);}
        }
    }
    private static JSONObject proposal(Context c,String id)throws Exception{
        return new JSONObject().put("package",PKG).put("action",ACTION).put("request_id",id)
            .put("expected_authority_revision",AppBridge.capabilities(c,PKG).getString("authority_revision"))
            .put("payload",new JSONObject().put("domain","audio").put("facet",new JSONObject().put("role","observed").put("key","genre").put("value","instrumental"))
                .put("score",0).put("observedAt",123L).put("expectedAuthority",AUTH).put("expectedRevision",7));
    }
    public static void main(String[] args)throws Exception{
        Context c=new Context();Receiver receiver=new Receiver();c.resolver=receiver;
        var p=c.getSharedPreferences("app_bridge_v1",0);p.edit().putString("approved:"+PKG,AppBridge.signer(c,PKG)).putString("approval_epoch:"+PKG,"fixture-approved").commit();
        String pin=AppBridge.approvedExternalIdentity(c,PKG);
        JSONObject first=proposal(c,"fixture-disconnect-before");receiver.interruptBefore=true;
        check("outcome_unknown".equals(AppBridge.resumeReviewedPreference(c,first,pin).opt("status"))&&receiver.applied==0,"First unknown admission manufactured effect");
        check(AppBridge.hasReviewedPreferenceJournal(c,first.getString("request_id"))&&
            AppBridge.reviewedPreferenceJournalCurrent(c,first.getString("request_id")),"Uncertain request journal was not durably admitted");
        // Fresh Context sharing only the retained preferences and externally owned
        // receiver: exercise the durable journal, not an in-memory proposal cache.
        Context reopened=new Context(){
            @Override public android.content.SharedPreferences getSharedPreferences(String name,int mode){return p;}
        };
        reopened.resolver=receiver;
        check("completed".equals(AppBridge.resumeReviewedPreference(reopened,first,pin).opt("status"))&&receiver.applied==1&&receiver.exactStatus==1,"Exact absent receiver did not recover after context recreation");
        int calls=receiver.calls;check("completed".equals(AppBridge.resumeReviewedPreference(c,first,pin).opt("status"))&&receiver.calls==calls,"Settled request replayed");
        JSONObject lost=proposal(c,"fixture-disconnect-after");receiver.interruptAfter=true;
        check("outcome_unknown".equals(AppBridge.resumeReviewedPreference(c,lost,pin).opt("status"))&&receiver.applied==2,"Lost receipt fixture not executed");
        calls=receiver.calls;check("completed".equals(AppBridge.resumeReviewedPreference(c,lost,pin).opt("status"))&&receiver.calls==calls&&receiver.applied==2,"Receiver-admitted answer replayed");
        JSONObject unresolved=proposal(c,"fixture-unproven-absence");receiver.interruptBefore=true;AppBridge.resumeReviewedPreference(c,unresolved,pin);
        calls=receiver.calls;
        JSONObject modified=new JSONObject(unresolved.toString());
        modified.getJSONObject("payload").put("score",1);
        try{AppBridge.resumeReviewedPreference(reopened,modified,pin);throw new AssertionError("Altered reviewed payload allowed");}catch(SecurityException expected){}
        check(receiver.calls==calls,"Altered reviewed payload replayed");
        receiver.unresolved=true;calls=receiver.calls;AppBridge.resumeReviewedPreference(c,unresolved,pin);check(receiver.calls==calls,"Uncertain status granted replay");receiver.unresolved=false;
        receiver.wrongProof=true;try{AppBridge.resumeReviewedPreference(c,unresolved,pin);throw new AssertionError("Wrong digest allowed");}catch(SecurityException expected){}check(receiver.calls==calls,"Wrong digest replayed");receiver.wrongProof=false;
        receiver.collision=true;check("request_id_collision".equals(AppBridge.resumeReviewedPreference(c,unresolved,pin).opt("status"))&&receiver.calls==calls,"Collision did not stop exact retry");receiver.collision=false;
        p.edit().putString("approval_epoch:"+PKG,"revoked-and-reapproved").commit();check(!AppBridge.reviewedPreferenceJournalCurrent(reopened,unresolved.getString("request_id")),"Revoked journal still current");try{AppBridge.resumeReviewedPreference(c,unresolved,pin);throw new AssertionError("Obsolete approval replayed");}catch(SecurityException expected){}check(receiver.calls==calls,"Revoked owner approval dispatched");
        System.out.println("Actual AppBridge exact preference recovery: absence, committed receipt, uncertain status, wrong digest, collision, revocation passed");System.exit(0);
    }
}
