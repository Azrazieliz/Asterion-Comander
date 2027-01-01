package com.asterion.control;

import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

/** Limits the existing signed partner Binder transport; no secondary dispatcher. */
final class PartnerDispatchPolicy {
  private PartnerDispatchPolicy(){}
  static boolean approved(String expected,String current,String signer){
    return expected!=null&&!expected.isEmpty()&&expected.equals(current)&&expected.equals(signer);
  }
  static String routeConflict(boolean available,boolean versionMatches,boolean selectedRoute,int advertisedNames){
    if(!available)return "signed_capabilities_unavailable";
    if(!versionMatches)return "signed_partner_contract_changed";
    if(advertisedNames>1)return "ambiguous_partner_action_name";
    if(advertisedNames!=1||!selectedRoute)return "action_not_advertised";
    return null;
  }
  static boolean sameOperationAuthority(String savedEpoch,long savedVersion,long savedUpdate,
      String currentEpoch,long currentVersion,long currentUpdate){
    return savedEpoch!=null&&!savedEpoch.isEmpty()&&savedEpoch.equals(currentEpoch)&&
        savedVersion>=0&&savedVersion==currentVersion&&savedUpdate>0&&savedUpdate==currentUpdate;
  }
  private static final java.util.Set<String> SUCCESS=java.util.Set.of(
      "accepted","queued","running","in_progress","completed","cancel_requested","cancelled","paused","ready","observed");
  private static final java.util.Set<String> FAILURE=java.util.Set.of(
      "failed","rejected","unavailable","not_found","not_dispatched","outcome_unknown","status_unknown",
      "request_id_collision","permission_denied","unsupported","cancelled","busy");
  private static final java.util.Set<String> TERMINAL=java.util.Set.of("completed","failed","rejected","cancelled");
  static boolean exactReceiptIdentity(String requested,Object reported){
    return requested!=null&&!requested.isEmpty()&&reported instanceof String&&requested.equals(reported);
  }
  static boolean matchingOptionalReceiptField(String expected,boolean provided,Object reported){
    return !provided||exactReceiptIdentity(expected,reported);
  }
  static String cancellationConflict(String savedBinding,String requiredBinding,boolean sameAuthority){
    if(!sameAuthority||savedBinding==null||requiredBinding==null||
       !savedBinding.startsWith(requiredBinding+"|"))return "receipt_authority_changed";
    String status=savedBinding.substring(requiredBinding.length()+1);
    if(status.isEmpty())return "receipt_authority_changed";
    if(terminal(status)||"not_dispatched".equals(status)||"cancel_requested".equals(status))return status;
    return null;
  }
  static boolean validReceipt(boolean ok,String status){
    return status!=null&&(ok?SUCCESS:FAILURE).contains(status);
  }
  // These are owner-action states of the original Nexus Downloader v2
  // protocol only. They are neither successful file completion nor global
  // states partners can use for unrelated operations.
  static boolean nexusDownloader(String pkg,String action){
    return "com.asterion.nexus".equals(pkg)&&"download.enqueue".equals(action);
  }
  private static boolean nexusDownloadGate(String pkg,String action,String status){
    return nexusDownloader(pkg,action)&&
        ("needs_auth".equals(status)||"awaiting_approval".equals(status));
  }
  static boolean validReceipt(boolean ok,String status,String pkg,String action){
    return validReceipt(ok,status)||(ok&&nexusDownloadGate(pkg,action,status));
  }
  static boolean canObserve(String previous,String next,String pkg,String action){
    if(nexusDownloader(pkg,action)&&"queued".equals(next)&&java.util.Set.of("running","in_progress","paused").contains(previous))return true;
    if(nexusDownloadGate(pkg,action,next))
      return previous!=null&&!terminal(previous)&&!"cancel_requested".equals(previous)&&!"not_dispatched".equals(previous);
    return canObserve(previous,next);
  }
  static boolean terminal(String value){return TERMINAL.contains(value)||"partner_not_dispatched".equals(value);}
  static boolean canObserve(String previous,String next){
    if(previous==null||next==null||!SUCCESS.contains(next)&&!FAILURE.contains(next)&&!"partner_not_dispatched".equals(next))return false;
    if(terminal(previous))return previous.equals(next);
    if("cancel_requested".equals(previous))return TERMINAL.contains(next)||"cancel_requested".equals(next);
    if("running".equals(previous)||"in_progress".equals(previous))
      return TERMINAL.contains(next)||java.util.Set.of("running","in_progress","paused","cancel_requested").contains(next);
    if("accepted".equals(previous)||"queued".equals(previous))
      return !"not_dispatched".equals(next)&&!"not_found".equals(next)&&!"status_unknown".equals(next);
    return !"status_unknown".equals(next)&&!"not_found".equals(next);
  }
  static ThreadPoolExecutor executor(){
    return new ThreadPoolExecutor(2,2,0L,TimeUnit.MILLISECONDS,
        new ArrayBlockingQueue<>(8),new ThreadPoolExecutor.AbortPolicy());
  }
}
