package com.asterion.control;

import java.util.HashSet;
import java.util.Set;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** One explicitly requested, volatile forward search. Read effects separately
 * from dispatch receipts. Only a settled new layout may justify another input. */
final class ControlScreenSearch {
    private ControlScreenSearch(){}
    record Scope(String pkg,int window,long generation) {
        static Scope of(JSONObject receipt)throws Exception{
            JSONObject access=receipt.getJSONObject("accessibility");
            String pkg=access.getString("foreground_package");
            int window=access.getInt("window_id");
            if(pkg.isBlank()||window<0||!access.getBoolean("available"))throw new SecurityException();
            return new Scope(pkg,window,receipt.getJSONObject("pixels").getLong("generation"));
        }
    }
    record Sample(long elapsed,String signature,String rows,ControlScreenTranslation.Region evidence){}
    interface Host {
        long now();
        void pause(long ms)throws InterruptedException;
        JSONObject observe()throws Exception;
        boolean advance(Scope scope,Sample before,BooleanSupplier cancelled)throws Exception;
        default JSONObject temporal(JSONObject request,BooleanSupplier stopped)throws Exception{return null;}
    }
    enum Status { FOUND, AMBIGUOUS, INCOMPLETE, BLOCKED, UNKNOWN, REPEATED, EXPIRED }
    record Outcome(Status status,int attempts,int transitions,String evidence){
        String summary(){
            String reason=switch(status){
                case FOUND -> "The exact label was visible in two successive readings.\n"+evidence;
                case AMBIGUOUS -> "Several visible items share that label.\n"+evidence;
                case INCOMPLETE -> "The visible layout was incomplete, so I stopped.";
                case BLOCKED -> "I couldn’t establish a unique permitted forward scroll.";
                case UNKNOWN -> "I couldn’t verify a new stable layout. I stopped without repeating the scroll.";
                case REPEATED -> "A previous layout reappeared. I stopped to avoid a loop.";
                case EXPIRED -> "The live search ended before I could verify the target.";
            };
            return reason+"\nScroll requests: "+attempts+". Observed layout transitions: "+transitions+".";
        }
    }
    private static Sample sample(JSONObject receipt,Scope scope,ControlScreenTranslation.Pin pin)throws Exception{
        if(receipt==null||!scope.equals(Scope.of(receipt)))throw new SecurityException("screen_window_changed");
        var layout=ControlScreenTranslation.layout(receipt,pin);
        if(layout==null)throw new SecurityException("screen_observation_revoked");
        JSONObject scene=new JSONObject(layout.text());
        if(scene.getBoolean("truncated")||scene.getJSONArray("nodes").length()==0)return null;
        String rows=receipt.getJSONArray("text_regions").toString();
        String signature=ControlCognitiveTasks.requestSha256(new JSONObject().put("nodes",scene.getJSONArray("nodes")));
        scene.put("literal",true);
        return new Sample(receipt.getJSONObject("pixels").getLong("elapsed_ms"),signature,rows,
            new ControlScreenTranslation.Region(scene.toString(),"Sampled layout",true));
    }
    // Two complete readings may agree on the exact visible targets even when
    // unrelated parts of the screen are changing. This only permits a read,
    // never a new scroll; the native receipt is still checked below.
    private static String targets(Sample sample,String label)throws Exception{
        JSONArray nodes=new JSONObject(sample.evidence().text()).getJSONArray("nodes");
        JSONArray matches=new JSONArray();
        for(int i=0;i<nodes.length();i++){
            JSONObject node=nodes.getJSONObject(i);
            if(label.equals(node.getString("text")))matches.put(node);
        }
        return matches.length()==0?null:matches.toString();
    }
    private static boolean stableTargets(Sample a,Sample b,String label)throws Exception{
        String first=targets(a,label);
        return first!=null&&first.equals(targets(b,label));
    }
    static Outcome run(String label,Scope scope,ControlScreenTranslation.Pin pin,BooleanSupplier cancelled,
                       Host host,ControlScreenTranslation.DialogueWorker kernel)throws Exception{
        if(label==null||label.isBlank()||!label.equals(label.strip())||label.length()>2048||
            pin==null||scope.generation()!=pin.generation())throw new IllegalArgumentException("invalid_search");
        long deadline=host.now()+30000,after=host.now();
        BooleanSupplier stop=()->cancelled.getAsBoolean()||Thread.currentThread().isInterrupted()||!pin.current();
        Set<String> seen=new HashSet<>();
        Sample before=null,previous=null;
        int attempts=0,transitions=0;
        long settleBy=after+3500;
        var temporal=new ControlScreenTemporal();
        try{
        while(host.now()<deadline){
            if(stop.getAsBoolean())throw new InterruptedException("screen_search_retired");
            if(host.now()>=settleBy)return new Outcome(before==null?Status.EXPIRED:Status.UNKNOWN,attempts,transitions,"");
            host.pause(previous==null?110:170);
            if(stop.getAsBoolean())throw new InterruptedException("screen_search_retired");
            JSONObject receipt=host.observe(); Sample current=sample(receipt,scope,pin);
            if(current==null)return new Outcome(Status.INCOMPLETE,attempts,transitions,"");
            if(current.elapsed()<=after||previous!=null&&current.elapsed()<=previous.elapsed())continue;
            temporal.accept(receipt,label,host::temporal,stop); if(host.now()>=deadline)break;
            boolean whole=previous!=null&&previous.signature().equals(current.signature());
            boolean targetStable=!whole&&previous!=null&&stableTargets(previous,current,label);
            if(!whole&&!targetStable){previous=current;continue;}
            if(whole){
                if(before!=null&&before.signature().equals(current.signature()))continue;
                if(!seen.add(current.signature()))return new Outcome(Status.REPEATED,attempts,transitions,"");
                if(before!=null)transitions++;
            }
            // Each reading enters the existing native workspace with a new
            // source digest. Screen strings cannot become instructions.
            var dialogue=new ControlScreenTranslation.Dialogue(current.evidence(),pin);
            JSONObject result;
            try{result=dialogue.ask(label,stop,kernel);}finally{dialogue.retire();}
            if(result==null)throw new SecurityException("missing_screen_receipt");
            JSONObject answers=result.getJSONObject("answers"),layout=answers.getJSONObject("layout");
            if(!"screen-layout-reading".equals(answers.opt("status"))||!"literal".equals(layout.opt("operation"))||
                !Boolean.FALSE.equals(answers.opt("externalEffectsAuthorized"))||
                !layout.getString("sourceRoot").equals(result.getJSONObject("reviewedEvidence")
                    .getJSONArray("sourceReceipts").getJSONObject(0).getString("sourceRoot")))throw new SecurityException();
            JSONArray matches=layout.getJSONArray("matches"),nodes=new JSONObject(current.evidence().text()).getJSONArray("nodes");
            int verified=0;
            for(int i=0;i<nodes.length();i++)if(label.equals(nodes.getJSONObject(i).getString("text"))){
                if(matches.getJSONObject(verified++).getInt("index")!=i)throw new SecurityException();
            }
            if(verified!=matches.length())throw new SecurityException();
            if(stop.getAsBoolean())throw new InterruptedException("screen_search_retired");
            if(verified>0)return new Outcome(verified==1?Status.FOUND:Status.AMBIGUOUS,attempts,transitions,
                ControlCognitivePresentation.interaction(result).text()+(verified==1?temporal.motionText():""));
            if(!whole)throw new SecurityException("stable_target_receipt_mismatch");
            if(host.now()>=deadline)break;
            attempts++;
            boolean accepted;
            try{accepted=host.advance(scope,current,()->stop.getAsBoolean()||host.now()>=deadline);}
            catch(IllegalStateException uncertain){return new Outcome(Status.UNKNOWN,attempts,transitions,"");}
            if(!accepted)return new Outcome(Status.BLOCKED,attempts,transitions,"");
            before=current;previous=null;after=host.now();settleBy=after+3500;temporal.restart();
        }
        return new Outcome(Status.EXPIRED,attempts,transitions,"");
        }finally{temporal.retire();}
    }
}
