package com.asterion.control;

import java.util.concurrent.atomic.AtomicLong;

/**
 * Display state for a single foreground workspace, not a second identity or a
 * library. No URI, trust root or serialized source goes through this boundary.
 * Only the Android picker adapter can supply the borrowed descriptor.
 */
final class ElysiumCharacter {
    static final int AUTO=0, PLATE=1, MODEL=2;
    private static final AtomicLong NEXT=new AtomicLong();
    private Request pending;
    private Selected selected;

    record Frame(String revision,String namespace,String identity,String representation,String form,
                 int mode,int candidates,int width,int height,int[] argb){
        Frame {
            if(revision==null||!revision.matches("[0-9a-f]{64}")||namespace==null||namespace.isBlank()
                    ||identity==null||identity.isBlank()||representation==null||representation.isBlank()
                    ||identity.equals(representation)||form==null||form.isBlank()
                    ||(mode!=PLATE&&mode!=MODEL)||(mode&candidates)==0||(candidates&~(PLATE|MODEL))!=0
                    ||width<1||width>576||height<1||height>576||argb==null||argb.length!=width*height)
                throw new IllegalArgumentException("Invalid Character projection.");
        }
    }
    record Request(long token,int mode,String revision,int turn) {}
    record Selected(String revision,String namespace,String identity,String representation,String form,
                    int mode,int candidates,int turn){
        boolean has(int candidate){return (candidate&candidates)!=0;}
        String displayName(){
            // The name is untrusted display text, never an action, label markup or file path.
            StringBuilder title=new StringBuilder();
            form.codePoints().filter(c->!Character.isISOControl(c)&&Character.getType(c)!=Character.FORMAT
                    &&Character.getType(c)!=Character.LINE_SEPARATOR&&Character.getType(c)!=Character.PARAGRAPH_SEPARATOR)
                .limit(80).forEach(title::appendCodePoint);
            String name=title.toString().strip();
            return name.isEmpty()?"K01 Character":name;
        }
    }

    // Main-thread state. A revision alone is not proof of an outstanding picker gesture.
    Request choose(){
        selected=null;
        return pending=new Request(NEXT.incrementAndGet(),AUTO,"",0);
    }
    Request switchTo(int mode,int delta){
        if(pending!=null||selected==null)throw new IllegalStateException("Select a Character first.");
        if((mode!=MODEL&&mode!=PLATE)||!selected.has(mode)||delta< -1||delta>1
                ||(delta!=0&&(mode!=MODEL||selected.mode()!=MODEL)))
            throw new IllegalArgumentException("Unsupported Character view.");
        return pending=new Request(NEXT.incrementAndGet(),mode,selected.revision(),
            mode==MODEL?(selected.turn()+delta)%24:0);
    }
    boolean current(Request request){return request!=null&&request==pending;}
    boolean busy(){return pending!=null;}
    Selected selected(){return selected;}
    void clear(){pending=null;selected=null;}
    boolean accept(Request request,Frame frame){
        if(!current(request))return false;
        pending=null;
        if(frame==null||request.mode()!=AUTO&&(selected==null||request.mode()!=frame.mode()
                ||!request.revision().equals(frame.revision())||!selected.namespace().equals(frame.namespace())
                ||!selected.identity().equals(frame.identity())||!selected.form().equals(frame.form())
                ||(selected.mode()==frame.mode()&&!selected.representation().equals(frame.representation())))){
            selected=null;
            return false;
        }
        selected=new Selected(frame.revision(),frame.namespace(),frame.identity(),frame.representation(),
                frame.form(),frame.mode(),frame.candidates(),request.turn());
        return true;
    }

    static Frame project(int descriptor,Request request){
        float yaw=(float)(request.turn()*Math.PI/12.);
        return render(descriptor,request.mode(),request.revision(),yaw,request.token());
    }
    private static native Frame render(int descriptor,int mode,String revision,float yaw,long token);
    static native void cancel(long token);
}
