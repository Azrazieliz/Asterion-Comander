package com.asterion.control;

import java.util.concurrent.Executor;

/** Foreground ownership and local readiness for normal Chat. UI calls are serialized;
 * opening the encrypted stores, linking JNI, and changing worker admission are not UI work. */
final class AssistantChatStartup<T> {
    enum State {
        STOPPED("Native Chat", ""),
        OPENING("Opening native Chat…", "Opening private on-device Chat. You can draft a message while it loads."),
        STORAGE_UNAVAILABLE("Retry native Chat", "Couldn’t open private on-device Chat. Tap Retry native Chat. Your draft is unchanged."),
        NATIVE_UNAVAILABLE("Retry native Chat", "Couldn’t verify the local Chat engine. Retry native Chat; there is no remote fallback. Your draft is unchanged."),
        READY("Asterion", "");

        final String label,notice;
        State(String label,String notice){this.label=label;this.notice=notice;}
    }
    interface Host<T> {
        T open();
        boolean nativeLoaded();
        void attach(T runtime);
        void detach(T runtime);
    }
    private static final class Attempt { volatile boolean stopped; }
    private final Executor io,ui;
    private final Host<T> host;
    private final Runnable changed;
    private Attempt attempt;
    private T attached;
    private State state=State.STOPPED;

    AssistantChatStartup(Executor io,Executor ui,Host<T> host,Runnable changed){
        this.io=io;this.ui=ui;this.host=host;this.changed=changed;
    }

    State state(){return state;}
    boolean ready(){return state==State.READY;}
    boolean attached(){return attached!=null;}
    T attachedRuntime(){return attached;}

    void start(){
        if(attempt!=null||attached!=null)return;
        Attempt ticket=new Attempt();attempt=ticket;state=State.OPENING;changed.run();
        io.execute(()->open(ticket));
    }

    private void open(Attempt ticket){
        if(ticket.stopped)return;
        T runtime=null;
        State outcome=State.STORAGE_UNAVAILABLE;
        try{
            T local=host.open();
            if(ticket.stopped)return;
            boolean loaded=host.nativeLoaded();
            if(ticket.stopped)return;
            if(loaded){
                host.attach(local);
                runtime=local;
                outcome=State.READY;
            }else outcome=State.NATIVE_UNAVAILABLE;
        }catch(RuntimeException unavailable){
            // Opening a private store never resets it and never admits a chat turn.
        }catch(LinkageError unavailable){
            outcome=State.NATIVE_UNAVAILABLE;
        }
        T result=runtime;State status=outcome;
        if(ticket.stopped){
            if(result!=null)host.detach(result);
            return;
        }
        ui.execute(()->{
            if(attempt!=ticket){
                if(result!=null)io.execute(()->host.detach(result));
                return;
            }
            attempt=null;attached=result;state=status;changed.run();
        });
    }

    void stop(){
        if(attempt!=null){attempt.stopped=true;attempt=null;}
        T prior=attached;attached=null;state=State.STOPPED;
        if(prior!=null)io.execute(()->host.detach(prior));
    }
}
