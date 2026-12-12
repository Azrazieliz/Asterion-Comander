package com.asterion.control;
import java.util.Map;
public final class TransferCapacityPolicyTest {
    public static void main(String[] args){
        for(String phase:new String[]{"receiving","verifying","publishing","unknown"})
            if(!TransferCapacityPolicy.isActive(phase))throw new AssertionError(phase);
        for(String phase:new String[]{"completed","failed","cancelled","outcome_unknown"})
            if(TransferCapacityPolicy.isActive(phase))throw new AssertionError(phase);
        long slots=java.util.stream.Stream.of("completed","completed","completed","completed","receiving")
            .filter(TransferCapacityPolicy::isActive).count();
        if(slots!=1)throw new AssertionError("Retained receipts occupy slots");
        check("receive","receiving",true,8,4,10,false,false);
        check("failed","receiving",true,3,4,10,false,false);
        check("failed","receiving",false,0,4,10,false,false);
        check("verify","verifying",true,10,10,10,false,false);
        check("failed","verifying",true,8,10,10,false,false);
        check("unknown","publishing",true,10,10,10,false,false);
        check("reconcile","publishing",true,10,10,10,true,false);
        check("retain","completed",false,0,10,10,true,true);
        check("reconcile","completed",false,0,10,10,true,false);
        check("unknown","outcome_unknown",true,10,10,10,false,false);
        check("retain","failed",false,0,0,10,false,false);
        check("invalid","unrecognized",true,10,10,10,true,true);
        int monitorChecks=0;
        for(String phase:new String[]{"completed","failed","cancelled","outcome_unknown"}){
            for(Object active:new Object[]{Boolean.TRUE,null,"false",0}){
                if(!TransferCapacityPolicy.awaitingFinalReceipt(phase,active))
                    throw new AssertionError("Premature transfer outcome: "+phase+" / "+active);
                monitorChecks++;
            }
            if(TransferCapacityPolicy.awaitingFinalReceipt(phase,Boolean.FALSE))
                throw new AssertionError("Stopped worker never released: "+phase);
            monitorChecks++;
        }
        for(String phase:new String[]{"queued","transferring","verifying","publishing","cancelling"}){
            if(TransferCapacityPolicy.awaitingFinalReceipt(phase,Boolean.TRUE))
                throw new AssertionError("Active progress was hidden: "+phase);
            monitorChecks++;
        }
        checkPollWindow();
        checkObservationBinding();
        checkBatchIdentity();
        checkSavedEvidence();
        checkSpentAllowance();
        checkVisibility();
        checkUnconfirmedReceipt();
        System.out.println("Transfer capacity and restart reconciliation: 21 assertions passed; "+
            monitorChecks+" retained monitor checks passed");
    }
    private static void checkPollWindow(){
        String id="a".repeat(32),other="b".repeat(32);
        int limit=TransferCapacityPolicy.PollWindow.IDLE_LIMIT;
        TransferCapacityPolicy.PollWindow window=new TransferCapacityPolicy.PollWindow(id,false);
        if(window.readOnly()||window.pauseIfIdle(limit)||window.claimPausedCheck(id,id,true)>=0)
            throw new AssertionError("Foreground duplicated an active read");
        if(!window.pauseIfIdle(limit+1)||window.claimPausedCheck(null,id,true)>=0||
           window.claimPausedCheck(other,id,true)>=0||window.claimPausedCheck(id,other,true)>=0||
           window.claimPausedCheck(id,id,false)>=0)
            throw new AssertionError("Inactive, superseded or disabled monitor resumed");
        if(window.claimPausedCheck(id,id,true)!=limit||!window.readOnly()||window.paused()||
           window.claimPausedCheck(id,id,true)>=0||!window.pauseIfIdle(limit+1))
            throw new AssertionError("Foreground did not claim exactly one bounded read");
        if(!new TransferCapacityPolicy.PollWindow(id,true).readOnly())
            throw new AssertionError("Restored status check allowed an update prompt");
        for(String route:new String[]{"pc_to_phone","phone_to_pc"})for(boolean batch:new boolean[]{false,true}){
            window=new TransferCapacityPolicy.PollWindow(id,false);
            if(advanced(window,"transferring",true,route,batch,1,10)||
               !advanced(window,"transferring",true,route,batch,2L,10L))
                throw new AssertionError("Expected two matching samples with increasing bytes");
            String otherRoute=route.equals("pc_to_phone")?"phone_to_pc":"pc_to_phone";
            if(advanced(window,"transferring",true,route,batch,1,10)||
               advanced(window,"transferring",true,route,batch,2,10)||
               advanced(window,"transferring",true,route,!batch,3,10)||
               advanced(window,"transferring",true,otherRoute,batch,3,10)||
               advanced(window,"transferring",true,route,batch,3,11)||
               advanced(window,"transferring",false,route,batch,3,10)||
               advanced(window,"transferring","true",route,batch,3,10)||
               advanced(window,"completed",true,route,batch,3,10))
                throw new AssertionError("Unrelated state extended the monitor");
            for(Object invalid:new Object[]{null,true,"3",3.0,3.5,-1,11,Long.MAX_VALUE}){
                if(advanced(window,"transferring",true,route,batch,invalid,10)||
                   advanced(window,"transferring",true,route,batch,3,invalid))
                    throw new AssertionError("Invalid byte counts extended the monitor");
            }
            if(!advanced(window,"transferring",true,route,batch,3,10))
                throw new AssertionError("Malformed observations poisoned later progress");
        }
        System.out.println("Bounded same-ID receipt continuation: ownership and progress checks passed");
    }
    private static boolean advanced(TransferCapacityPolicy.PollWindow window,String state,Object worker,
                                    Object direction,boolean batch,Object sent,Object size){
        var files=batch?Map.of("1".repeat(32),new TransferCapacityPolicy.BatchMember("sample.bin",10)):null;
        return window.observe(state,worker,direction,files,sent,size,null)==TransferCapacityPolicy.Observation.ADVANCED;
    }
    private static void checkObservationBinding(){
        String id="a".repeat(32),sha="b".repeat(64),other="c".repeat(64);
        for(String route:new String[]{"pc_to_phone","phone_to_pc"}){
            TransferCapacityPolicy.PollWindow window=new TransferCapacityPolicy.PollWindow(id,true);
            if(window.observe("queued",true,route,null,0,0,null)!=TransferCapacityPolicy.Observation.CURRENT||
               window.observe("transferring",true,route,null,1,7,sha)!=TransferCapacityPolicy.Observation.CURRENT)
                throw new AssertionError("Queued placeholder locked the file extent");
            if(window.observe("transferring",true,route,null,6,7,other)!=TransferCapacityPolicy.Observation.CONFLICT||
               window.observe("completed",false,route,null,8,8,sha)!=TransferCapacityPolicy.Observation.CONFLICT||
               window.observe("completed",false,route,null,7,7,other)!=TransferCapacityPolicy.Observation.CONFLICT||
               window.observe("completed",false,route,manifest(),7,7,null)!=TransferCapacityPolicy.Observation.CONFLICT)
                throw new AssertionError("Conflicting progress or publication accepted");
            if(window.observe("transferring",true,route,null,2,7,sha)!=TransferCapacityPolicy.Observation.ADVANCED||
               window.observe("completed",false,route,null,7,7,sha)!=TransferCapacityPolicy.Observation.CURRENT)
                throw new AssertionError("Changed evidence poisoned the original progress window");
            window=new TransferCapacityPolicy.PollWindow(id,true);
            window.observe("verifying",true,route,null,7,7,sha);
            if(window.observe("completed",false,route,null,7,7,other)!=TransferCapacityPolicy.Observation.CONFLICT)
                throw new AssertionError("Verification digest changed");
            window=new TransferCapacityPolicy.PollWindow(id,true);
            window.observe("transferring",true,route,manifest(),1,7,null);
            if(window.observe("completed",false,route,manifest(),15,15,null)!=TransferCapacityPolicy.Observation.CONFLICT)
                throw new AssertionError("Batch extent changed");
        }
        System.out.println("Same-ID progress and terminal consistency checks passed");
    }
    private static Map<String,TransferCapacityPolicy.BatchMember> manifest(){
        return Map.of("1".repeat(32),new TransferCapacityPolicy.BatchMember("first.bin",2),
                      "2".repeat(32),new TransferCapacityPolicy.BatchMember("other.bin",5));
    }
    private static void checkBatchIdentity(){
        String route="pc_to_phone",left="1".repeat(32),right="2".repeat(32);
        var original=manifest();
        var window=new TransferCapacityPolicy.PollWindow("a".repeat(32),true);
        window.observe("transferring",true,route,original,1,7,null);
        for(var changed:java.util.List.of(
            Map.of(left,original.get(right),right,original.get(left)),
            Map.of(left,new TransferCapacityPolicy.BatchMember("first.bin",7)),
            Map.of(left,new TransferCapacityPolicy.BatchMember("renamed.bin",2),right,original.get(right)),
            Map.of(left,new TransferCapacityPolicy.BatchMember("first.bin",3),
                   right,new TransferCapacityPolicy.BatchMember("other.bin",4)))){
            if(window.observe("transferring",true,route,changed,6,7,null)!=TransferCapacityPolicy.Observation.CONFLICT||
               window.observe("completed",false,route,changed,7,7,null)!=TransferCapacityPolicy.Observation.CONFLICT)
                throw new AssertionError("Wrong files accepted under the original batch size");
        }
        var same=Map.of(right,original.get(right),left,original.get(left));
        if(window.observe("transferring",true,route,same,2,7,null)!=TransferCapacityPolicy.Observation.ADVANCED||
           window.observe("completed",false,route,same,7,7,null)!=TransferCapacityPolicy.Observation.CURRENT)
            throw new AssertionError("Unchanged batch lost after a conflicting receipt");
        System.out.println("Stable batch member identity checks passed");
    }
    private static void checkSavedEvidence(){
        String id="a".repeat(32),other="b".repeat(32),route="pc_to_phone",sha="f".repeat(64),changed="e".repeat(64);
        var original=new TransferCapacityPolicy.PollWindow(id,false);
        original.observe("queued",true,route,null,0,0,null);
        if(original.checkpoint(id)!=null)throw new AssertionError("Queued placeholder checkpointed");
        original.observe("transferring",true,route,null,1,7,sha);
        byte[] saved=original.checkpoint(id);
        if(saved==null||saved.length!=96||original.checkpoint(other)!=null)
            throw new AssertionError("Checkpoint is unbounded or for another job");
        var restored=new TransferCapacityPolicy.PollWindow(id,true,saved);
        if(!restored.readOnly()||restored.observe("completed",false,route,null,7,7,changed)!=TransferCapacityPolicy.Observation.CONFLICT||
           restored.observe("completed",false,route,null,8,8,sha)!=TransferCapacityPolicy.Observation.CONFLICT||
           restored.observe("completed",false,"phone_to_pc",null,7,7,sha)!=TransferCapacityPolicy.Observation.CONFLICT)
            throw new AssertionError("Restored file changed");
        restored.observe("transferring",true,route,null,4,7,null);
        var again=new TransferCapacityPolicy.PollWindow(id,true,restored.checkpoint(id));
        if(again.observe("completed",false,route,null,7,7,changed)!=TransferCapacityPolicy.Observation.CONFLICT||
           again.observe("completed",false,route,null,7,7,sha)!=TransferCapacityPolicy.Observation.CURRENT)
            throw new AssertionError("Missing digest erased the original comparison");
        if(new TransferCapacityPolicy.PollWindow(other,true,saved).checkpoint(other)!=null||
           new TransferCapacityPolicy.PollWindow(id,false,saved).checkpoint(id)!=null)
            throw new AssertionError("A different job or non-restored request inherited old evidence");
        saved[48]^=1;
        for(byte[] malformed:new byte[][]{saved,new byte[0],new byte[64],new byte[65],new byte[97],new byte[10000]}){
            if(new TransferCapacityPolicy.PollWindow(id,true,malformed).checkpoint(id)!=null)
                throw new AssertionError("Unbound or malformed checkpoint used");
        }
        var batch=new TransferCapacityPolicy.PollWindow(id,true);
        batch.observe("transferring",true,route,manifest(),1,7,null);
        byte[] snapshot=batch.checkpoint(id);
        if(snapshot==null||snapshot.length!=64)throw new AssertionError("Batch metadata retained");
        var resumed=new TransferCapacityPolicy.PollWindow(id,true,snapshot);
        if(resumed.observe("completed",false,route,null,7,7,sha)!=TransferCapacityPolicy.Observation.CONFLICT||
           resumed.observe("completed",false,route,manifest(),7,7,null)!=TransferCapacityPolicy.Observation.CURRENT)
            throw new AssertionError("Restored batch changed kind or rejected the same members");
        var large=new java.util.LinkedHashMap<String,TransferCapacityPolicy.BatchMember>();
        for(int i=0;i<64;i++)
            large.put(String.format(java.util.Locale.ROOT,"%032x",i),
                new TransferCapacityPolicy.BatchMember("é漢".repeat(85)+i+".bin",1));
        var full=new TransferCapacityPolicy.PollWindow(id,true);
        full.observe("transferring",true,route,large,1,64,null);
        byte[] bounded=full.checkpoint(id);
        if(bounded.length!=64)throw new AssertionError("Manifest increased saved state size");
        var copy=new TransferCapacityPolicy.PollWindow(id,true,bounded);
        java.util.Arrays.fill(bounded,(byte)0);
        var reordered=new java.util.TreeMap<String,TransferCapacityPolicy.BatchMember>(java.util.Comparator.reverseOrder());
        reordered.putAll(large);
        if(copy.observe("completed",false,route,reordered,64,64,null)!=TransferCapacityPolicy.Observation.CURRENT)
            throw new AssertionError("Order or buffer reuse affected restored members");
        reordered.put("0".repeat(32),new TransferCapacityPolicy.BatchMember("e漢".repeat(85)+"0.bin",1));
        if(copy.observe("completed",false,route,reordered,64,64,null)!=TransferCapacityPolicy.Observation.CONFLICT)
            throw new AssertionError("Changed Unicode admission survived recreation");
        System.out.println("Bounded same-ID saved observation checks passed");
    }
    private static void checkSpentAllowance(){
        String id="a".repeat(32),other="b".repeat(32),route="pc_to_phone",sha="f".repeat(64);
        int limit=TransferCapacityPolicy.PollWindow.IDLE_LIMIT;
        var source=new TransferCapacityPolicy.PollWindow(id,false);
        for(int i=0;i<17;i++)source.chargeRead();
        byte[] outage=source.checkpoint(id);
        if(outage==null||outage.length!=34||source.checkpoint(other)!=null)
            throw new AssertionError("Outage debit persisted beyond the current job");
        var restored=new TransferCapacityPolicy.PollWindow(id,true,outage);
        if(restored.spentAttempts()!=17||
           restored.observe("transferring",true,route,null,1,7,sha)!=TransferCapacityPolicy.Observation.CURRENT)
            throw new AssertionError("Outage lost debit or invented progress");
        if(restored.nextAttempt(17,false)!=18||restored.spentAttempts()!=17)
            throw new AssertionError("A queued check was charged before dispatch");
        restored.chargeRead();
        byte[] saved=restored.checkpoint(id);
        if(saved==null||saved.length!=98||new TransferCapacityPolicy.PollWindow(id,true,saved).spentAttempts()!=18||
           new TransferCapacityPolicy.PollWindow(other,true,saved).spentAttempts()!=0||
           new TransferCapacityPolicy.PollWindow(id,false,saved).spentAttempts()!=0)
            throw new AssertionError("Debit crossed owners or blocked an explicit fresh check");
        saved[saved.length-1]^=1;
        if(new TransferCapacityPolicy.PollWindow(id,true,saved).spentAttempts()!=0)
            throw new AssertionError("Altered debit trusted");
        for(int i=0;i<=limit;i++)restored.chargeRead();
        var exhausted=new TransferCapacityPolicy.PollWindow(id,true,restored.checkpoint(id));
        if(exhausted.spentAttempts()!=limit||exhausted.nextAttempt(limit,false)!=limit+1||
           !exhausted.pauseIfIdle(limit+1)||exhausted.claimPausedCheck(id,id,true)!=limit)
            throw new AssertionError("Recreation granted fresh polling allowance");
        if(exhausted.nextAttempt(limit,true)!=0||exhausted.spentAttempts()!=0||
           new TransferCapacityPolicy.PollWindow(id,true,exhausted.checkpoint(id)).spentAttempts()!=0)
            throw new AssertionError("Verified progress did not renew the allowance");
        System.out.println("Same-ID polling debit and fresh manual window checks passed");
    }
    private static void checkVisibility(){
        String id="a".repeat(32),other="b".repeat(32);
        int limit=TransferCapacityPolicy.PollWindow.IDLE_LIMIT;
        TransferCapacityPolicy.PollWindow window=new TransferCapacityPolicy.PollWindow(id,true);
        for(int attempts:new int[]{0,2,limit-1,limit,limit+1}){
            if(window.deferIfHidden(true,attempts)||window.paused()||
                !window.deferIfHidden(false,attempts)||!window.deferIfHidden(false,0)||!window.paused())
                throw new AssertionError("Visibility did not gate the retained read");
            if(window.claimPausedCheck(id,id,false)>=0||window.claimPausedCheck(other,id,true)>=0||
                window.claimPausedCheck(id,other,true)>=0||!window.paused())
                throw new AssertionError("Owner changed while the status read was deferred");
            if(window.claimPausedCheck(id,id,true)!=Math.min(attempts,limit)||
                window.claimPausedCheck(id,id,true)>=0||window.paused()||!window.readOnly())
                throw new AssertionError("Foreground duplicated the read or renewed idle budget");
        }
        if(!window.pauseIfIdle(limit+1)||window.claimPausedCheck(id,id,true)!=limit)
            throw new AssertionError("Deferred read disabled the inactivity cap");
        System.out.println("Automatic receipt visibility and idle budget checks passed");
    }
    private static void checkUnconfirmedReceipt(){
        String id="a".repeat(32);
        if(!TransferCapacityPolicy.settlesSubmission(id,id,id))
            throw new AssertionError("Verified original receipt left a lost acknowledgement unresolved");
        for(String stale:new String[]{null,"","b".repeat(32)}){
            if(TransferCapacityPolicy.settlesSubmission(id,id,stale)||
               TransferCapacityPolicy.settlesSubmission(id,stale,id)||
               TransferCapacityPolicy.settlesSubmission(stale,id,id))
                throw new AssertionError("Unconfirmed receipt cleared a different submission");
        }
        if(TransferCapacityPolicy.settlesSubmission("bad","bad","bad"))
            throw new AssertionError("Malformed identity settled a submission");
        String forward=TransferCapacityPolicy.unconfirmedReceipt(id,"pc_to_phone");
        String reverse=TransferCapacityPolicy.unconfirmedReceipt(id,"phone_to_pc");
        String unknown=TransferCapacityPolicy.unconfirmedReceipt(id,"unknown");
        if(!forward.contains("Downloads/Asterion Control")||forward.contains("Windows destination")||
           !reverse.contains("Windows destination")||reverse.contains("Downloads")||
           unknown.contains("Windows")||unknown.contains("Downloads"))
            throw new AssertionError("Recovery pointed to an unverified destination");
        for(String message:new String[]{forward,reverse,unknown}){
            if(!message.contains("ID retained")||!message.contains("No automatic replay")||
                message.contains("verified")||message.contains(id))
                throw new AssertionError("Incorrect recovery claim: "+message);
        }
        for(String missing:new String[]{null,"","invalid","a".repeat(31)}){
            String message=TransferCapacityPolicy.unconfirmedReceipt(missing,"phone_to_pc");
            if(message.contains("ID retained")||message.contains("Windows")||message.contains("Downloads"))
                throw new AssertionError("Unknown ID borrowed a destination");
        }
        System.out.println("Unresolved receipt destination and identity checks passed");
    }
    private static void check(String expected,String phase,boolean staged,long actual,long recorded,long size,boolean uri,boolean receipt){
        String result=TransferCapacityPolicy.recoveryAction(phase,staged,actual,recorded,size,uri,receipt);
        if(!expected.equals(result))throw new AssertionError(phase+": "+result);
    }
}
