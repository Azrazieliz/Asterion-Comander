package com.asterion.control;

/** Active work and retained reconciliation receipts are separate capacities. */
final class TransferCapacityPolicy {
    // JSON offsets must be exactly representable in the Windows dashboard.
    static final long MAX_FILE_BYTES=(1L<<53)-1;
    private TransferCapacityPolicy(){}
    static boolean isActive(String phase){
        // Fail closed on unknown states; only known terminal receipts free slots.
        return !"completed".equals(phase)&&!"failed".equals(phase)&&!"cancelled".equals(phase)&&!"outcome_unknown".equals(phase);
    }
    /** A terminal phase can be persisted before the owning worker has stopped.
     * Only an explicit false from the status receipt confirms finality. */
    static boolean awaitingFinalReceipt(String phase,Object workerActive){
        return !isActive(phase)&&!Boolean.FALSE.equals(workerActive);
    }
    /** Only an already validated final receipt for this exact submission
     * resolves a lost acknowledgement. Missing or unknown outcomes pass null. */
    static boolean settlesSubmission(String current,String last,String settled){
        return current!=null&&current.equals(settled)&&current.equals(last)&&current.matches("[a-f0-9]{32}");
    }
    /** A locally retained ID is not a verified publication or permission to replay. */
    static String unconfirmedReceipt(String id,String direction){
        if(id==null||!id.matches("[a-f0-9]{32}"))
            return "Transfer result unknown. No valid transfer ID is available. Check the original destination. No automatic replay.";
        String destination="phone_to_pc".equals(direction)?"the original Windows destination":
            "pc_to_phone".equals(direction)?"Downloads/Asterion Control on the phone":"the original destination";
        return "Transfer result unknown. Original transfer ID retained. Check "+destination+". No automatic replay.";
    }
    /** One retained receipt, not a budget shared by unrelated submissions. */
    static final class PollWindow {
        static final int IDLE_LIMIT=1800;
        private final String id;
        private long total=-1,high;
        private String direction;
        private boolean batch,readOnly;
        private int pausedAttempts=-1;

        PollWindow(String id,boolean readOnly){this.id=id;this.readOnly=readOnly;}
        boolean readOnly(){return readOnly;}
        boolean paused(){return pausedAttempts>=0;}
        boolean pauseIfIdle(int attempts){
            if(attempts>IDLE_LIMIT)pausedAttempts=IDLE_LIMIT;
            return paused();
        }
        /** Deferring an automatic read never resets its inactivity budget. */
        boolean deferIfHidden(boolean visible,int attempts){
            if(!readOnly||visible)return false;
            pausedAttempts=Math.max(pausedAttempts,Math.min(attempts,IDLE_LIMIT));
            return true;
        }
        /** Claim exactly one check at the saved budget, or -1 if not owned. */
        int claimPausedCheck(String active,String retained,boolean allowed){
            if(!paused()||!allowed||!id.equals(active)||!id.equals(retained))return -1;
            int attempts=pausedAttempts;
            pausedAttempts=-1;
            readOnly=true;
            return attempts;
        }

        /** Only a new high-water mark with unchanged typed evidence renews
         * observation. A first sample, replay, rollback, or phase is not proof
         * of progress. This never establishes publication. */
        boolean advanced(String state,Object worker,Object route,boolean multi,Object bytes,Object size){
            if(!"transferring".equals(state)||!Boolean.TRUE.equals(worker)||
               !("pc_to_phone".equals(route)||"phone_to_pc".equals(route))||
               !(bytes instanceof Integer||bytes instanceof Long)||
               !(size instanceof Integer||size instanceof Long))return false;
            long sent=((Number)bytes).longValue(),extent=((Number)size).longValue();
            if(sent<0||sent>extent||extent>MAX_FILE_BYTES)return false;
            if(total<0){
                total=extent;high=sent;direction=(String)route;batch=multi;
                return false;
            }
            if(total!=extent||batch!=multi||!direction.equals(route)||sent<=high)return false;
            high=sent;
            return true;
        }
    }
    static String recoveryAction(String phase,boolean staged,long actual,long recorded,long size,
                                 boolean knownUri,boolean receipt){
        if("receiving".equals(phase))return staged&&actual>=recorded&&actual<=size?"receive":"failed";
        if("verifying".equals(phase))return staged&&actual==size&&recorded==size?"verify":"failed";
        if("completed".equals(phase)&&knownUri&&receipt)return "retain"; // Durable historical receipt.
        if("publishing".equals(phase)||"outcome_unknown".equals(phase)||"completed".equals(phase))
            return knownUri?"reconcile":"unknown";
        if("failed".equals(phase)||"cancelled".equals(phase))return "retain";
        return "invalid";
    }
}
