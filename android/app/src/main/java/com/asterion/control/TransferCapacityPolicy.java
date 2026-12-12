package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Arrays;
import java.util.Map;
import java.util.Objects;
import java.util.TreeMap;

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
    enum Observation { CURRENT, ADVANCED, AWAITING_PUBLICATION, CONFLICT }
    /** One retained receipt, not a budget shared by unrelated submissions. */
    static final class PollWindow {
        static final int IDLE_LIMIT=1800;
        private final String id;
        private long total=-1,high=-1;
        private String direction,observedDigest;
        private Map<String,BatchMember> members;
        private boolean readOnly;
        private int pausedAttempts=-1;

        // Saved state carries comparison tags and, if nonzero, a capped
        // two-byte debit. No IDs, names, raw SHA values, timestamps, pairing
        // data, outcomes or permissions. None of this authorizes a request.
        private static final int TAG=32;
        private byte[] priorShape,priorDigest;
        private volatile int spent;

        PollWindow(String id,boolean readOnly){this(id,readOnly,null);}
        PollWindow(String id,boolean readOnly,byte[] saved){
            this.id=id;this.readOnly=readOnly;
            if(!readOnly||saved==null||!id.matches("[a-f0-9]{32}"))return;
            // Accept the original tag-only shape too. A debit-only record
            // may limit checks during an outage, but has no file evidence.
            int tags=switch(saved.length){
                case TAG+2 -> TAG;
                case 2*TAG,2*TAG+2 -> 2*TAG;
                case 3*TAG,3*TAG+2 -> 3*TAG;
                default -> 0;
            };
            if(tags==0||!MessageDigest.isEqual(scopeTag(saved),Arrays.copyOf(saved,TAG)))return;
            int debit=saved.length==tags?0:ByteBuffer.wrap(saved).getShort(tags);
            if(debit<0||debit>IDLE_LIMIT)return;
            spent=debit;
            if(tags>=2*TAG)priorShape=Arrays.copyOfRange(saved,TAG,2*TAG);
            if(tags==3*TAG)priorDigest=Arrays.copyOfRange(saved,2*TAG,3*TAG);
        }
        private MessageDigest tag(int domain){
            try{
                MessageDigest hash=MessageDigest.getInstance("SHA-256");
                hash.update((byte)domain);
                hash.update(id.getBytes(StandardCharsets.US_ASCII));
                return hash;
            }catch(NoSuchAlgorithmException impossible){throw new AssertionError(impossible);}
        }
        private byte[] scopeTag(byte[] saved){
            MessageDigest hash=tag(1);
            hash.update(saved,TAG,saved.length-TAG);
            return hash.digest();
        }
        private byte[] digestTag(String digest){
            return tag(2).digest(digest.getBytes(StandardCharsets.US_ASCII));
        }
        private static void field(MessageDigest hash,String value){
            // Exact length-prefixed Java characters, including non-ASCII names.
            ByteBuffer field=ByteBuffer.allocate(2+2*value.length()).putShort((short)value.length());
            field.asCharBuffer().put(value);
            hash.update(field.array());
        }
        private byte[] shapeTag(String route,long extent,Map<String,BatchMember> manifest){
            MessageDigest hash=tag(3);
            field(hash,route);field(hash,Long.toString(extent));
            hash.update((byte)(manifest==null?0:1));
            if(manifest!=null)new TreeMap<>(manifest).forEach((key,member)->{
                field(hash,key);field(hash,member.name());field(hash,Long.toString(member.size()));
            });
            return hash.digest();
        }
        byte[] checkpoint(String retained){
            if(!id.equals(retained)||!id.matches("[a-f0-9]{32}"))return null;
            byte[] shape=total<0?priorShape:shapeTag(direction,total,members);
            int debit=spent;
            if(shape==null&&debit==0)return null;
            byte[] digest=observedDigest==null?priorDigest:digestTag(observedDigest);
            int tags=shape==null?TAG:digest==null?2*TAG:3*TAG;
            byte[] saved=new byte[tags+(debit==0?0:2)];
            if(shape!=null)System.arraycopy(shape,0,saved,TAG,TAG);
            if(digest!=null)System.arraycopy(digest,0,saved,2*TAG,TAG);
            if(debit!=0)ByteBuffer.wrap(saved).putShort(tags,(short)debit);
            System.arraycopy(scopeTag(saved),0,saved,0,TAG);
            return saved;
        }
        // One serial GET per window. Charge on dispatch, not when a worker
        // is merely queued. A rotation may happen before the UI callback.
        void chargeRead(){spent=Math.min(IDLE_LIMIT,spent+1);}
        int spentAttempts(){return spent;}
        int nextAttempt(int attempts,boolean verifiedProgress){
            if(!verifiedProgress)return attempts+1;
            spent=0;
            return 0;
        }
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
            return observe(state,worker,route,manifest,bytes,size,digest,false);
        }
        Observation observe(String state,Object worker,Object route,Map<String,BatchMember> manifest,
                            Object bytes,Object size,String digest,boolean pendingPublication){
            boolean multi=manifest!=null;
            if(!("pc_to_phone".equals(route)||"phone_to_pc".equals(route))||
               !(bytes instanceof Integer||bytes instanceof Long)||
               !(size instanceof Integer||size instanceof Long))return Observation.CONFLICT;
            long sent=((Number)bytes).longValue(),extent=((Number)size).longValue();
            if(sent<0||sent>extent||extent>MAX_FILE_BYTES||
               (total>=0&&(total!=extent||!Objects.equals(members,manifest)||!direction.equals(route)))||
               (observedDigest!=null&&digest!=null&&!observedDigest.equals(digest))||
               (priorShape!=null&&!MessageDigest.isEqual(priorShape,shapeTag((String)route,extent,manifest)))||
               (priorDigest!=null&&digest!=null&&!MessageDigest.isEqual(priorDigest,digestTag(digest))))
                return Observation.CONFLICT;
            if(pendingPublication){
                if(!"outcome_unknown".equals(state)||!Boolean.FALSE.equals(worker)||multi||
                   !"pc_to_phone".equals(route)||sent!=extent||digest==null)return Observation.CONFLICT;
                readOnly=true; // Follow the original receipt only, never restart or offer an update.
            }else if(!Boolean.TRUE.equals(worker)||(!multi&&!"starting".equals(state)&&!"transferring".equals(state)&&
               !"verifying".equals(state)&&!"publishing".equals(state)))return Observation.CURRENT;
            total=extent;direction=(String)route;members=manifest;priorShape=null;
            if(!multi&&digest!=null){observedDigest=digest;priorDigest=null;}
            if(pendingPublication)return Observation.AWAITING_PUBLICATION;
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
