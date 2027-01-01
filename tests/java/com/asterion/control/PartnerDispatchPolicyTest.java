package com.asterion.control;
import java.util.ArrayList;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Future;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
public final class PartnerDispatchPolicyTest {
  private static void check(boolean ok){if(!ok)throw new AssertionError();}
  public static void main(String[] args)throws Exception{
    check(PartnerDispatchPolicy.approved("a","a","a"));
    check(!PartnerDispatchPolicy.approved("a","","a"));
    check(!PartnerDispatchPolicy.approved("a","b","a"));
    check(!PartnerDispatchPolicy.approved("a","a","b"));
    check(!PartnerDispatchPolicy.approved("","",""));
    check(PartnerDispatchPolicy.routeConflict(true,true,true,1)==null);
    check("ambiguous_partner_action_name".equals(PartnerDispatchPolicy.routeConflict(true,true,true,2)));
    check("signed_partner_contract_changed".equals(PartnerDispatchPolicy.routeConflict(true,false,true,1)));
    check("action_not_advertised".equals(PartnerDispatchPolicy.routeConflict(true,true,false,1)));
    check("signed_capabilities_unavailable".equals(PartnerDispatchPolicy.routeConflict(false,true,true,1)));
    check(PartnerDispatchPolicy.sameOperationAuthority("grant",5,15,"grant",5,15));
    check(!PartnerDispatchPolicy.sameOperationAuthority("grant",5,15,"new-grant",5,15));
    check(!PartnerDispatchPolicy.sameOperationAuthority("grant",5,15,"grant",6,15));
    check(!PartnerDispatchPolicy.sameOperationAuthority("grant",5,15,"grant",5,16));
    check(!PartnerDispatchPolicy.sameOperationAuthority("",-1,0,"grant",5,15));
    check(!PartnerDispatchPolicy.sameOperationAuthority("legacy",5,0,"legacy",5,0));
    check(PartnerDispatchPolicy.exactReceiptIdentity("job-001","job-001"));
    check(!PartnerDispatchPolicy.exactReceiptIdentity("job-001","job-002"));
    check(!PartnerDispatchPolicy.exactReceiptIdentity("job-001",null));
    check(!PartnerDispatchPolicy.exactReceiptIdentity("8",8));
    check(PartnerDispatchPolicy.matchingOptionalReceiptField("rounder.inventory.page",false,null));
    check(PartnerDispatchPolicy.matchingOptionalReceiptField("rounder.inventory.page",true,"rounder.inventory.page"));
    check(!PartnerDispatchPolicy.matchingOptionalReceiptField("rounder.inventory.page",true,"rounder.inventory.meta"));
    check(!PartnerDispatchPolicy.matchingOptionalReceiptField("com.asterion.nexus",true,"com.asterion.other"));
    check(!PartnerDispatchPolicy.matchingOptionalReceiptField("com.asterion.nexus",true,null));
    String binding="com.asterion.nexus/rounder.inventory.page";
    check(PartnerDispatchPolicy.cancellationConflict(binding+"|running",binding,true)==null);
    check("completed".equals(PartnerDispatchPolicy.cancellationConflict(binding+"|completed",binding,true)));
    check("cancelled".equals(PartnerDispatchPolicy.cancellationConflict(binding+"|cancelled",binding,true)));
    check("cancel_requested".equals(PartnerDispatchPolicy.cancellationConflict(binding+"|cancel_requested",binding,true)));
    check(PartnerDispatchPolicy.cancellationConflict(binding+"|submitted_unknown",binding,true)==null);
    check("receipt_authority_changed".equals(PartnerDispatchPolicy.cancellationConflict(binding+"|",binding,true)));
    check("not_dispatched".equals(PartnerDispatchPolicy.cancellationConflict(binding+"|not_dispatched",binding,true)));
    check("receipt_authority_changed".equals(PartnerDispatchPolicy.cancellationConflict(binding+"|running",binding,false)));
    check("receipt_authority_changed".equals(PartnerDispatchPolicy.cancellationConflict(binding+"2|running",binding,true)));
    check("receipt_authority_changed".equals(PartnerDispatchPolicy.cancellationConflict(null,binding,true)));
    check(PartnerDispatchPolicy.validReceipt(true,"completed"));
    check(!PartnerDispatchPolicy.validReceipt(true,"failed"));
    check(!PartnerDispatchPolicy.validReceipt(false,"completed"));
    check(!PartnerDispatchPolicy.validReceipt(true,""));
    check(!PartnerDispatchPolicy.validReceipt(true,null));
    check(PartnerDispatchPolicy.validReceipt(false,"outcome_unknown"));
    check(PartnerDispatchPolicy.canObserve("accepted","running"));
    check(PartnerDispatchPolicy.canObserve("running","completed"));
    check(!PartnerDispatchPolicy.canObserve("running","queued"));
    check(PartnerDispatchPolicy.canObserve("running","queued","com.asterion.nexus","download.enqueue"));
    check(!PartnerDispatchPolicy.canObserve("completed","queued","com.asterion.nexus","download.enqueue"));
    check(!PartnerDispatchPolicy.canObserve("completed","running"));
    check(!PartnerDispatchPolicy.canObserve("completed","failed"));
    check(PartnerDispatchPolicy.canObserve("cancel_requested","cancelled"));
    check(!PartnerDispatchPolicy.canObserve("cancel_requested","running"));
    ThreadPoolExecutor executor=PartnerDispatchPolicy.executor();
    CountDownLatch started=new CountDownLatch(2),release=new CountDownLatch(1);
    try{
      for(int i=0;i<2;i++)executor.submit(()->{started.countDown();release.await();return null;});
      check(started.await(5,TimeUnit.SECONDS));
      ArrayList<Future<?>> queued=new ArrayList<>();
      for(int i=0;i<8;i++)queued.add(executor.submit(()->{}));
      check(executor.getQueue().size()==8);
      try{executor.submit(()->{});throw new AssertionError("unbounded queue");}
      catch(RejectedExecutionException expected){}
      check(queued.get(0).cancel(true));
      executor.purge();
      check(executor.getQueue().size()==7);
      Future<?> replacement=executor.submit(()->{});
      release.countDown();
      replacement.get(5,TimeUnit.SECONDS);
      check(queued.get(0).isCancelled());
    }finally{release.countDown();executor.shutdownNow();}
    System.out.println("PartnerDispatchPolicy: approval, saturation and cancellation passed");
  }
}
