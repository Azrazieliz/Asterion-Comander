package com.asterion.control;
import android.net.Uri;
import android.os.SystemClock;
import java.util.concurrent.atomic.*;
final class ElysiumCameraHandoffHost{
    private static void require(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args){
        AtomicBoolean current=new AtomicBoolean(true);
        AtomicInteger delivered=new AtomicInteger();
        var request=ElysiumCameraHandoff.open("draft",current::get,photo->{require(photo!=null&&"question".equals(photo.question()));delivered.incrementAndGet();return true;});
        require(request!=null&&"draft".equals(request.draft()));
        require(ElysiumCameraHandoff.claim(request.id)==request);
        require(ElysiumCameraHandoff.claim(request.id)==null);
        long now=SystemClock.elapsedRealtime();
        var preview=new ElysiumCameraHandoff.PreviewProof("a".repeat(64),"b".repeat(64),100,90,90,80,now);
        require(!request.complete(new Uri(),"question",request.requested-1,now,now,preview));
        require(!request.complete(new Uri(),"question",now,now,now,null));
        require(!request.complete(new Uri(),"question",now,now,now,new ElysiumCameraHandoff.PreviewProof("a".repeat(64),"b".repeat(64),100,90,110,80,now)));
        require(request.complete(new Uri(),"question",now,now,now,preview));
        require(delivered.get()==1&&!request.current()&&request.draft().isEmpty());request.cancel();require(delivered.get()==1);
        var revoked=ElysiumCameraHandoff.open("other",current::get,photo->{throw new AssertionError("revoked delivery");});
        require(ElysiumCameraHandoff.claim(revoked.id)==revoked);
        current.set(false);now=SystemClock.elapsedRealtime();require(!revoked.complete(new Uri(),"question",now,now,now,new ElysiumCameraHandoff.PreviewProof("a".repeat(64),"b".repeat(64),100,90,90,80,now)));revoked.cancel();
        require(ElysiumCameraHandoff.claim(revoked.id)==null);
        current.set(true);var canceled=ElysiumCameraHandoff.open("draft",current::get,photo->{require(photo==null);delivered.incrementAndGet();return true;});
        canceled.cancel();canceled.cancel();require(delivered.get()==2&&ElysiumCameraHandoff.claim(canceled.id)==null);
        System.out.println("Elysium one-shot camera handoff lifecycle passed");
    }
}
