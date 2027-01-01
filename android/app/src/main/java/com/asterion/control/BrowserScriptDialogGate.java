package com.asterion.control;

/** Page-local script dialog spam protection, not content filtering.
 * The owner may explicitly allow or mute the current document. A new
 * actual WebView interaction renews the automatic burst allowance. */
final class BrowserScriptDialogGate {
    enum Mode { AUTOMATIC,ALLOW_PAGE,BLOCK_PAGE }
    private Mode mode=Mode.AUTOMATIC;
    private int consecutive;
    private boolean notified;
    Mode mode(){return mode;}

    boolean admit(boolean shieldsActive){
        if(mode==Mode.BLOCK_PAGE)return false;
        if(mode==Mode.ALLOW_PAGE||!shieldsActive)return true;
        // A short sequence of ordinary alerts/confirmations is useful.
        // Repeated script-driven dialogs without another native page
        // interaction are the nuisance being suppressed, not their words.
        if(consecutive>=3)return false;
        consecutive++;
        return true;
    }
    boolean firstSuppression(){
        if(notified)return false;
        notified=true;return true;
    }
    void userInteraction(){consecutive=0;notified=false;}
    void setMode(Mode next){mode=next;userInteraction();}
    void newDocument(){setMode(Mode.AUTOMATIC);}
}
