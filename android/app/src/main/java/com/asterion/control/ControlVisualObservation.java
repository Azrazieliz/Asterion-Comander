package com.asterion.control;

import java.util.ArrayList;
import java.util.Iterator;
import java.util.Set;
import java.util.UUID;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.ScheduledThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** Immediate use of an explicitly supplied acquired model on an existing
 * authorized screen publication. No model activation, source retention, task,
 * sensor permission, or action authority is created by this bridge. */
final class ControlVisualObservation {
    interface NativeCall { JSONObject call(JSONObject request)throws Exception; }
    private static final ScheduledThreadPoolExecutor MONITOR=new ScheduledThreadPoolExecutor(1,r->{
        Thread thread=new Thread(r,"control-visual-observation-stop");thread.setDaemon(true);return thread;
    });
    static {MONITOR.setRemoveOnCancelPolicy(true);}
    private ControlVisualObservation(){}

    /** A JSON copy is data, never a delivery capability. This metadata-only
     * receipt has no raw Frame/raster and remains owned by the immediate UI. */
    private static final class Receipt extends JSONObject {
        final CaptureService.ObservationLease lease,prior;
        final BooleanSupplier stopped;
        final ControlAccessibilityService accessibility;
        Receipt(JSONObject data,CaptureService.ObservationLease lease,BooleanSupplier stopped,
                ControlAccessibilityService accessibility,CaptureService.ObservationLease prior)throws Exception{
            super(data,ControlVisualObservation.keys(data));this.lease=lease;this.stopped=stopped;this.accessibility=accessibility;this.prior=prior;
        }
        boolean sources(){
            return !stopped(stopped)&&(accessibility==null||accessibility==ControlAccessibilityService.active)&&(prior==null||prior.authorized());
        }
    }
    /** Freshness is required for computation and initial delivery. */
    static boolean current(JSONObject receipt){
        return receipt instanceof Receipt&&((Receipt)receipt).sources()&&((Receipt)receipt).lease.current()
            &&(((Receipt)receipt).prior==null||((Receipt)receipt).prior.current());
    }
    /** Only an already delivered timestamped, read-only view may use this
     * check. It cannot admit another computation or create a fresh sample. */
    static boolean authorized(JSONObject receipt){
        return receipt instanceof Receipt&&((Receipt)receipt).sources()&&((Receipt)receipt).lease.authorized();
    }

    static JSONObject interpret(JSONObject request,BooleanSupplier stopped,NativeCall kernel)throws Exception{
        requireKeys(request,Set.of("operation","model","requestId"));
        if(!"perception.screen.interpret".equals(request.optString("operation")))
            throw new IllegalArgumentException("screen_interpret_operation_required");
        requireRunning(stopped);
        JSONObject model=request.getJSONObject("model");validateModel(model,stopped);
        String revision=model.getString("revision");
        String id=request.has("requestId")?request.getString("requestId"):UUID.randomUUID().toString();
        if(id.isEmpty()||id.length()>128||id.chars().anyMatch(Character::isISOControl))
            throw new IllegalArgumentException("bounded_transient_request_id_required");

        CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
        CaptureService.ObservationLease lease=CaptureService.observationLease(frame);
        requireCurrent(lease,stopped);
        ControlAccessibilityService accessibility=ControlAccessibilityService.active;
        ControlScreenContext.PriorScene previous=ControlScreenContext.previousScene(frame,stopped);
        JSONObject observed;
        try{observed=ControlScreenContext.observe(frame,stopped);}
        catch(java.util.concurrent.CancellationException cancelled){requireRunning(stopped);throw cancelled;}
        // The lifetime of the JPEG ends with measurement. The monitor and
        // delivered receipt retain only the unforgeable capture lease.
        frame=null;
        requireCurrent(lease,stopped);
        if(!observed.optBoolean("ok")||!observed.getJSONObject("pixels").optBoolean("available"))
            throw new SecurityException("screen_observation_authority_lost");
        JSONObject nativeObservation=observed.optJSONObject("native_observation");
        JSONObject scene=nativeObservation==null?null:nativeObservation.optJSONObject("multiscaleScene");
        JSONObject interpretation;
        JSONObject temporal=null;
        CaptureService.ObservationLease priorLease=null;
        if(scene==null||!scene.optBoolean("available")){
            interpretation=unavailable("native_scene_unavailable",revision);
        }else{
            if(!"asterion.control.multiscale-scene/1".equals(scene.optString("schema")))
                throw new SecurityException("original_native_scene_required");
            long memory=Math.min(64L<<20,Math.max(0,Runtime.getRuntime().maxMemory()-
                (Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory()))/4);
            JSONObject computation=new JSONObject().put("operation","cognition.visual.recognize").put("requestId",id)
                .put("model",model).put("observation",scene).put("grant",new JSONObject().put("memoryBytes",memory));
            AtomicBoolean signalled=new AtomicBoolean();Thread worker=Thread.currentThread();
            ScheduledFuture<?> monitor=null;
            // A cancellation that raced before prepare has no native entry
            // yet. Recheck the persistent owner flag AFTER prepare so it can
            // never be erased by that late preparation.
            kernel.call(signal("foundation.prepare",id));
            try{
                requireCurrent(lease,stopped);
                monitor=MONITOR.scheduleWithFixedDelay(()->{
                    if((stopped(stopped)||worker.isInterrupted()||!lease.current())&&signalled.compareAndSet(false,true)){
                        try{kernel.call(signal("foundation.cancel",id));}
                        catch(Exception|LinkageError unavailable){signalled.set(false);}
                    }
                },0,25,TimeUnit.MILLISECONDS);
                requireCurrent(lease,stopped);
                try{
                    interpretation=kernel.call(computation);
                    requireCurrent(lease,stopped);
                    verifyInterpretation(interpretation,scene,revision);
                    interpretation.put("layoutHypotheses",layout(interpretation,()->stopped(stopped)||!lease.current()));
                    requireCurrent(lease,stopped);
                    // The preceding explicit observation is a second source,
                    // not a history buffer or authority inherited from this one.
                    if(previous!=null&&previous.lease().current()&&"capture_native_raster".equals(scene.optString("pixelSource"))){
                        try{
                            JSONObject compared=kernel.call(new JSONObject().put("operation","cognition.visual.track").put("requestId",id)
                                .put("previous",previous.scene()).put("current",scene)
                                .put("grant",new JSONObject().put("memoryBytes",memory)));
                            requireCurrent(lease,stopped);
                            if(previous.lease().current()){
                                verifyTemporal(compared,previous.scene(),scene);
                                temporal=compared;priorLease=previous.lease();
                            }
                        }catch(InterruptedException stoppedWork){throw stoppedWork;}
                        catch(SecurityException invalid){throw invalid;}
                        catch(Exception|LinkageError unavailable){
                            requireCurrent(lease,stopped);
                            // A temporal resource/availability failure does
                            // not erase the current source's valid result.
                        }
                    }
                }catch(InterruptedException stoppedWork){throw stoppedWork;}
                catch(SecurityException invalidAuthority){throw invalidAuthority;}
                catch(Exception|LinkageError unavailable){
                    requireCurrent(lease,stopped);
                    String message=unavailable.getMessage();
                    interpretation=unavailable(message!=null&&message.startsWith("E_")?
                        message.substring(0,Math.min(512,message.length())):"native_visual_interpretation_unavailable",revision);
                }
            }finally{
                if(monitor!=null)monitor.cancel(false);
                try{kernel.call(signal("foundation.release",id));}catch(Exception|LinkageError activeOwnsSignal){}
            }
        }
        requireCurrent(lease,stopped);
        // Accessibility is a separate authority and does not become OCR by
        // taking part in a screen observation. Recheck after the longer call.
        if(accessibility!=ControlAccessibilityService.active){
            observed.put("text_regions",new JSONArray()).put("accessibility",new JSONObject().put("available",false));
            accessibility=null;
        }else if(!observed.optJSONObject("accessibility").optBoolean("available"))accessibility=null;
        if(temporal!=null&&priorLease!=null&&priorLease.current()){
            observed.put("visualTemporal",temporal);
        }else{
            observed.put("visualTemporal",new JSONObject().put("state","unavailable")
                .put("reason","no_current_comparable_prior_scene_or_computation_unavailable")
                .put("actionsAuthorized",false));
            priorLease=null;
        }
        observed.put("visualInterpretation",interpretation);
        Receipt receipt=new Receipt(observed,lease,stopped,accessibility,priorLease);
        if(!current(receipt))throw new SecurityException("screen_interpretation_expired_before_delivery");
        return receipt;
    }
    // Screen content never enters durable discourse. These hypotheses are
    // consumed only inside the time-limited, source-checked observation.
    private record Box(JSONObject region,int left,int top,int right,int bottom){}
    private static JSONArray bounds(int left,int top,int right,int bottom){
        return new JSONArray().put(left).put(top).put(right).put(bottom);
    }
    private static JSONObject runEvidence(ControlVisualLineLayout.Run run)throws Exception{
        JSONArray ids=new JSONArray();
        for(ControlVisualLineLayout.Glyph glyph:run.glyphs())ids.put(glyph.id());
        return new JSONObject().put("regions",ids).put("candidate",run.candidate())
            .put("bounds",bounds(run.left(),run.top(),run.right(),run.bottom()));
    }
    private static JSONObject finishLine(ArrayList<Box> line,boolean common,JSONArray readings,JSONArray comparisons,
                                         JSONArray groups,JSONArray associations,JSONObject previous,BooleanSupplier stop)throws Exception{
        if(line.isEmpty())return null;
        JSONArray members=new JSONArray();ArrayList<ControlVisualLineLayout.Glyph> glyphs=new ArrayList<>();
        boolean eligible=true;
        for(Box box:line){
            requireRunning(stop);JSONObject r=box.region();
            String id=r.getString("region");members.put(id);
            if(!"acquired-match".equals(r.opt("state"))||!"glyph".equals(r.opt("candidateKind"))||
                !Boolean.TRUE.equals(r.opt("acquisitionEligibleGeometry"))||!(r.opt("candidateLabel") instanceof String)){
                eligible=false;continue;
            }
            glyphs.add(new ControlVisualLineLayout.Glyph(id,r.getString("candidateLabel"),box.left(),box.top(),box.right(),box.bottom()));
        }
        JSONObject group=new JSONObject().put("regions",members).put("readingEstablished",false)
            .put("state",!common?"no_common_baseline_band":"unconfirmed_glyphs");
        groups.put(group);
        // Missing or ambiguous components may change the reading of every
        // run. Never silently omit them from a concatenated candidate.
        if(!common||!eligible)return null;
        ControlVisualLineLayout.Result measured=ControlVisualLineLayout.measure(glyphs,stop);
        JSONArray runs=new JSONArray(),gaps=new JSONArray();
        for(ControlVisualLineLayout.Run run:measured.runs()){
            requireRunning(stop);runs.put(runEvidence(run));
        }
        for(ControlVisualLineLayout.Gap gap:measured.gaps()){
            requireRunning(stop);gaps.put(new JSONObject().put("before",gap.before()).put("after",gap.after())
                .put("pixels",gap.pixels()).put("followingGlyphHeight",gap.followingHeight()).put("separated",gap.separated()));
        }
        group.put("state",measured.state()).put("runs",runs).put("gaps",gaps);
        if(measured.runs().size()!=1){
            // A geometric association is not a reading or a quantity. A
            // separated number and unit might be distinct columns.
            if(measured.runs().size()==2){
                String number=measured.runs().get(0).candidate(),unit=measured.runs().get(1).candidate();
                if(number.matches("^[+-]?[0-9]+(?:[.,][0-9]+)?$")&&
                    Set.of("mm","cm","m","km","ms","s","min","mg","g","kg").contains(unit))
                    associations.put(new JSONObject().put("numberRun",runs.getJSONObject(0)).put("unitRun",runs.getJSONObject(1))
                        .put("state","geometric_association_only").put("quantityEstablished",false));
            }
            return null;
        }
        JSONObject row=runs.getJSONObject(0);
        String text=row.getString("candidate");JSONArray ids=row.getJSONArray("regions");
        readings.put(row);
        java.util.regex.Matcher m=java.util.regex.Pattern.compile("^([+-]?[0-9]+(?:[.,][0-9]+)?)(mm|cm|m|km|ms|s|min|mg|g|kg)$").matcher(text);
        if(!m.matches())return null;
        String unit=m.group(2);
        String dimension=switch(unit){case "mg","g","kg"->"mass";case "ms","s","min"->"time";default->"length";};
        String factor=switch(unit){case "mm","mg","ms"->"0.001";case "cm"->"0.01";case "km","kg"->"1000";case "min"->"60";default->"1";};
        // A single punctuation mark with three following digits is also
        // consistent with a grouping separator. Preserve that ambiguity.
        if(m.group(1).matches(".*[.,][0-9]{3}"))return null;
        java.math.BigDecimal magnitude=new java.math.BigDecimal(m.group(1).replace(',','.')).multiply(new java.math.BigDecimal(factor));
        row.put("dimension",dimension).put("unit",unit).put("normalizedDecimal",magnitude.toPlainString());
        if(previous!=null&&dimension.equals(previous.optString("dimension"))){
            int relation=new java.math.BigDecimal(previous.getString("normalizedDecimal")).compareTo(magnitude);
            comparisons.put(new JSONObject().put("upper",previous.getJSONArray("regions")).put("lower",ids)
                .put("upperCandidate",previous.getString("candidate")).put("lowerCandidate",text.toString())
                .put("relation",relation<0?"<":relation>0?">":"=").put("dimension",dimension));
        }
        return row;
    }
    static JSONObject layout(JSONObject view,BooleanSupplier stop)throws Exception{
        JSONArray readings=new JSONArray(),comparisons=new JSONArray(),groups=new JSONArray(),associations=new JSONArray();
        JSONObject out=new JSONObject().put("lines",readings).put("relations",comparisons)
            .put("horizontalGroups",groups).put("quantityAssociations",associations).put("actionsAuthorized",false)
            .put("textEstablished",false).put("modelRevision",view.opt("modelRevision"))
            .put("observationDigest",view.opt("observationDigest"));
        JSONObject coverage=view.optJSONObject("coverage");JSONArray regions=view.optJSONArray("regions");
        if(coverage==null||!Boolean.TRUE.equals(coverage.opt("complete"))||regions==null)return out;
        ArrayList<Box> sorted=new ArrayList<>();
        for(int i=0;i<regions.length();i++){
            requireRunning(stop);JSONObject r=regions.getJSONObject(i);
            JSONArray b=r.optJSONArray("nativeBounds");if(b==null||b.length()!=4)return out;
            Box box=new Box(r,b.getInt(0),b.getInt(1),b.getInt(2),b.getInt(3));
            if(box.left()<0||box.top()<0||box.right()<=box.left()||box.bottom()<=box.top())return out;
            sorted.add(box);
        }
        sorted.sort(java.util.Comparator.comparingInt(Box::top));
        int bottom=-1,commonEnd=Integer.MAX_VALUE;boolean common=true;
        ArrayList<Box> line=new ArrayList<>();JSONObject previous=null;
        for(Box b:sorted){
            requireRunning(stop);
            if(!line.isEmpty()&&b.top()>=bottom){
                previous=finishLine(line,common,readings,comparisons,groups,associations,previous,stop);
                line.clear();commonEnd=Integer.MAX_VALUE;common=true;
            }
            commonEnd=Math.min(commonEnd,b.bottom());common&=b.top()<commonEnd;
            bottom=Math.max(bottom,b.bottom());line.add(b);
        }
        finishLine(line,common,readings,comparisons,groups,associations,previous,stop);
        return out;
    }
    private static JSONObject signal(String operation,String id)throws Exception{
        return new JSONObject().put("operation",operation).put("requestId",id);
    }
    private static JSONObject unavailable(String reason,String revision)throws Exception{
        return new JSONObject().put("state","unavailable").put("reason",reason).put("modelRevision",revision)
            .put("actionsAuthorized",false).put("rawPixelsRetained",false).put("independentQualification",false)
            .put("generalVisualUnderstanding",false).put("semanticActionIdentityEstablished",false);
    }
    private static void requireCurrent(CaptureService.ObservationLease lease,BooleanSupplier stopped)throws Exception{
        requireRunning(stopped);
        if(lease==null||!lease.current())throw new SecurityException("fresh_authorized_screen_observation_required");
    }
    private static boolean stopped(BooleanSupplier check){
        try{return check!=null&&check.getAsBoolean();}catch(RuntimeException unavailable){return true;}
    }
    private static void requireRunning(BooleanSupplier check)throws InterruptedException{
        if(Thread.currentThread().isInterrupted()||stopped(check))throw new InterruptedException("screen_interpretation_cancelled");
    }
    private static void requireKeys(JSONObject value,Set<String> allowed){
        for(Iterator<String> keys=value.keys();keys.hasNext();)if(!allowed.contains(keys.next()))
            throw new SecurityException("unexpected_visual_request_field");
    }
    private static void validateModel(JSONObject model,BooleanSupplier stopped)throws Exception{
        requireKeys(model,Set.of("state","revision"));
        Object revision=model.get("revision");
        if(!(revision instanceof String)||!((String)revision).matches("[0-9a-f]{64}"))
            throw new IllegalArgumentException("sealed_acquired_visual_model_required");
        JSONObject state=model.getJSONObject("state");requireKeys(state,Set.of("schema","examples","generation"));
        if(!Set.of("asterion.control.visual-memory/1","asterion.control.visual-memory/2","asterion.control.visual-memory/3","asterion.control.visual-memory/4","asterion.control.visual-memory/5").contains(state.optString("schema",""))||!integer(state.get("generation")))
            throw new IllegalArgumentException("acquired_visual_model_schema_required");
        JSONArray examples=state.getJSONArray("examples");
        for(int i=0;i<examples.length();i++){
            requireRunning(stopped);
            JSONObject example=examples.getJSONObject(i);
            requireKeys(example,Set.of("id","sourceRoot","label","kind","shape","descriptorDigest","partition"));
            if(!"acquisition".equals(example.optString("partition")))throw new SecurityException("visual_acquisition_sources_required");
            JSONObject shape=example.getJSONObject("shape");
            switch(shape.optString("schema","")){
                case "asterion.control.visual-profile/1":
                    requireKeys(shape,Set.of("schema","columns","rows","width","height","area","polarity"));break;
                case "asterion.control.visual-spatial-moments/1":
                    requireKeys(shape,Set.of("schema","moments","perimeter","width","height","area","polarity","powers"));break;
                case "asterion.control.visual-topology/1":
                    requireKeys(shape,Set.of("schema","moments","perimeter","width","height","area","polarity","faces2x2","holes"));break;
                case "asterion.control.visual-geometry/1":
                    requireKeys(shape,Set.of("schema","moments","perimeter","width","height","area","polarity"));break;
                case "asterion.control.visual-shape/1":
                    requireKeys(shape,Set.of("schema","occupancy","width","height","area","polarity"));break;
                default:throw new SecurityException("unsupported_visual_representation");
            }
        }
        // The native consumer verifies the exact revision digest, descriptor
        // digests, source evidence, dimensions and all acquired alternatives.
    }
    private static boolean integer(Object value){
        return value instanceof Number&&!(value instanceof Float)&&!(value instanceof Double)&&
            value.toString().matches("[0-9]+");
    }
    private static void verifyInterpretation(JSONObject result,JSONObject scene,String revision)throws Exception{
        if(result==null||!"asterion.control.visual-interpretation/1".equals(result.optString("schema"))||
                !"interpreted".equals(result.optString("state"))||!revision.equals(result.optString("modelRevision"))||
                !same(scene.getJSONObject("source"),result.optJSONObject("source")))
            throw new SecurityException("native_visual_source_or_model_mismatch");
        for(String flag:new String[]{"actionsAuthorized","rawPixelsRetained","independentQualification",
                "generalVisualUnderstanding","semanticActionIdentityEstablished","digestEstablishesCaptureAuthority"})
            if(!Boolean.FALSE.equals(result.opt(flag)))throw new SecurityException("unsupported_native_visual_authority_claim");
    }
    private static void verifyTemporal(JSONObject result,JSONObject before,JSONObject after)throws Exception{
        if(result==null||!"asterion.control.visual-temporal/1".equals(result.optString("schema"))||
            !"compared".equals(result.optString("state"))||!same(before.getJSONObject("source"),result.optJSONObject("previousSource"))||
            !same(after.getJSONObject("source"),result.optJSONObject("currentSource"))||
            result.optJSONArray("correspondences")==null||result.optJSONObject("previousCoverage")==null||
            result.optJSONObject("currentCoverage")==null)
            throw new SecurityException("native_temporal_source_mismatch");
        for(String flag:new String[]{"actionsAuthorized","rawPixelsRetained","missingRegionsAreAbsentObjects","digestEstablishesCaptureAuthority"})
            if(!Boolean.FALSE.equals(result.opt(flag)))throw new SecurityException("unsupported_native_temporal_authority_claim");
        JSONArray rows=result.getJSONArray("correspondences");
        for(int i=0;i<rows.length();i++)if(!Boolean.FALSE.equals(rows.getJSONObject(i).opt("objectIdentityEstablished")))
            throw new SecurityException("unsupported_native_temporal_identity_claim");
    }
    private static boolean same(Object expected,Object actual)throws Exception{
        if(expected instanceof JSONObject&&actual instanceof JSONObject){
            JSONObject a=(JSONObject)expected,b=(JSONObject)actual;if(a.length()!=b.length())return false;
            for(Iterator<String> keys=a.keys();keys.hasNext();){String key=keys.next();if(!b.has(key)||!same(a.get(key),b.get(key)))return false;}
            return true;
        }
        if(expected instanceof JSONArray&&actual instanceof JSONArray){
            JSONArray a=(JSONArray)expected,b=(JSONArray)actual;if(a.length()!=b.length())return false;
            for(int i=0;i<a.length();i++)if(!same(a.get(i),b.get(i)))return false;return true;
        }
        if(expected instanceof Number&&actual instanceof Number)return expected.toString().equals(actual.toString());
        return expected==actual||(expected!=null&&expected.equals(actual));
    }
    private static String[] keys(JSONObject data){
        ArrayList<String> keys=new ArrayList<>();for(Iterator<String> i=data.keys();i.hasNext();)keys.add(i.next());
        return keys.toArray(new String[0]);
    }
}
