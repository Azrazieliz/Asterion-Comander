package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.atomic.AtomicBoolean;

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
    private ModelPose pose;

    record Clip(int index,double start,double end,int keys){
        Clip {
            if(index<0||index>=1024||keys<0||!Double.isFinite(start)||!Double.isFinite(end)||start<0||end<=start||end>1e12)
                throw new IllegalArgumentException("Invalid authored clip clock.");
        }
        double at(int phase){
            if(phase<0||phase>1000)throw new IllegalArgumentException("Sample outside the selected timeline.");
            if(phase==0)return start;
            if(phase==1000)return end;
            return start+(end-start)*(phase/1000.);
        }
        String label(int phase){return "Clip "+(index+1)+" · "+stamp(at(phase))+" s";}
        String keyLabel(int key){
            if(key<0||key>=keys)throw new IllegalArgumentException("Invalid source key.");
            return "Clip "+(index+1)+" · key "+(key+1)+" of "+keys;
        }
        String range(){return stamp(start)+" to "+stamp(end)+" seconds";}
        private static String stamp(double value){
            // Preserve very small or closely spaced source clocks instead of rounding to zero.
            return java.math.BigDecimal.valueOf(value).stripTrailingZeros().toPlainString();
        }
    }
    record Timeline(List<Clip> clips,int clip,int phase,double seconds,int key,String sourceTime){
        Timeline {
            clips=List.copyOf(clips);
            int previous=-1;
            Clip match=null;
            for(Clip candidate:clips){
                if(candidate.index()<=previous)throw new IllegalArgumentException("Repeated or unordered source clip.");
                previous=candidate.index();
                if(previous==clip)match=candidate;
            }
            boolean ok;
            if(key>=0){
                ok=match!=null&&phase==0&&key<match.keys()&&sourceTime!=null
                        &&sourceTime.matches("[0-9]{1,20}/[1-9][0-9]{0,19}")
                        &&seconds>=match.start()&&seconds<=match.end();
                if(ok){
                    String[] parts=sourceTime.split("/");
                    java.math.BigInteger n=new java.math.BigInteger(parts[0]),d=new java.math.BigInteger(parts[1]);
                    ok=n.bitLength()<=64&&d.bitLength()<=64&&seconds==n.doubleValue()/d.doubleValue();
                }
            }else{
                ok=key== -1&&"".equals(sourceTime)&&(clip== -1?phase==0&&seconds== -1:match!=null&&seconds==match.at(phase));
            }
            if(!ok)throw new IllegalArgumentException("Native sample does not match the source clock.");
        }
        static Timeline read(double[] times,int clip,int phase,double seconds,int key,String sourceTime){
            if(times==null||times.length%4!=0||times.length>4096)
                throw new IllegalArgumentException("Invalid timeline projection.");
            ArrayList<Clip> list=new ArrayList<>(times.length/4);
            for(int i=0;i<times.length;i+=4){
                int index=(int)times[i],count=(int)times[i+3];
                if(times[i]!=index||times[i+3]!=count)throw new IllegalArgumentException("Invalid clip descriptor.");
                list.add(new Clip(index,times[i+1],times[i+2],count));
            }
            return new Timeline(list,clip,phase,seconds,key,sourceTime);
        }
        String label(){
            Clip active=selected();
            if(active==null)return "";
            return key<0?active.label(phase):active.keyLabel(key)+" · "+sourceTime+" s";
        }
        int nearestPhase(){
            Clip active=selected();
            return key<0?phase:(int)Math.round(1000.*(seconds-active.start())/(active.end()-active.start()));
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
              int mode,int candidates,int width,int height,int[] argb,double[] times,int clip,int phase,double seconds,int key,String sourceTime){
            this(revision,namespace,identity,representation,form,mode,candidates,width,height,argb,
                Timeline.read(times,clip,phase,seconds,key,sourceTime));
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
    record Request(long token,int mode,String revision,int turn,String representation,int clip,int phase,int key) {}
    record Selected(String revision,String namespace,String identity,String representation,String form,
                    int mode,int candidates,int turn,Timeline timeline){
        boolean has(int candidate){return (candidate&candidates)!=0;}
        private Selected fresh(){
            return new Selected(revision,namespace,identity,representation,form,mode,candidates,turn,timeline);
        }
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

    // A drawing may temporarily cover the last selected pose. Keep just its
    // coordinates, never a bitmap, URI, native session, or another selector.
    private record ModelPose(String representation,int turn,Clip clip,int phase,double seconds,int key,String sourceTime){
        static ModelPose from(Selected model){
            if(model==null||model.mode()!=MODEL)return null;
            Timeline t=model.timeline();
            if(model.turn()==0&&t.clip()==-1)return null;
            return new ModelPose(model.representation(),model.turn(),t.selected(),t.phase(),t.seconds(),t.key(),t.sourceTime());
        }
        Request request(long token,String revision){
            return new Request(token,MODEL,revision,turn,representation,clip==null?-1:clip.index(),phase,key);
        }
        boolean matches(Frame frame){
            Timeline t=frame.timeline();
            return representation.equals(frame.representation())&&java.util.Objects.equals(clip,t.selected())
                    &&seconds==t.seconds()&&sourceTime.equals(t.sourceTime());
        }
    }
    boolean canResumePose(){
        return pending==null&&pose!=null&&selected!=null&&selected.mode()==PLATE&&selected.has(MODEL);
    }
    Request resumePose(){
        if(!canResumePose())throw new IllegalStateException("No model pose for this drawing.");
        return pending=pose.request(NEXT.incrementAndGet(),selected.revision());
    }

    // Main-thread state. A revision alone is not proof of an outstanding picker gesture.
    /** A previously accepted selection is only a pinned render request. The
     * current descriptor must independently pass the native signature, identity,
     * representation and revision checks before any new pixels are published. */
    Request restore(Selected expected){
        if(expected==null)throw new IllegalArgumentException("A pinned Character selection is required.");
        clear();selected=expected.fresh();
        return pending=new Request(NEXT.incrementAndGet(),expected.mode(),expected.revision(),expected.turn(),expected.representation(),
            expected.timeline().clip(),expected.timeline().phase(),expected.timeline().key());
    }
    Request choose(){
        clear();
        return pending=new Request(NEXT.incrementAndGet(),AUTO,"",0,"",-1,0,-1);
    }
    Request choosePinned(String revision){
        if(revision==null||!revision.matches("[0-9a-f]{64}"))throw new IllegalArgumentException("An exact source revision is required.");
        clear();return pending=new Request(NEXT.incrementAndGet(),AUTO,revision,0,"",-1,0,-1);
    }
    Request switchTo(int mode,int delta){
        if(pending!=null||selected==null)throw new IllegalStateException("Select a Character first.");
        if((mode!=MODEL&&mode!=PLATE)||!selected.has(mode)||delta< -1||delta>1
                ||(delta!=0&&(mode!=MODEL||selected.mode()!=MODEL)))
            throw new IllegalArgumentException("Unsupported Character view.");
        boolean same=selected.mode()==mode;
        return pending=new Request(NEXT.incrementAndGet(),mode,selected.revision(),
            mode==MODEL?(selected.turn()+delta)%24:0,same?selected.representation():"",
            same?selected.timeline().clip():-1,same?selected.timeline().phase():0,same?selected.timeline().key():-1);
    }
    Request viewAt(int turn){
        if(pending!=null||selected==null||selected.mode()!=MODEL)
            throw new IllegalStateException("Select the authored model first.");
        if(turn<0||turn>=24)throw new IllegalArgumentException("Invalid model angle.");
        return pending=modelView(NEXT.incrementAndGet(),turn);
    }
    private Request modelView(long token,int turn){
        return new Request(token,MODEL,selected.revision(),turn,selected.representation(),
                selected.timeline().clip(),selected.timeline().phase(),selected.timeline().key());
    }
    Request previousView(Request request){
        // Only a camera change, never a new file, drawing, clip or source key.
        if(!current(request)||selected==null||selected.mode()!=MODEL||request.mode()!=MODEL
                ||Math.floorMod(request.turn(),24)==Math.floorMod(selected.turn(),24)
                ||!request.equals(modelView(request.token(),request.turn())))return null;
        return modelView(request.token(),selected.turn());
    }
    Request sample(int clip,int phase){
        if(pending!=null||selected==null||selected.mode()!=MODEL)
            throw new IllegalStateException("Select the authored model first.");
        if(clip== -1?phase!=0:phase<0||phase>1000||selected.timeline().clips().stream().noneMatch(c->c.index()==clip))
            throw new IllegalArgumentException("Unavailable authored sample.");
        return pending=new Request(NEXT.incrementAndGet(),MODEL,selected.revision(),selected.turn(),
            selected.representation(),clip,phase,-1);
    }
    Request selectKey(int clip,int key){
        if(pending!=null||selected==null||selected.mode()!=MODEL)
            throw new IllegalStateException("Select the authored model first.");
        if(key<0||selected.timeline().clips().stream().noneMatch(c->c.index()==clip&&key<c.keys()))
            throw new IllegalArgumentException("Unavailable source key.");
        return pending=new Request(NEXT.incrementAndGet(),MODEL,selected.revision(),selected.turn(),
            selected.representation(),clip,0,key);
    }
    boolean current(Request request){return request!=null&&request==pending;}
    // Stop abandons only the unpublished request. The last accepted signed
    // pose remains visible until source access or foreground authority ends.
    void cancelPending(Request request){if(current(request))pending=null;}
    void abandonPending(){pending=null;}
    boolean busy(){return pending!=null;}
    Selected selected(){return selected;}
    // Both cursors address one signed Character, never a second cognitive
    // identity. No pixels, file handle, or pending action are copied.
    ElysiumCharacter anotherView(){
        if(pending!=null||selected==null||selected.mode()!=MODEL)
            throw new IllegalStateException("Select the authored model first.");
        ElysiumCharacter view=new ElysiumCharacter();
        view.selected=selected.fresh();
        return view;
    }
    void refocus(){
        if(pending!=null||selected==null)throw new IllegalStateException("No settled view.");
        // A dialog issued before A -> B -> A cannot control the new focus.
        selected=selected.fresh();
    }
    void clear(){pending=null;selected=null;pose=null;}
    boolean restoreView(Request request,Frame fresh){
        if(!current(request))return false;
        Request previous=previousView(request);
        if(previous==null||fresh==null||fresh.candidates()!=selected.candidates()
                ||!fresh.timeline().equals(selected.timeline())){
            clear();return false;
        }
        // Re-run the normal identity, representation and revision checks. Do
        // not call a failed angle successful or reuse a previously shown image.
        pending=previous;
        return accept(previous,fresh);
    }
    boolean accept(Request request,Frame frame){
        if(!current(request))return false;
        boolean turning=previousView(request)!=null;
        pending=null;
        boolean resuming=selected!=null&&selected.mode()==PLATE&&request.mode()==MODEL&&!request.representation().isEmpty();
        if(frame==null||!request.revision().isEmpty()&&!request.revision().equals(frame.revision())
                ||(resuming&&(pose==null||!pose.matches(frame)))
                ||turning&&(frame.candidates()!=selected.candidates()||!frame.timeline().equals(selected.timeline()))
                ||frame.timeline().key()!=request.key()||frame.timeline().clip()!=request.clip()||frame.timeline().phase()!=request.phase()
                ||request.mode()!=AUTO&&(selected==null||request.mode()!=frame.mode()
                ||!request.revision().equals(frame.revision())||!selected.namespace().equals(frame.namespace())
                ||!selected.identity().equals(frame.identity())||!selected.form().equals(frame.form())
                ||(selected.mode()==frame.mode()&&(!selected.representation().equals(frame.representation())
                    ||!selected.timeline().clips().equals(frame.timeline().clips()))))){
            clear();
            return false;
        }
        pose=frame.mode()==PLATE&&(frame.candidates()&MODEL)!=0?ModelPose.from(selected):null;
        selected=new Selected(frame.revision(),frame.namespace(),frame.identity(),frame.representation(),
                frame.form(),frame.mode(),frame.candidates(),request.turn(),frame.timeline());
        return true;
    }

    static Frame project(int descriptor,Request request){
        try(Projection projection=new Projection()){return projection.project(descriptor,request);}
    }
    /** Reserved before work is queued or a cancellation callback is exposed.
     * The native handle is independent of every view's Java request epoch. */
    static final class Projection implements AutoCloseable {
        // The native renderer is deliberately single-flight. Independent
        // manifestations keep their own cancellable reservations and provider
        // opens, then fairly share only native entry instead of failing each
        // other's valid selection when two surfaces render together.
        private static final java.util.concurrent.locks.ReentrantLock ENTRY=new java.util.concurrent.locks.ReentrantLock(true);
        private final long token=reserveProjection();
        private final AtomicBoolean closed=new AtomicBoolean();
        Projection(){if(token<=0)throw new IllegalStateException("Character projection reservation unavailable.");}
        Frame project(int descriptor,Request request){
            if(closed.get())throw new IllegalStateException("Character display cancelled.");
            try{ENTRY.lockInterruptibly();}
            catch(InterruptedException stopped){Thread.currentThread().interrupt();throw new IllegalStateException("Character display cancelled.");}
            try{
                if(closed.get())throw new IllegalStateException("Character display cancelled.");
                float yaw=(float)(request.turn()*Math.PI/12.);
                return renderSelected(descriptor,request.mode(),request.revision(),yaw,token,
                    request.representation(),request.clip(),request.phase(),request.key());
            }finally{ENTRY.unlock();}
        }
        void cancel(){ElysiumCharacter.cancel(token);}
        public void close(){if(closed.compareAndSet(false,true))releaseProjection(token);}
    }
    private static native Frame renderSelected(int descriptor,int mode,String revision,float yaw,long token,
                                         String representation,int clip,int phase,int key);
    private static native void cancel(long token);
    private static native long reserveProjection();
    private static native void releaseProjection(long token);
}
