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
    check(PartnerDispatchPolicy.validReceipt(true,"completed"));
    check(!PartnerDispatchPolicy.validReceipt(true,"failed"));
    check(!PartnerDispatchPolicy.validReceipt(false,"completed"));
    check(!PartnerDispatchPolicy.validReceipt(true,""));
    check(!PartnerDispatchPolicy.validReceipt(true,null));
    check(PartnerDispatchPolicy.validReceipt(false,"outcome_unknown"));
    check(PartnerDispatchPolicy.canObserve("accepted","running"));
    check(PartnerDispatchPolicy.canObserve("running","completed"));
    check(!PartnerDispatchPolicy.canObserve("running","queued"));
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
