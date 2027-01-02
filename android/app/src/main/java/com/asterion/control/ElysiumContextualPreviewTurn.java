package com.asterion.control;

/** Admission decision for optional same-consent context at an ordinary turn.
 * Never interprets a request, creates a capture, or identifies visual meaning. */
final class ElysiumContextualPreviewTurn {
    enum Endpoint { UNAVAILABLE, FROZEN_REUSE, REVIEWED_REUSE, NEWER }
    static boolean requested(boolean enabled,boolean screenAttached,boolean negativeNativeScope,boolean explicitLatest,boolean resume){
        return enabled&&screenAttached&&!negativeNativeScope&&!explicitLatest&&!resume;
    }
    static Endpoint select(boolean exactExistingFrame,boolean voice,boolean acceptedVoiceWindow,long elapsed,long frozen,long reviewed){
        if(!exactExistingFrame||voice&&!acceptedVoiceWindow||elapsed<frozen||elapsed<reviewed)return Endpoint.UNAVAILABLE;
        if(elapsed==frozen)return Endpoint.FROZEN_REUSE;
        if(elapsed==reviewed)return Endpoint.REVIEWED_REUSE;
        return Endpoint.NEWER;
    }
}
