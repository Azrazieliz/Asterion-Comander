package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Locale;
import java.util.function.BooleanSupplier;

/** One objective's explicitly reviewed source references. The existing
 * encrypted project store owns originals. The native workspace receives
 * exact temporary evidence; a browser page or document cannot issue commands. */
final class ControlReviewedEvidence {
    private record Pin(String project,String id,String sha256){}
    /** Only source identities survive a delivered turn. No original text or
     * pixels are held by this lease. The specialist project store revalidates
     * each exact source before the shared context may be reused. */
    static final class Validation{
        private final Context app;private final java.util.List<Pin> pins;
        Validation(Context app,java.util.List<Pin> pins){this.app=app;this.pins=java.util.List.copyOf(pins);}
        boolean current(){
            try{for(Pin pin:pins)if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,pin.project(),pin.id(),pin.sha256()))return false;return true;}
            catch(Exception unavailable){return false;}
        }
    }
    private final Context app;
    private final ArrayList<Pin> pins=new ArrayList<>();
    private final HashSet<String> roots=new HashSet<>();
    private final JSONArray sources=new JSONArray();
    private String imageSummary="",imageEvidence="";
    ControlReviewedEvidence(Context context){app=context.getApplicationContext();}
    static String sha(String text)throws Exception{
        StringBuilder out=new StringBuilder(64);
        for(byte b:MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8)))
            out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private void addProject(String project,String id,String expected,String kind,String language,String label)throws Exception{
        String original=ControlAssistantMemory.readProjectSource(app,project,id),digest=sha(original);
        if(expected!=null&&!expected.equals(digest))throw new SecurityException("reviewed_source_revision_changed");
        if(!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,id,digest))
            throw new SecurityException("reviewed_source_revision_revoked");
        String root="reviewed-project:"+sha(project+"\n"+id+"\n"+digest);
        if(!roots.add(root))return;
        String body="browser-capture".equals(kind)?original.substring(BrowserResearchText.validateCapture(original)):original;
        pins.add(new Pin(project,id,digest));
        JSONObject evidence=new JSONObject().put("sourceRoot",root).put("sourceRevision",digest)
            .put("sourceSha256",sha(body)).put("kind",kind).put("text",body);
        if(!language.isEmpty())evidence.put("language",language);
        if(!label.isEmpty())evidence.put("label",label);
        sources.put(evidence);
    }
    void document(String project,String id,String name)throws Exception{
        if(id.isEmpty())return;
        String language=SourceStructureLookup.language(name);
        addProject(project,id,null,language.isEmpty()?"document":"code-source",language,name);
    }
    void documents(String project,AssistantProjectSelection selected,BooleanSupplier cancelled)throws Exception{
        if(selected==null)return;
        if(!project.equals(selected.project))throw new SecurityException("selected_document_scope");
        Runtime runtime=Runtime.getRuntime();
        long available=runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory());
        // Multiple transient UTF-8/UTF-16 and JSON representations coexist.
        // Admission uses current physical process memory, not a document count.
        if(selected.bytes()>Math.max(0,available)/8)throw new IllegalStateException("reviewed_project_source_memory");
        for(AssistantProjectSelection.Ref ref:selected.refs){
            if(cancelled.getAsBoolean())throw new InterruptedException("reviewed_source_cancelled");
            String language=SourceStructureLookup.language(ref.name());
            addProject(project,ref.id(),ref.sha256(),language.isEmpty()?"document":"code-source",language,ref.name());
        }
    }
    void captures(AssistantResearchSelection selected)throws Exception{
        if(selected==null)return;
        for(int i=0;i<selected.ids.size();i++)
            addProject(BrowserResearchText.PROJECT,selected.ids.get(i),selected.digests.get(i),"browser-capture","","");
    }
    private static JSONObject observed(String root,String name,long value)throws Exception{
        return new JSONObject().put("id",root+":"+name).put("atom",new JSONObject().put("predicate",name)
            .put("arguments",new JSONArray().put("image").put(value)).put("negative",false))
            .put("epistemic","observed").put("sources",new JSONArray().put(root));
    }
    void image(String question,OnDeviceVisionImage frame,BooleanSupplier cancelled)throws Exception{
        ControlImageMeasurements.Result measured=ControlImageMeasurements.inspect(question,
            frame.originalWidth,frame.originalHeight,frame.width,frame.height,frame.rgb,cancelled);
        imageSummary=measured.answer();imageEvidence=ControlImageMeasurements.bindFrameEvidence(measured.evidence(),frame.sha256);
        String root="reviewed-image:"+frame.sha256,body=imageEvidence+"\n"+imageSummary;
        if(!roots.add(root))throw new SecurityException("duplicate_reviewed_image");
        JSONArray facts=new JSONArray().put(observed(root,"width",frame.originalWidth))
            .put(observed(root,"height",frame.originalHeight)).put(observed(root,"sample_width",frame.width))
            .put(observed(root,"sample_height",frame.height));
        sources.put(new JSONObject().put("sourceRoot",root).put("sourceRevision",frame.sha256)
            .put("sourceSha256",sha(body)).put("kind","local-image-measurement").put("text",body).put("facts",facts));
    }
    JSONArray sources(){return sources;}
    String imageSummary(){return imageSummary;}
    String imageEvidence(){return imageEvidence;}
    void inherit(Validation prior){if(prior!=null)for(Pin pin:prior.pins)if(!pins.contains(pin))pins.add(pin);}
    Validation validation(){return new Validation(app,pins);}
    boolean current(){return validation().current();}
    void requireCurrent(){if(!current())throw new SecurityException("reviewed_source_revision_revoked");}
    static String summary(JSONObject response,int limit){
        JSONObject evidence=response.optJSONObject("reviewedEvidence");
        if(evidence==null)return "";
        StringBuilder out=new StringBuilder("Reviewed evidence: ").append(evidence.optInt("sourcesIntegrated",0))
            .append(" of ").append(evidence.optInt("sourcesTotal",0)).append(" sources integrated into the same native objective.");
        JSONArray receipts=evidence.optJSONArray("sourceReceipts");
        for(int i=0;receipts!=null&&i<receipts.length();i++){
            JSONObject row=receipts.optJSONObject(i);if(row==null)continue;
            String detail="\n"+(i+1)+". "+row.optString("kind","source")+" · "+row.optInt("assertionCount",0)+" assertions, "
                +row.optInt("ruleCount",0)+" rules, "+row.optInt("unresolvedSpans",0)+" unresolved spans";
            if(out.length()+detail.length()>limit-100)break;out.append(detail);
        }
        out.append("\nExternal source truth and general image understanding are not independently established.");
        return out.length()<=limit?out.toString():"Reviewed source processing returned; open exact evidence for details.";
    }
}
