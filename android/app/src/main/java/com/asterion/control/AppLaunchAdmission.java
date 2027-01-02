package com.asterion.control;

import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.BooleanSupplier;

/** One owner-reviewed UI launch/restore. Pending main-thread work can be
 * withdrawn, but an admitted platform effect can only be reported uncertain
 * if its receipt is lost. Subsequent Recents steps cannot survive withdrawal. */
final class AppLaunchAdmission {
    private static final int ATTEMPTED=1,RETIRED=2,FINISHED=4;
    private final AtomicInteger state=new AtomicInteger();
    boolean current(BooleanSupplier guard){
        if((state.get()&(RETIRED|FINISHED))!=0)return false;
        boolean permitted=false;
        try{permitted=guard.getAsBoolean();}catch(RuntimeException unavailable){}
        if(!permitted){withdraw();return false;}
        return (state.get()&(RETIRED|FINISHED))==0;
    }
    boolean claim(BooleanSupplier guard){
        // Guard computation can block in Android PackageManager. Never hold
        // a lock preventing the waiting caller from withdrawing its request.
        if(!current(guard))return false;
        while(true){
            int old=state.get();
            if((old&(RETIRED|FINISHED))!=0)return false;
            if(state.compareAndSet(old,old|ATTEMPTED))return true;
        }
    }
    boolean attempted(){return (state.get()&ATTEMPTED)!=0;}
    boolean withdraw(){return (state.getAndUpdate(value->value|RETIRED)&ATTEMPTED)!=0;}
    void finish(){state.getAndUpdate(value->value|FINISHED);}
}
