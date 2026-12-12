package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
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

    record Clip(int index,double start,double end){
        Clip {
            if(index<0||index>=1024||!Double.isFinite(start)||!Double.isFinite(end)||start<0||end<=start||end>1e12)
                throw new IllegalArgumentException("Invalid authored clip clock.");
        }
        double at(int phase){
            if(phase<0||phase>1000)throw new IllegalArgumentException("Sample outside the selected timeline.");
            if(phase==0)return start;
            if(phase==1000)return end;
            return start+(end-start)*(phase/1000.);
        }
        String label(int phase){return "Clip "+(index+1)+" · "+stamp(at(phase))+" s";}
        String range(){return stamp(start)+" to "+stamp(end)+" seconds";}
        private static String stamp(double value){
            // Preserve very small or closely spaced source clocks instead of rounding to zero.
            return java.math.BigDecimal.valueOf(value).stripTrailingZeros().toPlainString();
        }
    }
    record Timeline(List<Clip> clips,int clip,int phase,double seconds){
        Timeline {
            clips=List.copyOf(clips);
            int previous=-1;
            Clip match=null;
            for(Clip candidate:clips){
                if(candidate.index()<=previous)throw new IllegalArgumentException("Repeated or unordered source clip.");
                previous=candidate.index();
                if(previous==clip)match=candidate;
            }
            if(clip== -1?(phase!=0||seconds!= -1):(match==null||seconds!=match.at(phase)))
                throw new IllegalArgumentException("Native phase does not match the source clock.");
        }
        static Timeline read(double[] times,int clip,int phase,double seconds){
            if(times==null||times.length%3!=0||times.length>3072)
                throw new IllegalArgumentException("Invalid timeline projection.");
            ArrayList<Clip> list=new ArrayList<>(times.length/3);
            for(int i=0;i<times.length;i+=3){
                int index=(int)times[i];
                if(times[i]!=index)throw new IllegalArgumentException("Invalid clip index.");
                list.add(new Clip(index,times[i+1],times[i+2]));
            }
            return new Timeline(list,clip,phase,seconds);
        }
        Clip selected(){
            for(Clip candidate:clips)if(candidate.index()==clip)return candidate;
            return null;
        }
    }

    record Frame(String revision,String namespace,String identity,String representation,String form,
                 int mode,int candidates,int width,int height,int[] argb,Timeline timeline){
        // Keep the JNI wire local to this constructor. Neither source frames
        // nor mutable native clock arrays become the selection state.
        Frame(String revision,String namespace,String identity,String representation,String form,
              int mode,int candidates,int width,int height,int[] argb,double[] times,int clip,int phase,double seconds){
            this(revision,namespace,identity,representation,form,mode,candidates,width,height,argb,
                Timeline.read(times,clip,phase,seconds));
        }
        Frame {
            if(revision==null||!revision.matches("[0-9a-f]{64}")||namespace==null||namespace.isBlank()
                    ||identity==null||identity.isBlank()||representation==null||representation.isBlank()
                    ||identity.equals(representation)||form==null||form.isBlank()
                    ||(mode!=PLATE&&mode!=MODEL)||(mode&candidates)==0||(candidates&~(PLATE|MODEL))!=0
                    ||timeline==null||(mode==PLATE&&!timeline.clips().isEmpty())
                    ||width<1||width>576||height<1||height>576||argb==null||argb.length!=width*height)
                throw new IllegalArgumentException("Invalid Character projection.");
        }
    }
    record Request(long token,int mode,String revision,int turn,String representation,int clip,int phase) {}
    record Selected(String revision,String namespace,String identity,String representation,String form,
                    int mode,int candidates,int turn,Timeline timeline){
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
        return pending=new Request(NEXT.incrementAndGet(),AUTO,"",0,"",-1,0);
    }
    Request switchTo(int mode,int delta){
        if(pending!=null||selected==null)throw new IllegalStateException("Select a Character first.");
        if((mode!=MODEL&&mode!=PLATE)||!selected.has(mode)||delta< -1||delta>1
                ||(delta!=0&&(mode!=MODEL||selected.mode()!=MODEL)))
            throw new IllegalArgumentException("Unsupported Character view.");
        boolean same=selected.mode()==mode;
        return pending=new Request(NEXT.incrementAndGet(),mode,selected.revision(),
            mode==MODEL?(selected.turn()+delta)%24:0,same?selected.representation():"",
            same?selected.timeline().clip():-1,same?selected.timeline().phase():0);
    }
    Request sample(int clip,int phase){
        if(pending!=null||selected==null||selected.mode()!=MODEL)
            throw new IllegalStateException("Select the authored model first.");
        if(clip== -1?phase!=0:phase<0||phase>1000||selected.timeline().clips().stream().noneMatch(c->c.index()==clip))
            throw new IllegalArgumentException("Unavailable authored sample.");
        return pending=new Request(NEXT.incrementAndGet(),MODEL,selected.revision(),selected.turn(),
            selected.representation(),clip,phase);
    }
    boolean current(Request request){return request!=null&&request==pending;}
    boolean busy(){return pending!=null;}
    Selected selected(){return selected;}
    void clear(){pending=null;selected=null;}
    boolean accept(Request request,Frame frame){
        if(!current(request))return false;
        pending=null;
        if(frame==null||frame.timeline().clip()!=request.clip()||frame.timeline().phase()!=request.phase()
                ||request.mode()!=AUTO&&(selected==null||request.mode()!=frame.mode()
                ||!request.revision().equals(frame.revision())||!selected.namespace().equals(frame.namespace())
                ||!selected.identity().equals(frame.identity())||!selected.form().equals(frame.form())
                ||(selected.mode()==frame.mode()&&(!selected.representation().equals(frame.representation())
                    ||!selected.timeline().clips().equals(frame.timeline().clips()))))){
            selected=null;
            return false;
        }
        selected=new Selected(frame.revision(),frame.namespace(),frame.identity(),frame.representation(),
                frame.form(),frame.mode(),frame.candidates(),request.turn(),frame.timeline());
        return true;
    }

    static Frame project(int descriptor,Request request){
        float yaw=(float)(request.turn()*Math.PI/12.);
        return renderAt(descriptor,request.mode(),request.revision(),yaw,request.token(),
            request.representation(),request.clip(),request.phase());
    }
    private static native Frame renderAt(int descriptor,int mode,String revision,float yaw,long token,
                                         String representation,int clip,int phase);
    static native void cancel(long token);
}
