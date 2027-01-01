package com.asterion.control;

/** Cancellation is not conditional in Android DownloadManager: a job can
 * complete between the last query and removal. Review must explicitly
 * authorize that narrow race; no terminal row is intentionally removed. */
final class BrowserManagedDownloadCancellation {
    enum Status { ACTIVE, TERMINAL, ABSENT, UNKNOWN }
    enum Result { CANCELLED, NO_LONGER_ACTIVE, UNCONFIRMED }
    interface Provider {
        Status status(long id)throws Exception;
        int remove(long id)throws Exception;
    }
    interface CurrentReview { boolean matches()throws Exception; }
    private BrowserManagedDownloadCancellation(){}
    static Result cancel(long id,CurrentReview review,Provider provider)throws Exception{
        if(id<=0||!review.matches())return Result.NO_LONGER_ACTIVE;
        if(provider.status(id)!=Status.ACTIVE)return Result.NO_LONGER_ACTIVE;
        if(!review.matches())return Result.NO_LONGER_ACTIVE;
        // Last possible check immediately before the single exact deletion.
        if(provider.status(id)!=Status.ACTIVE)return Result.NO_LONGER_ACTIVE;
        int count=provider.remove(id);
        return count==1&&provider.status(id)==Status.ABSENT?
            Result.CANCELLED:Result.UNCONFIRMED;
    }
}
