package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.List;

/** A source-verified editable candidate can exist while the broader objective
 * is unresolved. Export is independently authorized by the owner document
 * picker and never implied by generating or previewing a draft. */
final class AssistantNativePublication {
    private static String hash(String s)throws Exception{return java.util.HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8)));}
    private static boolean yes(JSONObject o,String k){return Boolean.TRUE.equals(o.opt(k));}
    private static boolean no(JSONObject o,String k){return Boolean.FALSE.equals(o.opt(k));}
    private static String normalized(String text){return text.replaceAll("(?U)\\s+"," ").strip();}
    private static List<String> paragraphs(JSONObject v)throws Exception{
        JSONArray retained=v.optJSONArray("reviewedDocumentParagraphs");
        if(retained!=null){ArrayList<String> out=new ArrayList<>();for(int i=0;i<retained.length();i++){String p=retained.getString(i);if(p.isBlank()||!p.equals(normalized(p)))throw new SecurityException("publication_retained_paragraph_changed");out.add(p);}return out;}
        JSONArray blocks=v.optJSONArray("copyBlocks");ArrayList<String> out=new ArrayList<>();
        for(int i=0;blocks!=null&&i<blocks.length();i++){JSONObject block=blocks.getJSONObject(i);String t=block.getString("copyText"),kind=block.getString("kind");
            if("derived-native-section-title".equals(kind)){if(!t.startsWith("## "))throw new SecurityException("publication_heading_trace_changed");t=t.substring(3);}
            else if(!"native-argument-paragraph".equals(kind)||!block.getString("answerPointer").matches("/answers/sections/[0-9]+/paragraphs/[0-9]+"))throw new SecurityException("publication_paragraph_trace_changed");
            if(t.isBlank()||!t.equals(normalized(t)))throw new SecurityException("publication_copy_normalization_changed");out.add(t);}
        return out;
    }
    static JSONObject fromResult(JSONObject envelope,String exactQuestion){
        if(envelope==null)return null;
        try{
            JSONObject r="asterion.control.interaction-result/1".equals(envelope.opt("schema"))?envelope:envelope.optJSONObject("result");
            if(r==null||!"asterion.control.interaction-result/1".equals(r.opt("schema")))return null;
            ControlObjectiveOutcome.View view=ControlObjectiveOutcome.inspect(r);
            if(view.present()&&!view.valid()||view.valid()&&(view.suspended()||view.awaitingAction()||"deleted".equals(view.processing())))return null;
            if(!"answered".equals(r.opt("state"))&&!(view.present()&&view.valid()&&"unresolved".equals(view.processing())))return null;
            JSONObject answers=r.optJSONObject("answers");if(answers==null)return null;
            JSONObject v=answers.optJSONObject("nativePublication");if(v==null){JSONObject skill=AssistantNativeSkillPublication.fromResult(r,exactQuestion);if(skill!=null)return skill;JSONObject visual=AssistantNativeVisualDocumentPublication.fromResult(r,exactQuestion);return visual!=null?visual:AssistantNativeOfficePublication.fromResult(r,exactQuestion);}JSONObject safe=restore(v);if(safe==null)return null;
            JSONObject grounding=r.optJSONObject("grounding");if(grounding==null||!safe.optString("sourceRoot").equals(grounding.optString("utteranceSource")))return null;
            if(exactQuestion!=null&&!exactQuestion.isBlank()&&!safe.optString("originalObjectiveSha256").equals(hash(exactQuestion))&&!safe.optString("originalObjectiveSha256").equals(hash(exactQuestion.strip())))return null;
            if(!answers.optString("reportDigest").equals(safe.optString("reportDigest")))return null;
            JSONArray traces=v.getJSONArray("sourceTrace"),blocks=v.getJSONArray("copyBlocks"),sections=answers.getJSONArray("sections");ArrayList<String> pointers=new ArrayList<>();
            for(int i=0;i<sections.length();i++){JSONObject section=sections.getJSONObject(i);pointers.add("/answers/sections/"+i+"/title");for(int j=0;j<section.getJSONArray("paragraphs").length();j++)pointers.add("/answers/sections/"+i+"/paragraphs/"+j);}
            if(traces.length()!=pointers.size()||blocks.length()!=pointers.size()||pointers.isEmpty())return null;
            byte[] copy=v.getString("sourceCopy").getBytes(StandardCharsets.UTF_8);int offset=0;ArrayList<String> exactParagraphs=new ArrayList<>();
            try{for(int i=0;i<traces.length();i++){
                JSONObject row=traces.getJSONObject(i),block=blocks.getJSONObject(i);String pointer=row.getString("pointer");if(!pointer.equals(block.getString("answerPointer"))||!pointer.equals(pointers.get(i)))return null;
                String[] parts=pointer.split("/");JSONObject section=sections.getJSONObject(Integer.parseInt(parts[3]));boolean title=parts[4].equals("title");
                String exact=title?section.getString("title"):section.getJSONArray("paragraphs").getString(Integer.parseInt(parts[5]));if(!exact.equals(row.getString("originalValue")))return null;
                JSONArray span=block.getJSONArray("copyByteSpan");int start=span.getInt(0),end=span.getInt(1);if(start<0||end<=start||end>copy.length||start!=offset)return null;
                String text=new String(copy,start,end-start,StandardCharsets.UTF_8),plain=normalized(exact);
                if(!text.equals(block.getString("copyText"))||!text.equals((title?"## ":"")+plain))return null;
                exactParagraphs.add(plain);offset=end+(i+1<traces.length()?1:0);if(i+1<traces.length()&&(end>=copy.length||copy[end]!='\n'))return null;
            }
            if(offset!=copy.length||!exactParagraphs.equals(paragraphs(v)))return null;
            // Decode only in this native-result admission worker and on
            // an explicitly selected export. Rendering chat never expands
            // all DOCX byte carriers/XML for every message.
            JSONArray offered=safe.optJSONArray("actualEditableDocumentArtifacts"),checked=new JSONArray();
            for(int i=0;offered!=null&&i<offered.length();i++)try{JSONObject row=offered.getJSONObject(i);if(AssistantNativeDocx.exact(row,exactParagraphs)!=null)checked.put(row);}catch(Exception|OutOfMemoryError unavailable){/* HTML remains an exact independently reviewed candidate. */}
            safe.remove("actualEditableDocumentArtifacts");if(checked.length()>0)safe.put("actualEditableDocumentArtifacts",checked);
            safe.put("reviewedDocumentParagraphs",new JSONArray(exactParagraphs)).put("sourceCopySha256",NexusLibraryProtocol.hash(copy))
                .put("nativeAnswerSha256",hash(r.optString("answer",""))).put("nativeProcessingState",view.present()?view.processing():r.optString("state"))
                .put("nativeObjectiveCompleteAtDelivery",view.present()&&view.valid()&&view.objectiveComplete());
            if(answers.optJSONObject("actualPublicationContentBasis")!=null)safe.put("actualPublicationContentBasis",new JSONObject(answers.getJSONObject("actualPublicationContentBasis").toString()));
            return safe;
            }finally{java.util.Arrays.fill(copy,(byte)0);}
        }catch(Exception|OutOfMemoryError e){return null;}
    }
    static JSONObject restore(JSONObject v){
        if(v==null)return null;
        try{
            if(AssistantNativeOfficePublication.supports(v)||AssistantNativeVisualDocumentPublication.supports(v)||AssistantNativeSkillPublication.supports(v)){
                JSONObject safe=AssistantNativeOfficePublication.supports(v)?AssistantNativeOfficePublication.restore(v):AssistantNativeSkillPublication.supports(v)?AssistantNativeSkillPublication.restore(v):AssistantNativeVisualDocumentPublication.restore(v);if(safe==null)return null;
                JSONObject binding=safe.optJSONObject("deliveryBinding");if(binding!=null&&(!"asterion.control.host-reviewed-publication-delivery/1".equals(binding.opt("schema"))||!receiptDigest(safe).equals(binding.opt("nativePublicationReceiptSha256"))||!binding.optString("displaySha256").matches("[0-9a-f]{64}")||!no(binding,"externalEffectsAuthorized")))return null;
                return safe;
            }
            if(!"asterion.control.native-conversation-publication/1".equals(v.opt("schema"))||!yes(v,"actualSourceTraceVerified")||!yes(v,"allNativeSectionsPreserved")||!yes(v,"sourceAnswerPreserved")||!no(v,"originalObjectiveFulfillmentEstablished")||!no(v,"externalEffectsAuthorized")||!no(v,"publicationAuthorized"))return null;
            String root=v.getString("sourceRoot"),question=v.getString("originalObjectiveSha256"),report=v.getString("reportDigest");if(!root.matches("(utterance|transient):[0-9a-f]{64}")||!question.matches("[0-9a-f]{64}")||!report.matches("[0-9a-f]{64}"))return null;
            JSONObject candidate=v.getJSONObject("candidate");if(!"asterion.control.local-visual-document/1".equals(candidate.opt("schema"))||!"editorial-publication".equals(candidate.opt("sourceKind"))||!yes(candidate,"actualDocumentSourceCreated")||!no(candidate,"actualVisualRenderedInThisRequest")||!no(candidate,"externalEffectsAuthorized")||!no(candidate,"publicationAuthorized")||!root.equals(candidate.optString("sourceRoot")))return null;
            JSONArray files=candidate.getJSONArray("generatedFiles");if(files.length()!=1)return null;JSONObject file=files.getJSONObject(0);String source=file.getString("source");if(!"visual.html".equals(file.opt("path"))||!"text/html".equals(file.opt("mime"))||source.getBytes(StandardCharsets.UTF_8).length>ProjectSourceText.MAX_ARRAY_BYTES||!hash(source).equals(file.getString("sha256")))return null;
            JSONObject safe=new JSONObject().put("schema",v.getString("schema")).put("sourceRoot",root).put("originalObjectiveSha256",question).put("reportDigest",report).put("candidate",new JSONObject(candidate.toString())).put("actualSourceTraceVerified",true).put("allNativeSectionsPreserved",true).put("sourceAnswerPreserved",true).put("originalObjectiveFulfillmentEstablished",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
            List<String> expected=paragraphs(v);JSONArray editable=v.optJSONArray("actualEditableDocumentArtifacts"),accepted=new JSONArray();java.util.HashSet<String> names=new java.util.HashSet<>();
            for(int i=0;editable!=null&&i<editable.length();i++){
                JSONObject row=editable.getJSONObject(i);String filename=row.getString("filename"),pin=row.getString("sha256"),encoding=row.getString("bytes");long bytes=row.getLong("byteLength");
                if(!yes(row,"actualOriginalTraceVerified")||!no(row,"publicationAuthorized")||!AssistantNativeDocx.MIME.equals(row.opt("mime"))||!"base64".equals(row.opt("encoding"))||!filename.matches("[A-Za-z0-9][A-Za-z0-9._-]*\\.docx")||
                    !pin.matches("[0-9a-f]{64}")||bytes<1||bytes>ProjectSourceText.MAX_ARRAY_BYTES||encoding.length()!=((bytes+2)/3)*4||!names.add(filename))continue;
                JSONArray claimed=row.getJSONArray("expectedParagraphs");if(claimed.length()!=expected.size())continue;boolean same=true;for(int j=0;j<expected.size();j++)if(!expected.get(j).equals(claimed.getString(j))){same=false;break;}if(!same)continue;
                // The exact carrier is kept, not rendered or treated as a
                // qualified document merely because metadata was restored.
                accepted.put(new JSONObject().put("filename",filename).put("mime",AssistantNativeDocx.MIME).put("encoding","base64").put("byteLength",bytes).put("sha256",pin).put("bytes",encoding).put("expectedParagraphs",new JSONArray(expected)).put("actualOriginalTraceVerified",true).put("publicationAuthorized",false));
            }
            if(accepted.length()>0)safe.put("actualEditableDocumentArtifacts",accepted);
            if(!expected.isEmpty())safe.put("reviewedDocumentParagraphs",new JSONArray(expected));
            for(String key:new String[]{"sourceCopySha256","nativeAnswerSha256"})if(v.has(key)){String pin=v.getString(key);if(!pin.matches("[0-9a-f]{64}"))return null;safe.put(key,pin);}
            if(v.has("nativeProcessingState"))safe.put("nativeProcessingState",v.getString("nativeProcessingState"));
            if(v.has("nativeObjectiveCompleteAtDelivery"))safe.put("nativeObjectiveCompleteAtDelivery",v.getBoolean("nativeObjectiveCompleteAtDelivery"));
            if(v.optJSONObject("actualPublicationContentBasis")!=null)safe.put("actualPublicationContentBasis",new JSONObject(v.getJSONObject("actualPublicationContentBasis").toString()));
            JSONObject binding=v.optJSONObject("deliveryBinding");if(binding!=null){
                if(!"asterion.control.host-reviewed-publication-delivery/1".equals(binding.opt("schema"))||!receiptDigest(safe).equals(binding.opt("nativePublicationReceiptSha256"))||!binding.optString("displaySha256").matches("[0-9a-f]{64}")||!no(binding,"externalEffectsAuthorized"))return null;
                safe.put("deliveryBinding",new JSONObject(binding.toString()));
            }
            return safe;
        }catch(Exception|OutOfMemoryError e){return null;}
    }
    private static String receiptDigest(JSONObject safe)throws Exception{
        if(AssistantNativeSkillPublication.supports(safe))return AssistantNativeSkillPublication.receipt(safe);
        if(AssistantNativeOfficePublication.supports(safe))return AssistantNativeOfficePublication.receipt(safe);
        if(AssistantNativeVisualDocumentPublication.supports(safe))return AssistantNativeVisualDocumentPublication.receipt(safe);
        JSONArray inventory=new JSONArray();JSONObject html=safe.getJSONObject("candidate").getJSONArray("generatedFiles").getJSONObject(0);
        inventory.put(new JSONObject().put("filename","asterion.html").put("mime","text/html").put("sha256",html.getString("sha256")));
        JSONArray carriers=safe.optJSONArray("actualEditableDocumentArtifacts");for(int i=0;carriers!=null&&i<carriers.length();i++){JSONObject row=carriers.getJSONObject(i);inventory.put(new JSONObject().put("filename",row.getString("filename")).put("mime",row.getString("mime")).put("sha256",row.getString("sha256")).put("byteLength",row.getLong("byteLength")));}
        return ControlCognitiveTasks.requestSha256(new JSONObject().put("sourceRoot",safe.getString("sourceRoot")).put("originalObjectiveSha256",safe.getString("originalObjectiveSha256")).put("reportDigest",safe.getString("reportDigest"))
            .put("sourceCopySha256",safe.optString("sourceCopySha256")).put("nativeAnswerSha256",safe.optString("nativeAnswerSha256")).put("nativeProcessingState",safe.optString("nativeProcessingState"))
            .put("nativeObjectiveCompleteAtDelivery",safe.optBoolean("nativeObjectiveCompleteAtDelivery")).put("reviewedDocumentParagraphs",safe.opt("reviewedDocumentParagraphs"))
            .put("actualPublicationContentBasis",safe.opt("actualPublicationContentBasis")).put("artifactInventory",inventory));
    }
    /** Bind only after the actual native result has been visibly delivered
     * into this exact canonical message; not an authority to open/write. */
    static JSONObject bindToMessage(JSONObject original,AssistantConversation.Message source){
        JSONObject safe=restore(original);if(safe==null||source==null||!"assistant".equals(source.role)||!safe.has("nativeAnswerSha256")||!safe.has("sourceCopySha256"))return null;
        try{
            JSONObject current=ControlObjectiveOutcome.restorePresentationSummary(source.nativeOutcomePresentation,source.text);
            boolean office=AssistantNativeOfficePublication.supports(safe)||AssistantNativeVisualDocumentPublication.supports(safe);
            boolean skill=AssistantNativeSkillPublication.supports(safe);
            boolean draft=skill||office||!"completed".equals(source.state)||current!=null&&!Boolean.TRUE.equals(current.opt("objectiveComplete"));
            if(skill){if(!java.util.Set.of("completed","unresolved").contains(source.state))return null;}
            else if(office){if(!java.util.Set.of("completed","unresolved").contains(source.state)||current!=null&&Boolean.TRUE.equals(current.opt("objectiveComplete")))return null;}
            else if(draft&&(!"unresolved".equals(source.state)||current==null||Boolean.TRUE.equals(current.opt("objectiveComplete"))))return null;
            String evidence=current==null?"":ControlCognitiveTasks.requestSha256(current);
            JSONObject binding=new JSONObject().put("schema","asterion.control.host-reviewed-publication-delivery/1").put("messageId",source.id).put("messageState",source.state)
                .put("displaySha256",hash(source.text)).put("objectivePresentationSha256",evidence).put("nativePublicationReceiptSha256",receiptDigest(safe))
                .put("draft",draft).put("externalEffectsAuthorized",false);
            return safe.put("deliveryBinding",binding);
        }catch(Exception unavailable){return null;}
    }
    private static boolean currentBinding(JSONObject safe,AssistantConversation.Message source)throws Exception{
        if(!"assistant".equals(source.role)||!java.util.Set.of("completed","unresolved").contains(source.state))return false;
        JSONObject b=safe.optJSONObject("deliveryBinding");
        boolean office=AssistantNativeOfficePublication.supports(safe)||AssistantNativeVisualDocumentPublication.supports(safe);
        boolean skill=AssistantNativeSkillPublication.supports(safe);
        if(b==null)return !office&&!skill&&"completed".equals(source.state); // Encrypted historical v1 publication: no draft authority.
        JSONObject current=ControlObjectiveOutcome.restorePresentationSummary(source.nativeOutcomePresentation,source.text);
        String evidence=current==null?"":ControlCognitiveTasks.requestSha256(current);
        return source.id.equals(b.opt("messageId"))&&source.state.equals(b.opt("messageState"))&&hash(source.text).equals(b.opt("displaySha256"))&&
            evidence.equals(b.opt("objectivePresentationSha256"))&&receiptDigest(safe).equals(b.opt("nativePublicationReceiptSha256"))&&
            (skill?yes(b,"draft"):office?yes(b,"draft")&&(current==null||!yes(current,"objectiveComplete")):"unresolved".equals(source.state)?yes(b,"draft")&&current!=null&&!yes(current,"objectiveComplete"):!yes(b,"draft"));
    }
    record Choice(String filename,String mime,String sha256,String receiptDigest){
        String label(boolean draft){String type=filename.substring(filename.lastIndexOf('.')+1).toUpperCase(java.util.Locale.ROOT);return (draft?"Save draft · ":"Save editable publication · ")+type;}
    }
    static List<Choice> choices(AssistantConversation.Message source){
        JSONObject safe=source==null?null:restore(source.nativePublication);if(safe==null)return List.of();
        try{
            if(!currentBinding(safe,source))return List.of();String exact=receiptDigest(safe);
            if(AssistantNativeSkillPublication.supports(safe))return AssistantNativeSkillPublication.choices(safe,exact);
            if(AssistantNativeOfficePublication.supports(safe))return AssistantNativeOfficePublication.choices(safe,exact);
            if(AssistantNativeVisualDocumentPublication.supports(safe))return AssistantNativeVisualDocumentPublication.choices(safe,exact);
            ArrayList<Choice> out=new ArrayList<>();JSONObject html=safe.getJSONObject("candidate").getJSONArray("generatedFiles").getJSONObject(0);
            out.add(new Choice("asterion.html","text/html",html.getString("sha256"),exact));
            JSONArray editable=safe.optJSONArray("actualEditableDocumentArtifacts");for(int i=0;editable!=null&&i<editable.length();i++){JSONObject row=editable.getJSONObject(i);out.add(new Choice(row.getString("filename"),row.getString("mime"),row.getString("sha256"),exact));}
            return List.copyOf(out);
        }catch(Exception|OutOfMemoryError unavailable){return List.of();}
    }
    static AssistantArtifact selectedArtifact(AssistantConversation.Message source,Choice selected)throws Exception{
        if(selected==null||!choices(source).contains(selected))return null;
        JSONObject safe=restore(source.nativePublication);if(safe==null||!selected.receiptDigest().equals(receiptDigest(safe)))return null;
        if(AssistantNativeSkillPublication.supports(safe))return AssistantNativeSkillPublication.selected(safe,selected);
        if(AssistantNativeOfficePublication.supports(safe))return AssistantNativeOfficePublication.selected(safe,selected);
        if(AssistantNativeVisualDocumentPublication.supports(safe))return AssistantNativeVisualDocumentPublication.selected(safe,selected);
        if("text/html".equals(selected.mime()))return AssistantArtifact.nativeVisualDocument(selected.filename(),safe.getJSONObject("candidate").getJSONArray("generatedFiles").getJSONObject(0).getString("source"));
        JSONArray editable=safe.optJSONArray("actualEditableDocumentArtifacts");List<String> expected=paragraphs(safe);
        for(int i=0;editable!=null&&i<editable.length();i++){JSONObject row=editable.getJSONObject(i);if(selected.filename().equals(row.opt("filename"))&&selected.sha256().equals(row.opt("sha256"))&&selected.mime().equals(row.opt("mime")))return AssistantNativeDocx.exact(row,expected);}
        return null;
    }
    static JSONObject currentVisualCandidate(AssistantConversation.Message source){
        try{JSONObject safe=source==null?null:restore(source.nativePublication);if(safe==null||!currentBinding(safe,source)||AssistantNativeOfficePublication.supports(safe)||AssistantNativeSkillPublication.supports(safe))return null;JSONObject candidate=safe.optJSONObject("candidate");return AssistantNativeVisualDocumentPublication.file(candidate)!=null?candidate:null;}catch(Exception invalid){return null;}
    }
    static boolean exactCurrentArtifact(AssistantConversation.Message source,AssistantArtifact artifact){
        if(artifact==null)return false;String pin=artifact.digest();
        for(Choice choice:choices(source))if(choice.filename().equals(artifact.filename)&&choice.mime().equals(artifact.mime)&&choice.sha256().equals(pin))return true;return false;
    }
}
