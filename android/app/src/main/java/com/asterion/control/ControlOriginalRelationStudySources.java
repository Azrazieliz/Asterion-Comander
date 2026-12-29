package com.asterion.control;

import org.json.*;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

/** Explicit selection of an already settled native source observation Work.
 * These are exact source-derived measurement/correspondence receipts, never
 * independent semantic/physical truth or a replay authority. Ephemeral chat
 * image/PDF sources are deliberately not included in durable Work selection. */
final class ControlOriginalRelationStudySources {
    static final String KIND="native-relation-work";
    private static final String LANG="cognition.language.acquire_parallel_lexicon",VISUAL="cognition.vision.resolve_source_objective";
    private ControlOriginalRelationStudySources(){}
    static boolean supportedOperation(String op){return LANG.equals(op)||VISUAL.equals(op);}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static String sha(String text)throws Exception{return NexusLibraryProtocol.hash(text.getBytes(StandardCharsets.UTF_8));}
    private static boolean hex(String s){return s!=null&&s.matches("[0-9a-f]{64}");}
    private static void require(boolean valid,String message)throws Exception{if(!valid)throw new SecurityException(message);}
    private static String rgbDigest(String text,long bytes)throws Exception{
        require(bytes>=1&&bytes<=16L*1024*1024&&text.length()==bytes*2,"Original Work raster extent changed.");
        MessageDigest m=MessageDigest.getInstance("SHA-256");byte[] chunk=new byte[8192];int used=0;try{for(int i=0;i<text.length();i+=2){int a=Character.digit(text.charAt(i),16),b=Character.digit(text.charAt(i+1),16);require(a>=0&&b>=0,"Original Work raster bytes changed.");chunk[used++]=(byte)(a*16+b);if(used==chunk.length){m.update(chunk);used=0;}}if(used>0)m.update(chunk,0,used);StringBuilder out=new StringBuilder(64);for(byte b:m.digest())out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();}finally{Arrays.fill(chunk,(byte)0);}
    }
    private static JSONObject scoped(JSONObject request,JSONObject result,String pointer)throws Exception{
        String operation=request.getString("operation");TreeSet<String> witnesses=new TreeSet<>();String sourceKind,text;
        if(LANG.equals(operation)){
            require("/".equals(pointer)&&"asterion.control.parallel-role-lexical-acquisition/1".equals(result.opt("schema"))&&"structural-role".equals(request.optString("method","structural-role"))&&Boolean.TRUE.equals(result.opt("fitFrozenBeforeHeldout"))&&Boolean.TRUE.equals(result.opt("originalDocumentDisjoint"))&&Boolean.FALSE.equals(result.opt("heldoutParametersUpdated"))&&Boolean.FALSE.equals(result.opt("semanticTruthQualified"))&&Boolean.FALSE.equals(result.opt("externalModel")),"Original language correspondence receipt changed.");
            String left=request.getString("sourceConllu"),right=request.getString("targetConllu");require(left.length()+right.length()<=16*1024*1024&&sha(left).equals(result.opt("sourceOriginalSha256"))&&sha(right).equals(result.opt("targetOriginalSha256"))&&request.getString("sourceLanguage").equals(result.opt("sourceLanguage"))&&request.getString("targetLanguage").equals(result.opt("targetLanguage"))&&pin(request.getJSONObject("provenance")).equals(pin(result.getJSONObject("provenance"))),"Original language corpus bytes or scope changed.");
            witnesses.add(result.getString("sourceOriginalSha256"));witnesses.add(result.getString("targetOriginalSha256"));require(witnesses.size()==2,"Distinct original parallel text corpora required.");
            text=result.toString();sourceKind="reviewed-original-document";
        }else if(VISUAL.equals(operation)){
            require(pointer.matches("/candidateReviewedSourceProjections/[0-7]")&&"asterion.control.native-source-visual-objective-resolution/1".equals(result.opt("schema"))&&request.getString("objective").equals(result.opt("originalObjective"))&&Boolean.TRUE.equals(result.opt("existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission"))&&Boolean.FALSE.equals(result.opt("newCaptureRetentionOrExternalExecutionAuthorized"))&&Boolean.FALSE.equals(result.opt("externalModel")),"Original perception result scope changed.");
            int index=pointer.charAt(pointer.length()-1)-'0';JSONObject receipt=result.getJSONArray("candidateReviewedSourceProjections").getJSONObject(index),source=request.getJSONObject("source");text=receipt.getString("text");String digest=sha(text);require(digest.equals(receipt.opt("sourceSha256"))&&digest.equals(receipt.opt("sourceRevision"))&&(receipt.optJSONArray("rules")==null||receipt.getJSONArray("rules").length()==0),"Original perception receipt bytes or authority changed.");
            JSONObject body=new JSONObject(text);String schema=body.getString("schema"),root=receipt.getString("sourceRoot");
            if("asterion.control.original-source-visibility-photometric-context/1".equals(schema)){
                require(root.equals("reviewed-source-visibility:"+digest)&&"local-video-measurement".equals(receipt.opt("kind"))&&Boolean.FALSE.equals(body.opt("unseenContentPhysicalIdentityMaterialOrChangeCauseEstablished")),"Original visual correspondence scope changed.");
                int width=source.getInt("width"),height=source.getInt("height");require(width>=64&&height>=64&&width<=4096&&height<=4096,"Original Work visual frame dimensions changed.");JSONArray frames=source.getJSONArray("frames");require(frames.length()>=2&&frames.length()<=24,"Original Work frame extent changed.");HashMap<Long,String> actual=new HashMap<>();
                for(int i=0;i<frames.length();i++){JSONObject f=frames.getJSONObject(i);String h=f.getString("rgbSha256");require(h.equals(rgbDigest(f.getString("rgb"),(long)width*height*3))&&actual.put(f.getLong("ordinal"),h)==null,"Original Work frame pin changed.");}
                String a=body.getString("originalEarlierRasterSha256"),b=body.getString("originalLaterRasterSha256");require(a.equals(actual.get(body.getLong("earlierOrdinal")))&&b.equals(actual.get(body.getLong("laterOrdinal")))&&body.getLong("earlierOrdinal")<body.getLong("laterOrdinal"),"Original observed frame pair changed.");witnesses.add(a);witnesses.add(b);
            }else if("asterion.control.original-document-multimodal-panel-context/1".equals(schema)){
                require(root.equals("reviewed-document-visual-panels:"+digest)&&"local-image-measurement".equals(receipt.opt("kind"))&&Boolean.FALSE.equals(body.opt("sourceFigureOrCaptionMeaningEstablished")),"Original document relation receipt changed.");
                JSONObject document=source.getJSONObject("document");String documentSha=document.getString("documentSha256");require(hex(documentSha)&&documentSha.equals(body.opt("originalDocumentSha256")),"Original document identity changed.");
                HashMap<Integer,String> raster=new HashMap<>(),geometry=new HashMap<>();JSONArray pages=document.getJSONArray("pages");require(pages.length()>0&&pages.length()<=24,"Original document raster extent changed.");for(int i=0;i<pages.length();i++){JSONObject p=pages.getJSONObject(i);int n=p.getInt("page"),w=p.getInt("width"),h=p.getInt("height");String gray=p.getString("graySha256"),textPin=ControlPdfVisualSourceEvidence.textGeometryDigest(p.getJSONArray("textLines"));require(w>=48&&h>=48&&w<=1700&&h<=2200&&gray.equals(ControlPdfVisualSourceEvidence.grayDigest(p.getString("gray"),w,h))&&raster.put(n,gray)==null,"Original document page bytes changed.");geometry.put(n,textPin);witnesses.add(gray);witnesses.add(textPin);}
                JSONArray textOnly=source.optJSONArray("referenceTextPages");for(int i=0;textOnly!=null&&i<textOnly.length();i++){JSONObject p=textOnly.getJSONObject(i);require(Boolean.TRUE.equals(p.opt("originalPdfTextLayerObservationOnly"))&&geometry.put(p.getInt("page"),ControlPdfVisualSourceEvidence.textGeometryDigest(p.getJSONArray("textLines")))==null,"Original document text-only geometry changed.");}
                JSONArray projected=body.getJSONArray("actualProjectedPages");for(int i=0;i<projected.length();i++){JSONObject p=projected.getJSONObject(i);int n=p.getInt("page");require(p.getString("originalPageRasterSha256").equals(raster.get(n))&&p.getString("originalTextGeometrySha256").equals(geometry.get(n)),"Original document projection pins changed.");}
                JSONObject graph=body.getJSONObject("nativeOriginalDocumentFigureReferenceGraph");JSONArray graphPages=graph.getJSONArray("actualSuppliedOriginalTextPageReceipts");for(int i=0;i<graphPages.length();i++){JSONObject p=graphPages.getJSONObject(i);int n=p.getInt("page");require(p.getString("originalTextGeometrySha256").equals(geometry.get(n))&&((raster.containsKey(n)&&raster.get(n).equals(p.opt("declaredOriginalPageRasterSha256")))||(!raster.containsKey(n)&&p.isNull("declaredOriginalPageRasterSha256")&&Boolean.TRUE.equals(p.opt("actualSourceTextLayerObservationOnly")))),"Original document relation witness pin changed.");witnesses.add(geometry.get(n));}
                // The encoded source document is not recreated from projections;
                // its declared identity is an additional conservative alias pin.
                witnesses.add(documentSha);
            }else return null;
            JSONArray facts=receipt.getJSONArray("facts");require(facts.length()==1,"Original perception fact extent changed.");JSONObject fact=facts.getJSONObject(0),atom=fact.getJSONObject("atom");JSONArray refs=fact.getJSONArray("sources"),args=atom.getJSONArray("arguments");require("hypothesis".equals(fact.opt("epistemic"))&&Boolean.FALSE.equals(atom.opt("negative"))&&refs.length()==1&&root.equals(refs.optString(0))&&root.equals(args.optString(0))&&args.length()==2&&pin(body).equals(pin(args.getJSONObject(1))),"Original visual receipt fact binding changed.");sourceKind="reviewed-original-visual-observation";
        }else return null;
        if(text.getBytes(StandardCharsets.UTF_8).length>512*1024)return null;
        return new JSONObject().put("sourceJson",text).put("sourceKind",sourceKind).put("sourceSha256",sha(text)).put("originalIndependentWitnessSha256s",new JSONArray(witnesses));
    }
    /** A live selected language study supplies only compact contextual
     * lexical observations; original corpora remain in their exact Work
     * request. No ordinary source permission or rule is created. */
    static JSONObject parallelContextAttachment(ControlCognitiveTasks tasks,ControlWorkEvidence.Lease lease)throws Exception{
        if(!LANG.equals(lease.request().optString("operation"))||!lease.current())return null;
        JSONObject task=tasks.task(lease.id()),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        require(lease.digest().equals(pin(result))&&"completed".equals(task.optString("status"))&&"asterion.control.parallel-role-lexical-acquisition/1".equals(result.optString("schema"))&&
            "structural-role".equals(request.optString("method","structural-role"))&&Boolean.TRUE.equals(result.opt("fitFrozenBeforeHeldout"))&&Boolean.TRUE.equals(result.opt("originalDocumentDisjoint"))&&Boolean.FALSE.equals(result.opt("heldoutParametersUpdated"))&&Boolean.FALSE.equals(result.opt("semanticTruthQualified"))&&Boolean.FALSE.equals(result.opt("externalModel")),"Original contextual language Work identity changed.");
        String left=request.getString("sourceConllu"),right=request.getString("targetConllu");
        require(left.length()+right.length()<=16*1024*1024&&sha(left).equals(result.optString("sourceOriginalSha256"))&&sha(right).equals(result.optString("targetOriginalSha256"))&&!result.optString("sourceOriginalSha256").equals(result.optString("targetOriginalSha256"))&&request.getString("sourceLanguage").equals(result.optString("sourceLanguage"))&&request.getString("targetLanguage").equals(result.optString("targetLanguage"))&&pin(request.getJSONObject("provenance")).equals(pin(result.getJSONObject("provenance"))),"Original contextual parallel source bytes or language changed.");
        JSONArray contextual=result.optJSONArray("contextualCorrespondences");if(contextual==null)return null;
        HashSet<String> fit=new HashSet<>(),held=new HashSet<>();JSONArray fitRows=result.getJSONArray("fitDocuments"),heldRows=result.getJSONArray("heldoutDocuments");
        for(int i=0;i<fitRows.length();i++)require(fit.add(fitRows.getString(i)),"Duplicate original fitting document.");
        for(int i=0;i<heldRows.length();i++)require(held.add(heldRows.getString(i)),"Duplicate original independent document.");
        require(fit.size()>=2&&held.size()>=2&&Collections.disjoint(fit,held),"Original contextual source partitions overlap.");
        JSONArray compact=new JSONArray();long bytes=0;
        for(int i=0;i<contextual.length();i++){JSONObject row=contextual.getJSONObject(i);if(!"source-disjoint-contextual-structural-correspondence-hypothesis".equals(row.optString("status")))continue;
            require(Boolean.FALSE.equals(row.opt("semanticTruthQualified"))&&Boolean.FALSE.equals(row.opt("worldFactsAsserted")),"Original learned context promoted to facts.");
            JSONObject selected=new JSONObject();for(String key:List.of("sourceLemma","sourcePartOfSpeech","targetLemma","targetPartOfSpeech","sourceContext","targetContext","fitSupport","fitAlternativeSupport","fitDistinctDocuments","inverseFitSupport","inverseFitAlternatives","heldoutSupport","heldoutAlternativeSupport","inverseHeldoutSupport","inverseHeldoutAlternativeSupport","heldoutDistinctDocuments","status","semanticTruthQualified","worldFactsAsserted"))selected.put(key,row.get(key));
            JSONArray fitting=selected.getJSONArray("fitDistinctDocuments"),independent=selected.getJSONArray("heldoutDistinctDocuments");HashSet<String> a=new HashSet<>(),b=new HashSet<>();for(int j=0;j<fitting.length();j++)a.add(fitting.getString(j));for(int j=0;j<independent.length();j++)b.add(independent.getString(j));
            require(a.size()>=2&&b.size()>=2&&fit.containsAll(a)&&held.containsAll(b)&&Collections.disjoint(a,b),"Original contextual correspondence document witness changed.");
            bytes=Math.addExact(bytes,selected.toString().getBytes(StandardCharsets.UTF_8).length);if(bytes>480*1024)return null;compact.put(selected);
        }
        if(compact.length()==0||!lease.current())return null;
        return new JSONObject().put("schema","asterion.control.reviewed-native-contextual-parallel-lexicon/1").put("taskId",lease.id()).put("resultDigest",lease.digest()).put("sourceLanguage",result.getString("sourceLanguage")).put("targetLanguage",result.getString("targetLanguage")).put("sourceOriginalSha256",result.getString("sourceOriginalSha256")).put("targetOriginalSha256",result.getString("targetOriginalSha256")).put("fitDocuments",fitRows).put("heldoutDocuments",heldRows).put("actualQualifiedContextualCorrespondences",compact).put("hostOriginalParallelCorpusBytesRevalidated",true).put("fitFrozenBeforeHeldout",true).put("originalDocumentDisjoint",true).put("heldoutParametersUpdated",false).put("semanticTruthQualified",false).put("worldFactsAsserted",false).put("externalEffectsAuthorized",false);
    }
    /** Exact reviewed original participant-alignment Work may supply a
     * generalized structural role program, never predicate identity. */
    static JSONObject parallelRoleProgramAttachment(ControlCognitiveTasks tasks,ControlWorkEvidence.Lease lease)throws Exception{
        if(!LANG.equals(lease.request().optString("operation"))||!"argument-relations".equals(lease.request().optString("method"))||!lease.current())return null;
        JSONObject task=tasks.task(lease.id()),request=task.getJSONObject("request"),result=task.getJSONObject("result");
        require(lease.digest().equals(pin(result))&&"completed".equals(task.optString("status"))&&"asterion.control.independently-anchored-parallel-argument-acquisition/1".equals(result.optString("schema"))&&
            Boolean.TRUE.equals(result.opt("roleLabelsWereNotUsedAsIdentityAnchors"))&&Boolean.FALSE.equals(result.opt("universalPredicateRoleCorrespondence"))&&Boolean.FALSE.equals(result.opt("worldFactsAsserted"))&&Boolean.FALSE.equals(result.opt("productionActivation"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")),"Original compositional role Work boundary changed.");
        String source=request.getString("sourceLanguage"),target=request.getString("targetLanguage"),left=request.getString("sourceConllu"),right=request.getString("targetConllu");
        JSONObject provenance=request.getJSONObject("provenance"),sources=provenance.getJSONObject("sources");
        require(source.equals(result.getString("sourceLanguage"))&&"en".equals(target)&&target.equals(result.getString("targetLanguage"))&&pin(provenance).equals(pin(result.getJSONObject("originalProvenance")))&&left.length()+right.length()<=16*1024*1024&&
            sha(left).equals(sources.getJSONObject(source).getString("completeSha256"))&&sha(right).equals(sources.getJSONObject(target).getString("completeSha256"))&&!sha(left).equals(sha(right)),"Original participant alignment corpus changed.");
        JSONObject open=result.getJSONObject("openValencyEventAssignments");require(Boolean.TRUE.equals(open.opt("actualPolynomialUniqueMaximumParticipantMatching"))&&Boolean.TRUE.equals(open.opt("unmatchedDoesNotMeanAbsent")),"Original role assignment evidence changed.");
        JSONArray programs=open.getJSONArray("actualIndependentlyComparedRolePrograms"),compact=new JSONArray();long bytes=0;
        for(int i=0;i<programs.length();i++){JSONObject row=programs.getJSONObject(i);if(!Boolean.TRUE.equals(row.opt("actualFreshPredicateRoleProgramQualified")))continue;
            require("asterion.control.original-compositional-role-program/1".equals(row.optString("schema"))&&Boolean.TRUE.equals(row.opt("actualFitFrozenBeforeHeldout"))&&Boolean.TRUE.equals(row.opt("partialRoleEvidenceNotTreatedAsComplete"))&&Boolean.FALSE.equals(row.opt("predicateMeaningOrWorldIdentityEstablished"))&&Boolean.FALSE.equals(row.opt("externalEffectsAuthorized")),"Original composition program claimed unrelated effects or facts.");
            bytes=Math.addExact(bytes,row.toString().getBytes(StandardCharsets.UTF_8).length);if(bytes>480*1024)return null;compact.put(row);
        }
        if(compact.length()==0||!lease.current())return null;
        return new JSONObject().put("schema","asterion.control.reviewed-native-compositional-role-programs/1").put("taskId",lease.id()).put("resultDigest",lease.digest()).put("sourceLanguage",source).put("targetLanguage",target).put("sourceOriginalSha256",sha(left)).put("targetOriginalSha256",sha(right)).put("actualQualifiedRolePrograms",compact).put("hostOriginalParallelCorpusBytesRevalidated",true).put("roleLabelsWereNotIdentityAnchors",true).put("predicateMeaningOrWorldIdentityEstablished",false).put("externalEffectsAuthorized",false);
    }
    static JSONObject select(ControlCognitiveTasks tasks,String project,String conversation,String id,String resultPin,String pointer)throws Exception{
        require(tasks.reviewedResultCurrent(id,resultPin,project,conversation),"Original native relation Work unavailable.");JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");require(resultPin.equals(pin(result))&&supportedOperation(request.optString("operation")),"Original native relation Work identity changed.");
        JSONObject out=scoped(request,result,pointer);if(out==null)return null;String scope=pin(new JSONObject().put("taskId",id).put("resultPin",resultPin).put("pointer",pointer).put("sourceSha256",out.getString("sourceSha256")).put("originalIndependentWitnessSha256s",out.getJSONArray("originalIndependentWitnessSha256s")));
        require(tasks.reviewedResultCurrent(id,resultPin,project,conversation),"Original relation Work revoked during scope review.");return out.put("scopeDigest",scope).put("sourceId","native-relation-work:"+id+":"+scope).put("name",task.optString("objective","Native original relation observation")).put("resultPin",resultPin);
    }
    static JSONArray choices(ControlCognitiveTasks tasks,String project,String conversation,JSONArray rows)throws Exception{
        JSONArray out=new JSONArray();for(int i=0;rows!=null&&i<rows.length()&&out.length()<48;i++){JSONObject task=rows.optJSONObject(i),request=task==null?null:task.optJSONObject("request"),result=task==null?null:task.optJSONObject("result");if(request==null||result==null||!supportedOperation(request.optString("operation")))continue;
            String id=task.getString("id"),pin=pin(result);if(!tasks.reviewedResultCurrent(id,pin,project,conversation))continue;
            JSONArray pointers=new JSONArray();if(LANG.equals(request.optString("operation")))pointers.put("/");else{JSONArray p=result.optJSONArray("candidateReviewedSourceProjections");for(int j=0;p!=null&&j<p.length()&&j<8;j++)pointers.put("/candidateReviewedSourceProjections/"+j);}
            for(int j=0;j<pointers.length()&&out.length()<48;j++){String pointer=pointers.getString(j);try{JSONObject selected=select(tasks,project,conversation,id,pin,pointer);if(selected!=null)out.put(new JSONObject().put("kind",KIND).put("taskId",id).put("resultPin",pin).put("originalPointer",pointer).put("name","Original relation: "+selected.getString("name")));}catch(Exception unavailable){/* exact original Work not selectable */}}
        }return out;
    }
}
