package com.asterion.control;

import java.util.Map;
import java.util.Objects;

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
    /** Admission name and size, not the possibly collision-renamed published name. */
    record BatchMember(String name,long size){}
    enum Observation { CURRENT, ADVANCED, CONFLICT }
    /** One retained receipt, not a budget shared by unrelated submissions. */
    static final class PollWindow {
        static final int IDLE_LIMIT=1800;
        private final String id;
        private long total=-1,high=-1;
        private String direction,observedDigest;
        private Map<String,BatchMember> members;
        private boolean readOnly;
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

        /** Compare each validated receipt with this window before presenting
         * it. Queued receives initially report a placeholder size of zero. */
        Observation observe(String state,Object worker,Object route,Map<String,BatchMember> manifest,
                            Object bytes,Object size,String digest){
            boolean multi=manifest!=null;
            if(!("pc_to_phone".equals(route)||"phone_to_pc".equals(route))||
               !(bytes instanceof Integer||bytes instanceof Long)||
               !(size instanceof Integer||size instanceof Long))return Observation.CONFLICT;
            long sent=((Number)bytes).longValue(),extent=((Number)size).longValue();
            if(sent<0||sent>extent||extent>MAX_FILE_BYTES||
               (total>=0&&(total!=extent||!Objects.equals(members,manifest)||!direction.equals(route)))||
               (observedDigest!=null&&digest!=null&&!observedDigest.equals(digest)))
                return Observation.CONFLICT;
            if(!Boolean.TRUE.equals(worker)||(!multi&&!"starting".equals(state)&&!"transferring".equals(state)&&
               !"verifying".equals(state)&&!"publishing".equals(state)))return Observation.CURRENT;
            total=extent;direction=(String)route;members=manifest;
            if(!multi&&digest!=null)observedDigest=digest;
            // A first sample, replay, rollback, or later phase never resets
            // the idle budget. Only a higher typed byte count renews it.
            if(!"transferring".equals(state)||sent<=high)return Observation.CURRENT;
            boolean advanced=high>=0;
            high=sent;
            return advanced?Observation.ADVANCED:Observation.CURRENT;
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
