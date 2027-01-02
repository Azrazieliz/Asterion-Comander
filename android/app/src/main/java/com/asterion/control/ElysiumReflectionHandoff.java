package com.asterion.control;

import android.os.SystemClock;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** Exact source-grounded reflection navigation, not private content in the
 * Intent, a new memory or a proposal to act. */
final class ElysiumReflectionHandoff {
    static final String EXTRA="com.asterion.control.ELYSIUM_EXACT_REFLECTION_REVIEW";
    private static final AtomicReference<Pending> CURRENT=new AtomicReference<>();
    private ElysiumReflectionHandoff(){}
    static final class Pending {
        final String id=UUID.randomUUID().toString();
        final ElysiumContextReflection.Scope scope;
        private final ElysiumContextReflection.Proposal original;
        private final BooleanSupplier ownerCurrent;
        private final long expires=SystemClock.elapsedRealtime()+60_000L;
        private final AtomicBoolean claimed=new AtomicBoolean(),finished=new AtomicBoolean();
        Pending(ElysiumContextReflection.Proposal original,ElysiumContextReflection.Scope scope,BooleanSupplier ownerCurrent){this.original=original;this.scope=scope;this.ownerCurrent=ownerCurrent;}
        boolean current(){if(finished.get()||CURRENT.get()!=this||SystemClock.elapsedRealtime()>expires)return false;try{return scope.current()&&ownerCurrent.getAsBoolean();}catch(RuntimeException revoked){return false;}}
        ElysiumContextReflection.Proposal exact(JSONObject snapshot){return claimed.get()&&current()&&original.scopedCurrent(snapshot,scope)?original:null;}
        boolean reviewed(ElysiumContextReflection.Proposal shown,JSONObject snapshot){
            if(exact(snapshot)!=shown||!finished.compareAndSet(false,true))return false;
            CURRENT.compareAndSet(this,null);return true;
        }
        void cancel(){finished.set(true);CURRENT.compareAndSet(this,null);}
    }
    static Pending open(ElysiumContextReflection.Proposal proposal,ElysiumContextReflection.Scope scope,BooleanSupplier current){
        if(proposal==null||scope==null||!scope.current()||current==null||!current.getAsBoolean())return null;
        Pending next=new Pending(proposal,scope,current),old=CURRENT.getAndSet(next);if(old!=null)old.cancel();return next;
    }
    static Pending claim(String id){Pending p=CURRENT.get();return p!=null&&p.id.equals(id)&&p.current()&&p.claimed.compareAndSet(false,true)?p:null;}
}
