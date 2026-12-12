package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** The real normalized synthetic worker rows arrive on stdin, not via a second protocol mock. */
public final class TransferPublicationContinuityTest {
    private static void rejectHint(JSONObject row,String id,String key,Object value)throws Exception{
        JSONObject changed=new JSONObject(row.toString()).put(key,value);
        var file=TransferReceiptCodec.single(changed,id,"pc_to_phone");
        if(file!=null&&(file.awaitingPublication||file.recoveryBound||file.publication!=null))
            throw new AssertionError("Invalid publication evidence accepted: "+key);
    }
    public static void main(String[] args)throws Exception{
        String id=args[0];
        JSONArray rows=TransferReceiptCodec.read(System.in).getJSONArray("rows");
        if(rows.length()!=3)throw new AssertionError("Expected verifying, publishing and final receipts");
        JSONObject first=rows.getJSONObject(0);
        rejectHint(first,id,"android_publication_phase",null); // Historical status, no fresh read.
        rejectHint(first,id,"android_publication_phase","completed");
        rejectHint(first,id,"android_publication_phase",Boolean.TRUE);
        rejectHint(first,id,"source","unknown");
        rejectHint(first,id,"worker_active",true);
        rejectHint(first,id,"bytes_sent",3);
        rejectHint(first,id,"direction","phone_to_pc");
        rejectHint(first,id,"android_name","../test.txt");
        rejectHint(first,id,"phone_transfer_id",0);
        rejectHint(first,id,"expected_sha256","b".repeat(64));
        rejectHint(first,id,"cancellation_requested","false");
        rejectHint(first,id,"publication_pending",true);
        rejectHint(first,id,"result",new JSONObject());
        rejectHint(rows.getJSONObject(2),id,"android_publication_phase","publishing");
        var window=new TransferCapacityPolicy.PollWindow(id,false);
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);
            var file=TransferReceiptCodec.single(row,id,"pc_to_phone");
            if(file==null)throw new AssertionError("Worker receipt rejected at "+i);
            if(i==1){
                window=new TransferCapacityPolicy.PollWindow(id,true,window.checkpoint(id));
                if(window.observe("completed",false,"pc_to_phone",null,4,4,"b".repeat(64))
                        !=TransferCapacityPolicy.Observation.CONFLICT)
                    throw new AssertionError("Final digest changed during Android publication");
            }
            window.chargeRead();
            var observation=window.observe(row.getString("state"),row.get("worker_active"),file.direction,
                null,row.get("bytes_sent"),row.get("size"),file.digest,file.awaitingPublication);
            var expected=i<2?TransferCapacityPolicy.Observation.AWAITING_PUBLICATION:TransferCapacityPolicy.Observation.CURRENT;
            if(observation!=expected||!window.readOnly()||window.spentAttempts()!=i+1)
                throw new AssertionError("A status alone cannot renew progress");
            if(i<2){
                if(!file.awaitingPublication||file.recoveryBound||file.publication!=null)
                    throw new AssertionError("Provisional Android publication lost or treated as resumable");
            }else if(file.awaitingPublication||file.publication==null||
                     !"test (1).txt".equals(file.publication.getString("name")))
                throw new AssertionError("Exact collision-renamed final receipt missing");
        }
    }
}
