package com.asterion.control;

/** Android's input dispatcher retains the final say. The service owns one
 * overlay window, never injects input, and leaves headroom below the official
 * per-UID obscuring threshold in the explicit viewing-only mode. */
final class ElysiumOverlayInput {
    private ElysiumOverlayInput(){}
    static final float ACTIVE_ALPHA=.95f;
    static float passiveAlpha(float maximum){
        if(!Float.isFinite(maximum)||maximum<=0||maximum>1)return 0;
        return Math.min(.75f,Math.nextDown(maximum));
    }
}
