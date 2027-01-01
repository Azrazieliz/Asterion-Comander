package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import org.xmlpull.v1.XmlPullParser;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Base64;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.zip.ZipInputStream;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.StringReader;

/** Delivery of a native source-authored document draft (not a finished
 * objective or professional-quality qualification). No format conversion. */
final class AssistantNativeOfficePublication {
    static final String SCHEMA="asterion.control.host-reviewed-native-office-publication/1";
    static final String DOCX=AssistantNativeDocx.MIME,XLSX=ControlOfficeSourceProjection.XLSX,PPTX=ControlOfficeSourceProjection.PPTX,MD="text/markdown";
    static boolean supports(JSONObject p){return p!=null&&SCHEMA.equals(p.opt("schema"));}
    private static boolean no(JSONObject o,String key){return Boolean.FALSE.equals(o.opt(key));}
    private static boolean yes(JSONObject o,String key){return Boolean.TRUE.equals(o.opt(key));}
    private static boolean pin(String x){return x!=null&&x.matches("[0-9a-f]{64}");}
    private static String hash(String x)throws Exception{return NexusLibraryProtocol.hash(x.getBytes(StandardCharsets.UTF_8));}
    private static String expectedName(String mime){return switch(mime){case DOCX->"source-document.docx";case MD->"source-document.md";case XLSX->"source-workbook.xlsx";case PPTX->"source-presentation.pptx";default->"";};}
    static JSONObject fromResult(JSONObject result,String exactQuestion)throws Exception{
        JSONObject answers=result.getJSONObject("answers"),meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding"),candidate=answers.optJSONObject("candidate");
        if(candidate==null||meaning==null||grounding==null||!"original-native-document-created".equals(answers.opt("status"))||!"construct-original-native-document".equals(meaning.opt("act"))||!"original-source-document-composition/1".equals(meaning.opt("composition"))||
            !"asterion.control.source-evidence-document/1".equals(candidate.opt("schema"))||!"native-document-created".equals(candidate.opt("state"))||!yes(candidate,"actualConventionalDocumentEncoded")||!no(candidate,"actualCompleteOriginalObjectiveFulfillmentEstablished")||!no(candidate,"independentProfessionalQualityEstablished")||!no(candidate,"publicationAuthorized")||!no(candidate,"externalEffectsAuthorized")||!no(answers,"publicationAuthorized")||!no(answers,"externalEffectsAuthorized"))return null;
        String root=candidate.getString("sourceRoot"),objective=candidate.getString("originalObjective"),objectiveSha=hash(objective);
        if(!root.matches("(utterance|transient):[0-9a-f]{64}")||!root.equals(meaning.opt("utteranceSource"))||!root.equals(grounding.opt("utteranceSource"))||
            exactQuestion!=null&&!exactQuestion.isBlank()&&!objective.equals(exactQuestion)&&!objective.equals(exactQuestion.strip()))return null;
        JSONObject plan=candidate.getJSONObject("actualOriginalAuthoringPlan"),body=plan.getJSONObject("body"),document=candidate.getJSONObject("document");String planPin=plan.getString("digest");
        if(!"planned".equals(plan.opt("state"))||!pin(planPin)||!"asterion.control.original-source-document-composition/1".equals(body.opt("schema"))||!root.equals(body.opt("originalSource"))||!objectiveSha.equals(body.opt("originalObjectiveSha256"))||!no(body,"publicationAuthorized")||!no(body,"externalEffectsAuthorized")||!no(body,"actualOriginalObjectiveFulfillmentEstablished")||!yes(body,"actualDocumentSectionsDerivedFromOriginalMaterial")||!yes(body,"actualOriginalContentNotInvented")||
            !ControlCognitiveTasks.requestSha256(document).equals(ControlCognitiveTasks.requestSha256(body.getJSONObject("document")))||!"asterion.document/1".equals(document.opt("schema")))return null;
        JSONArray paragraphs=new JSONArray(),blocks=document.getJSONArray("blocks");if(blocks.length()==0)return null;
        for(int i=0;i<blocks.length();i++){JSONObject block=blocks.getJSONObject(i);if(!Set.of("title","heading","paragraph","quote","subtitle","caption","code").contains(block.optString("kind"))||!(block.opt("text") instanceof String))return null;paragraphs.put(block.getString("text"));}
        JSONArray inventory=body.getJSONArray("actualOriginalSourceInventory"),sourcePins=candidate.getJSONArray("sourceReceiptDigests"),operandSources=meaning.getJSONArray("operandSources");
        if(inventory.length()==0||inventory.length()!=sourcePins.length()||inventory.length()!=operandSources.length())return null;
        for(int i=0;i<inventory.length();i++){JSONObject row=inventory.getJSONObject(i);if(!row.optString("actualOriginalSourceRoot").equals(operandSources.getString(i))||!row.optString("actualOriginalSourceSha256").equals(sourcePins.getString(i))||!pin(sourcePins.getString(i)))return null;}
        JSONArray requested=body.getJSONObject("originalRequest").getJSONArray("actualRequestedEditableOfficeFormats"),files=candidate.getJSONArray("generatedArtifacts");Set<String> requestedFormats=new HashSet<>();
        for(int i=0;i<requested.length();i++){String format=requested.getString(i);if(!Set.of("xlsx","pptx").contains(format)||!requestedFormats.add(format))return null;}
        if(files.length()!=2+requestedFormats.size()||!Boolean.valueOf(!requestedFormats.isEmpty()).equals(candidate.opt("actualEditableOfficeArtifactsEncoded")))return null;
        JSONObject office=candidate.optJSONObject("actualOriginalSourceOfficeProjection");JSONArray officePins=null;
        if(!requestedFormats.isEmpty()){
            if(office==null||!pin(office.optString("digest")))return null;JSONObject binding=office.getJSONObject("body");
            if(!planPin.equals(binding.opt("actualOriginalDocumentPlanSha256"))||!no(binding,"actualRenderedArtifactInspected")||!no(binding,"publicationAuthorized")||!no(binding,"externalEffectsAuthorized"))return null;
            Set<String> projectionFormats=new HashSet<>();JSONArray declared=binding.getJSONArray("actualRequestedFormats");for(int i=0;i<declared.length();i++)projectionFormats.add(declared.getString(i));if(!projectionFormats.equals(requestedFormats))return null;
            officePins=binding.getJSONArray("actualEncodedArtifactDigests");if(officePins.length()!=requestedFormats.size())return null;
        }else if(office!=null)return null;
        JSONArray retained=new JSONArray();long remaining=ProjectSourceText.availableHeap()/8;Set<String> seen=new HashSet<>();
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);String mime=row.getString("mime"),filename=row.getString("filename"),digest=row.getString("sha256");
            if(filename.isEmpty()||!filename.equals(expectedName(mime))||!pin(digest)||!seen.add(mime)||i==0&&!DOCX.equals(mime)||i==1&&!MD.equals(mime))return null;
            if(i>=2){String f=XLSX.equals(mime)?"xlsx":PPTX.equals(mime)?"pptx":"";JSONArray ref=officePins.getJSONArray(i-2);if(!requestedFormats.contains(f)||!filename.equals(ref.getString(0))||!digest.equals(ref.getString(1)))return null;}
            byte[] raw;if(MD.equals(mime)){String source=row.getString("source");if(source.length()>remaining)return null;raw=source.getBytes(StandardCharsets.UTF_8);}else{
                JSONArray bytes=row.getJSONArray("bytes");if(bytes.length()<4||bytes.length()>remaining)return null;raw=new byte[bytes.length()];for(int j=0;j<raw.length;j++){Object n=bytes.get(j);if(!(n instanceof Integer||n instanceof Long)||((Number)n).longValue()<0||((Number)n).longValue()>255)return null;raw[j]=(byte)((Number)n).intValue();}
            }
            try{if(raw.length==0||raw.length>remaining||!digest.equals(NexusLibraryProtocol.hash(raw)))return null;
                JSONObject carrier=new JSONObject().put("filename",filename).put("mime",mime).put("sha256",digest).put("byteLength",raw.length).put("encoding","base64").put("bytes",Base64.getEncoder().encodeToString(raw));
                if(!checked(carrier,paragraphs,raw))return null;retained.put(carrier);remaining-=raw.length;
            }finally{java.util.Arrays.fill(raw,(byte)0);}
        }
        return new JSONObject().put("schema",SCHEMA).put("sourceRoot",root).put("originalObjectiveSha256",objectiveSha).put("nativeAnswerSha256",hash(result.optString("answer","")))
            .put("sourceCopySha256",ControlCognitiveTasks.requestSha256(document)).put("originalPlanSha256",planPin).put("sourceReceiptDigests",sourcePins).put("reviewedDocumentParagraphs",paragraphs)
            .put("actualEditableDocumentArtifacts",retained).put("originalObjectiveFulfillmentEstablished",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
    }
    static JSONObject restore(JSONObject p)throws Exception{
        if(!supports(p)||!no(p,"originalObjectiveFulfillmentEstablished")||!no(p,"externalEffectsAuthorized")||!no(p,"publicationAuthorized")||!p.optString("sourceRoot").matches("(utterance|transient):[0-9a-f]{64}"))return null;
        for(String k:new String[]{"originalObjectiveSha256","nativeAnswerSha256","sourceCopySha256","originalPlanSha256"})if(!pin(p.optString(k)))return null;
        JSONArray sources=p.getJSONArray("sourceReceiptDigests"),paragraphs=p.getJSONArray("reviewedDocumentParagraphs"),files=p.getJSONArray("actualEditableDocumentArtifacts");if(sources.length()==0||paragraphs.length()==0||files.length()<2||files.length()>4)return null;
        for(int i=0;i<sources.length();i++)if(!pin(sources.getString(i)))return null;
        for(int i=0;i<paragraphs.length();i++)if(!(paragraphs.get(i) instanceof String))return null;
        Set<String> seen=new HashSet<>();for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);String mime=row.getString("mime"),filename=row.getString("filename");long len=row.getLong("byteLength");
            if(filename.isEmpty()||!filename.equals(expectedName(mime))||!seen.add(mime)||!pin(row.optString("sha256"))||!"base64".equals(row.opt("encoding"))||len<1||len>ProjectSourceText.MAX_ARRAY_BYTES||row.getString("bytes").length()!=((len+2)/3)*4)return null;
        }if(!seen.contains(DOCX)||!seen.contains(MD))return null;return p;
    }
    static String receipt(JSONObject p)throws Exception{
        JSONArray files=p.getJSONArray("actualEditableDocumentArtifacts"),metadata=new JSONArray();for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);metadata.put(new JSONObject().put("filename",f.getString("filename")).put("mime",f.getString("mime")).put("sha256",f.getString("sha256")).put("byteLength",f.getLong("byteLength")));}
        return ControlCognitiveTasks.requestSha256(new JSONObject().put("sourceRoot",p.getString("sourceRoot")).put("originalObjectiveSha256",p.getString("originalObjectiveSha256")).put("originalPlanSha256",p.getString("originalPlanSha256")).put("nativeAnswerSha256",p.getString("nativeAnswerSha256")).put("sourceCopySha256",p.getString("sourceCopySha256")).put("sourceReceiptDigests",p.getJSONArray("sourceReceiptDigests")).put("reviewedDocumentParagraphs",p.getJSONArray("reviewedDocumentParagraphs")).put("artifactInventory",metadata));
    }
    static List<AssistantNativePublication.Choice> choices(JSONObject p,String receipt)throws Exception{
        ArrayList<AssistantNativePublication.Choice> out=new ArrayList<>();JSONArray files=p.getJSONArray("actualEditableDocumentArtifacts");for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);out.add(new AssistantNativePublication.Choice(f.getString("filename"),f.getString("mime"),f.getString("sha256"),receipt));}return List.copyOf(out);
    }
    static AssistantArtifact selected(JSONObject p,AssistantNativePublication.Choice choice)throws Exception{
        JSONArray files=p.getJSONArray("actualEditableDocumentArtifacts");for(int i=0;i<files.length();i++){JSONObject f=files.getJSONObject(i);if(!choice.filename().equals(f.opt("filename"))||!choice.sha256().equals(f.opt("sha256"))||!choice.mime().equals(f.opt("mime")))continue;
            if(f.getLong("byteLength")>ProjectSourceText.availableHeap()/8)return null;byte[] raw=Base64.getDecoder().decode(f.getString("bytes"));
            try{if(raw.length!=f.getLong("byteLength")||!f.getString("bytes").equals(Base64.getEncoder().encodeToString(raw))||!choice.sha256().equals(NexusLibraryProtocol.hash(raw))||!checked(f,p.getJSONArray("reviewedDocumentParagraphs"),raw))return null;
                return AssistantArtifact.nativeOfficeDocument(choice.filename(),choice.mime(),raw);
            }finally{java.util.Arrays.fill(raw,(byte)0);}
        }return null;
    }
    private static boolean checked(JSONObject carrier,JSONArray paras,byte[] raw)throws Exception{
        String mime=carrier.getString("mime");if(MD.equals(mime))return StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT).onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(raw)).length()>0;
        if(DOCX.equals(mime)){
            ArrayList<String> expected=new ArrayList<>();for(int i=0;i<paras.length();i++)expected.add(paras.getString(i));JSONObject row=new JSONObject(carrier.toString()).put("actualOriginalTraceVerified",true).put("publicationAuthorized",false).put("expectedParagraphs",paras);
            return AssistantNativeDocx.exactSourceDocument(row,expected)!=null;
        }
        return checkOfficePackage(raw,mime);
    }
    // Real package inventory, main part and internal relationships checked.
    // This verifies the actual native carrier; not independent content/visual quality.
    static boolean checkOfficePackage(byte[] raw,String mime)throws Exception{
        boolean workbook=XLSX.equals(mime);if(!workbook&&!PPTX.equals(mime))return false;
        String main=workbook?"xl/workbook.xml":"ppt/presentation.xml",mainType=mime+".main+xml";
        Set<String> seen=new HashSet<>(),targets=new HashSet<>();long expanded=0,grant=ProjectSourceText.availableHeap()/8;boolean types=false,root=false;int children=0;
        try(ZipInputStream zip=new ZipInputStream(new ByteArrayInputStream(raw))){byte[] buffer=new byte[16384];try{
            for(var entry=zip.getNextEntry();entry!=null;entry=zip.getNextEntry()){
                String path=entry.getName();boolean child=workbook?path.matches("xl/worksheets/sheet[1-9][0-9]*\\.xml"):path.matches("ppt/slides/slide[1-9][0-9]*\\.xml");
                boolean admitted=Set.of("[Content_Types].xml","_rels/.rels",main,workbook?"xl/_rels/workbook.xml.rels":"ppt/_rels/presentation.xml.rels").contains(path)||child||(workbook?path.equals("xl/styles.xml"):Set.of("ppt/slideMasters/slideMaster1.xml","ppt/slideMasters/_rels/slideMaster1.xml.rels","ppt/slideLayouts/slideLayout1.xml","ppt/slideLayouts/_rels/slideLayout1.xml.rels","ppt/theme/theme1.xml").contains(path)||path.matches("ppt/slides/_rels/slide[1-9][0-9]*\\.xml\\.rels"));
                if(!admitted||entry.isDirectory()||!seen.add(path))return false;if(child)children++;
                ByteArrayOutputStream out=new ByteArrayOutputStream();for(int n;(n=zip.read(buffer))>=0;){expanded=Math.addExact(expanded,n);if(expanded>grant)return false;out.write(buffer,0,n);}byte[] xmlBytes=out.toByteArray();
                try{String xml=StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(xmlBytes)).toString();if(xml.contains("<!DOCTYPE")||xml.contains("<!ENTITY"))return false;
                    XmlPullParser x=android.util.Xml.newPullParser();x.setFeature(XmlPullParser.FEATURE_PROCESS_NAMESPACES,true);x.setFeature(XmlPullParser.FEATURE_PROCESS_DOCDECL,false);x.setInput(new StringReader(xml));
                    for(int e=x.next();e!=XmlPullParser.END_DOCUMENT;e=x.next())if(e==XmlPullParser.START_TAG){
                        String name=x.getName();if(x.getDepth()==1){String namespace=x.getNamespace();
                            if(path.equals(main)&&!(workbook?"workbook".equals(name)&&"http://schemas.openxmlformats.org/spreadsheetml/2006/main".equals(namespace):"presentation".equals(name)&&"http://schemas.openxmlformats.org/presentationml/2006/main".equals(namespace)))return false;
                            if(child&&!(workbook?"worksheet".equals(name)&&"http://schemas.openxmlformats.org/spreadsheetml/2006/main".equals(namespace):"sld".equals(name)&&"http://schemas.openxmlformats.org/presentationml/2006/main".equals(namespace)))return false;
                        }if("[Content_Types].xml".equals(path)&&"Override".equals(name)&&("/"+main).equals(x.getAttributeValue(null,"PartName"))&&mainType.equals(x.getAttributeValue(null,"ContentType")))types=true;
                        if(path.endsWith(".rels")&&"Relationship".equals(name)){String dest=x.getAttributeValue(null,"Target"),mode=x.getAttributeValue(null,"TargetMode"),kind=x.getAttributeValue(null,"Type");if(dest==null||dest.contains(":")||dest.contains("\\")||dest.startsWith("//")||"External".equalsIgnoreCase(mode))return false;if("_rels/.rels".equals(path)&&main.equals(dest)&&kind!=null&&kind.endsWith("/officeDocument"))root=true;java.nio.file.Path base="_rels/.rels".equals(path)?java.nio.file.Path.of(""):java.nio.file.Path.of(path).getParent().getParent();String resolved=(dest.startsWith("/")?java.nio.file.Path.of(dest.substring(1)):base.resolve(dest)).normalize().toString();if(resolved.isEmpty()||resolved.startsWith("../")||resolved.equals(".."))return false;targets.add(resolved);}
                        if(workbook&&"f".equals(name))return false; // Native source projection contains only source cells; no formula execution.
                    }
                }finally{java.util.Arrays.fill(xmlBytes,(byte)0);}zip.closeEntry();
            }
        }finally{java.util.Arrays.fill(buffer,(byte)0);}}
        return types&&root&&children>0&&seen.containsAll(targets)&&seen.containsAll(Set.of(main,workbook?"xl/_rels/workbook.xml.rels":"ppt/_rels/presentation.xml.rels",workbook?"xl/styles.xml":"ppt/theme/theme1.xml"));
    }
}
