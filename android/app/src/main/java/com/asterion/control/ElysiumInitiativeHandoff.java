package com.asterion.control;

import android.os.SystemClock;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** One actual owner tap on the visible Elysium Work cue. The intent carries
 * an opaque process-local ticket, not private Work text or action authority. */
final class ElysiumInitiativeHandoff {
    private ElysiumInitiativeHandoff(){}
    static final String EXTRA="com.asterion.control.ELYSIUM_EXACT_WORK_REVIEW";
    private static final AtomicReference<Pending> CURRENT=new AtomicReference<>();
    static final class Pending {
        final String id=UUID.randomUUID().toString();
        private final long expires=SystemClock.elapsedRealtime()+60_000L;
        private final ElysiumInitiative.Proposal original;private final BooleanSupplier ownerCurrent;
        private final AtomicBoolean claimed=new AtomicBoolean(),finished=new AtomicBoolean();
        Pending(ElysiumInitiative.Proposal original,BooleanSupplier ownerCurrent){this.original=original;this.ownerCurrent=ownerCurrent;}
        boolean current(){if(finished.get()||CURRENT.get()!=this||SystemClock.elapsedRealtime()>expires)return false;try{return ownerCurrent.getAsBoolean();}catch(RuntimeException revoked){return false;}}
        ElysiumInitiative.Proposal rebind(JSONObject fresh){return claimed.get()&&current()?original.rebind(fresh):null;}
        /** Invoked only by the actual destination's successfully shown
         * matching Work result sheet. No claim that its contents were read. */
        boolean presented(ElysiumInitiative.Proposal exact,JSONObject shown){
            ElysiumInitiative.Proposal expected=rebind(shown);
            if(expected==null||exact==null||!expected.equals(exact)||!finished.compareAndSet(false,true))return false;
            CURRENT.compareAndSet(this,null);return true;
        }
        void cancel(){finished.set(true);CURRENT.compareAndSet(this,null);}
    }
    static Pending open(ElysiumInitiative.Proposal proposal,BooleanSupplier ownerCurrent){
        if(proposal==null||ownerCurrent==null||!ownerCurrent.getAsBoolean())return null;
        Pending next=new Pending(proposal,ownerCurrent),old=CURRENT.getAndSet(next);if(old!=null)old.cancel();return next;
    }
    static Pending claim(String id){Pending p=CURRENT.get();return p!=null&&p.id.equals(id)&&p.current()&&p.claimed.compareAndSet(false,true)?p:null;}
}
