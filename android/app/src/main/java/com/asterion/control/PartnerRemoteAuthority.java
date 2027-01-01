package com.asterion.control;

import android.content.Context;
import java.util.concurrent.Callable;
import java.util.function.BooleanSupplier;

/** A transient capability witness from one admitted remote request.
 * It carries no new permissions, persists no token, and cannot be replaced
 * with the current credential after discovery or a queued Binder dispatch.
 */
final class PartnerRemoteAuthority {
    private static final ThreadLocal<Scope> CURRENT=new ThreadLocal<>();
    private PartnerRemoteAuthority(){}
    static final class Scope {
        private final AgentService owner;
        private final BooleanSupplier original;
        private final long serviceRevision;
        private final java.util.concurrent.atomic.AtomicBoolean revoked=new java.util.concurrent.atomic.AtomicBoolean();
        private Scope(AgentService owner,BooleanSupplier original){
            this.owner=owner;this.original=original;serviceRevision=owner.remoteAuthorityRevision();
        }
        void retire(){revoked.set(true);}
        void check(){
            boolean current=false;
            try{current=!revoked.get()&&serviceRevision==owner.remoteAuthorityRevision()&&original.getAsBoolean();}
            catch(RuntimeException unavailable){}
            if(!current){retire();throw new SecurityException("Original remote partner authority changed");}
        }
    }
    static Scope capture(Context context){
        Scope scope=CURRENT.get();
        if(scope==null){
            if(context instanceof AgentService)throw new SecurityException("Original remote partner request authority missing");
            return null;
        }
        if(context instanceof AgentService&&context!=scope.owner)
            throw new SecurityException("Original remote partner owner changed");
        scope.check();return scope;
    }
    static void check(Scope scope){if(scope!=null)scope.check();}
    static <T> T incoming(AgentService owner,BooleanSupplier original,Callable<T> action)throws Exception{
        if(owner==null||original==null)throw new SecurityException("Original remote partner request authority missing");
        return with(new Scope(owner,original),action);
    }
    static <T> T with(Scope scope,Callable<T> action)throws Exception{
        Scope predecessor=CURRENT.get();
        if(predecessor!=null&&predecessor!=scope)
            throw new SecurityException("Cannot replace original remote partner request authority");
        if(scope==null)return action.call(); // ordinary local owner action
        scope.check();CURRENT.set(scope);
        try{return action.call();}
        finally{if(predecessor==null)CURRENT.remove();else CURRENT.set(predecessor);}
    }
}
