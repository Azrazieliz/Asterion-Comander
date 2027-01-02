package com.asterion.control;

/** Exact local review identities. A package name alone is not consent
 * to a different installed signer, provider, version or approval epoch. */
final class PartnerApprovalReview {
    private PartnerApprovalReview(){}
    record Installed(String packageName,String authority,String component,String signer,long version,long updated){}
    record Retained(String packageName,String signer,String epoch){
        boolean exists(){return signer!=null&&!signer.isEmpty();}
        String displayPin(){return validPin(signer)?signer:"Unrecognized stored signer pin";}
    }
    record Review(Installed installed,Retained retained){
        boolean approved(){return installed!=null&&retained!=null&&retained.exists()&&
            retained.packageName.equals(installed.packageName)&&retained.signer.equals(installed.signer);}
    }
    static boolean validPin(String signer){return signer!=null&&signer.matches("[a-f0-9]{64}(?:\\+[a-f0-9]{64})*");}
    static boolean canAuthorize(Review reviewed,Review actual){
        return reviewed!=null&&actual!=null&&reviewed.installed!=null&&reviewed.retained!=null&&
            validPin(reviewed.installed.signer)&&reviewed.installed.packageName.equals(reviewed.retained.packageName)&&
            !reviewed.approved()&&reviewed.equals(actual);
    }
    /** Revocation must remain possible when the old provider or installed
     * package no longer resolves. It removes only the reviewed retained pin. */
    static boolean canRevoke(Retained reviewed,Retained actual){
        return reviewed!=null&&reviewed.exists()&&reviewed.equals(actual);
    }
}
