package com.asterion.control;

/** Admission arithmetic shared by every signed text profile; no Android dependency. */
final class ModelMemoryPolicy {
    private ModelMemoryPolicy(){}
    static final long MIN_RESERVE=384L<<20;
    static final long UPGRADE_HEADROOM=384L<<20;
    static final long SWITCH_COOLDOWN_MS=30_000L;

    static int context(long available,long threshold,boolean lowMemory,boolean severe,
                       long weights,long adapter,long workspace,long kvBytes,
                       int requested,int output,boolean smaller,boolean warm){
        if(lowMemory)throw new IllegalStateException("android_memory_pressure");
        if(severe)throw new IllegalStateException("android_thermal_pressure");
        long reserve=Math.max(threshold,MIN_RESERVE);
        long remaining=available-reserve-(warm?0:weights+adapter)-workspace;
        if(remaining<0)throw new IllegalStateException("model_runtime_memory_budget_exceeded");
        int context=requested;
        if(kvBytes>0&&remaining/kvBytes<context){
            if(!smaller)throw new IllegalStateException("model_context_memory_budget_exceeded");
            context=(int)(remaining/kvBytes/256*256);
        }
        if(context<Math.max(512,output+256))
            throw new IllegalStateException("model_context_memory_budget_exceeded");
        return context;
    }
    /** Predict only whether a fresh cold measurement is worth taking.
     * This result NEVER authorizes model allocation. */
    static boolean considerUpgrade(long available,long threshold,long estimatedReclaim,
                                   long requiredCold,long elapsedMs){
        if(elapsedMs<SWITCH_COOLDOWN_MS||estimatedReclaim<0||requiredCold<0)return false;
        return available+estimatedReclaim-Math.max(threshold,MIN_RESERVE)
            >=requiredCold+UPGRADE_HEADROOM;
    }
    static long minimumCold(long weights,long adapter,long workspace,long kvBytes,
                            int requested,int output,boolean smaller){
        int minimum=smaller?Math.max(512,((output+256+255)/256)*256):requested;
        return weights+adapter+workspace+kvBytes*minimum;
    }
}
