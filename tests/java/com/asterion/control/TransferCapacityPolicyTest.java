package com.asterion.control;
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
        System.out.println("Transfer capacity and restart reconciliation: 21 assertions passed; "+
            monitorChecks+" retained monitor checks passed");
    }
    private static void check(String expected,String phase,boolean staged,long actual,long recorded,long size,boolean uri,boolean receipt){
        String result=TransferCapacityPolicy.recoveryAction(phase,staged,actual,recorded,size,uri,receipt);
        if(!expected.equals(result))throw new AssertionError(phase+": "+result);
    }
}
