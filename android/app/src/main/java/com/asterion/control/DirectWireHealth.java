package com.asterion.control;

import java.util.concurrent.atomic.AtomicReference;

/** Atomic session-bound authenticated wire evidence. A retired socket, a
 * prior handshake or an unrelated route can never refresh a new session. */
final class DirectWireHealth {
    record Observation(Object identity,long wireWall,long wireElapsed,long pongWall,
                       boolean awaitingPing,long pingWall,long pingElapsed) {
        boolean fresh(long now,long window){
            return identity!=null&&wireElapsed>=0&&VpnEvidencePolicy.freshNativeWire(wireWall,now-wireElapsed,window);
        }
        boolean pingExpired(long now,long grace){
            return awaitingPing&&(now<pingElapsed||now-pingElapsed>grace);
        }
    }
    private final AtomicReference<Observation> current=new AtomicReference<>();
    Observation snapshot(){return current.get();}
    boolean active(Object identity){Observation value=current.get();return value!=null&&value.identity()==identity;}
    void authenticated(Object identity,long wall,long elapsed){
        if(identity==null||wall<=0||elapsed<0)throw new IllegalArgumentException("wire_identity");
        current.set(new Observation(identity,wall,elapsed,0,false,0,0));
    }
    void clear(){current.set(null);}
    void retire(Object identity){
        current.updateAndGet(value->value!=null&&value.identity()==identity?null:value);
    }
    boolean frame(Object identity,long wall,long elapsed,boolean pong,boolean acknowledgesPing){
        while(true){
            Observation old=current.get();if(old==null||old.identity()!=identity||elapsed<old.wireElapsed()||wall<=0)return false;
            Observation next=new Observation(identity,wall,elapsed,pong?wall:old.pongWall(),
                !acknowledgesPing&&old.awaitingPing(),acknowledgesPing?0:old.pingWall(),acknowledgesPing?0:old.pingElapsed());
            if(current.compareAndSet(old,next))return true;
        }
    }
    boolean ping(Object identity,long wall,long elapsed){
        while(true){
            Observation old=current.get();if(old==null||old.identity()!=identity||old.awaitingPing()||wall<=0||elapsed<old.wireElapsed())return false;
            Observation next=new Observation(identity,old.wireWall(),old.wireElapsed(),old.pongWall(),true,wall,elapsed);
            if(current.compareAndSet(old,next))return true;
        }
    }
}
