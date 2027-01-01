package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import org.xmlpull.v1.XmlPullParser;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.StringReader;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** Verifies the actual native editable document bytes and ordered OOXML
 * paragraph contents against the current original publication trace. This
 * does not open Office, execute the artifact, or establish objective success. */
final class AssistantNativeDocx {
    static final String MIME="application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    private static final String W="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    private static final String REL="http://schemas.openxmlformats.org/package/2006/relationships";
    private static final String CT="http://schemas.openxmlformats.org/package/2006/content-types";
    private static final Set<String> ORIGINAL_CODEC_PARTS=Set.of("[Content_Types].xml","_rels/.rels","word/document.xml","word/_rels/document.xml.rels","word/styles.xml");
    private static final class Buffer extends ByteArrayOutputStream{
        @Override public void close(){java.util.Arrays.fill(buf,(byte)0);reset();}
    }
    private static String text(byte[] bytes)throws Exception{return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();}
    private static XmlPullParser xml(String raw)throws Exception{
        if(raw.contains("<!DOCTYPE")||raw.contains("<!ENTITY"))throw new SecurityException("native_document_xml_declarations");
        XmlPullParser x=android.util.Xml.newPullParser();x.setFeature(XmlPullParser.FEATURE_PROCESS_NAMESPACES,true);
        x.setFeature(XmlPullParser.FEATURE_PROCESS_DOCDECL,false);x.setInput(new StringReader(raw));return x;
    }
    private static List<String> paragraphs(String raw,boolean sourceDocument)throws Exception{
        XmlPullParser x=xml(raw);ArrayList<String> result=new ArrayList<>();StringBuilder paragraph=null;int paragraphDepth=-1;
        boolean root=false,body=false,bodySeen=false;
        for(int e=x.next();e!=XmlPullParser.END_DOCUMENT;e=x.next()){
            if(e==XmlPullParser.START_TAG){
                String ns=x.getNamespace(),name=x.getName();int depth=x.getDepth();
                if(depth==1){if(!W.equals(ns)||!"document".equals(name))throw new SecurityException("native_docx_root");root=true;}
                if(W.equals(ns)&&"body".equals(name)&&depth==2){if(bodySeen)throw new SecurityException("native_docx_duplicate_body");body=true;bodySeen=true;}
                if(W.equals(ns)&&"p".equals(name)){if(paragraph!=null||depth!=3||!body)throw new SecurityException("native_docx_unexpected_nested_paragraph");paragraph=new StringBuilder();paragraphDepth=depth;}
                if(W.equals(ns)&&"t".equals(name)){if(paragraph==null)throw new SecurityException("native_docx_untraced_text");paragraph.append(x.nextText());}
                if(sourceDocument&&W.equals(ns)&&Set.of("br","tab").contains(name)){if(paragraph==null||x.getAttributeCount()!=0)throw new SecurityException("native_docx_untraced_break");paragraph.append("br".equals(name)?'\n':'\t');}
                // The native publication contract is prose/heading runs. A
                // field, object, alternate content or hidden external text
                // cannot masquerade as an exact traced paragraph.
                if(W.equals(ns)&&(Set.of("instrText","fldSimple","fldChar","object","drawing","altChunk","hyperlink","delText","vanish","headerReference","footerReference").contains(name)||!sourceDocument&&Set.of("br","tab").contains(name)))throw new SecurityException("native_docx_untraced_content");
            }else if(e==XmlPullParser.END_TAG&&W.equals(x.getNamespace())&&"p".equals(x.getName())&&x.getDepth()==paragraphDepth){result.add(paragraph.toString());paragraph=null;paragraphDepth=-1;}
            else if(e==XmlPullParser.END_TAG&&W.equals(x.getNamespace())&&"body".equals(x.getName())&&x.getDepth()==2)body=false;
        }
        if(!root||!bodySeen||body||paragraph!=null)throw new SecurityException("native_docx_body_unavailable");return result;
    }
    private static boolean contentTypes(String raw)throws Exception{
        XmlPullParser x=xml(raw);boolean main=false;
        for(int e=x.next();e!=XmlPullParser.END_DOCUMENT;e=x.next())if(e==XmlPullParser.START_TAG){
            if(x.getDepth()==1&&(!CT.equals(x.getNamespace())||!"Types".equals(x.getName())))return false;
            String mime=x.getAttributeValue(null,"ContentType");
            if(mime!=null&&(mime.contains("macroEnabled")||mime.contains("vbaProject")||mime.contains("oleObject")))return false;
            if(CT.equals(x.getNamespace())&&"Override".equals(x.getName())&&"/word/document.xml".equals(x.getAttributeValue(null,"PartName"))&&
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml".equals(mime))main=true;
        }return main;
    }
    private static boolean relationships(String raw,boolean packageRoot)throws Exception{
        XmlPullParser x=xml(raw);boolean document=false;
        for(int e=x.next();e!=XmlPullParser.END_DOCUMENT;e=x.next())if(e==XmlPullParser.START_TAG){
            if(x.getDepth()==1&&(!REL.equals(x.getNamespace())||!"Relationships".equals(x.getName())))return false;
            if(!REL.equals(x.getNamespace())||!"Relationship".equals(x.getName()))continue;
            String target=x.getAttributeValue(null,"Target"),mode=x.getAttributeValue(null,"TargetMode"),kind=x.getAttributeValue(null,"Type");
            if(target==null||target.contains(":")||target.contains("\\")||target.startsWith("//")||"External".equalsIgnoreCase(mode))return false;
            if(packageRoot&&kind!=null&&kind.endsWith("/officeDocument")&&("word/document.xml".equals(target)||"/word/document.xml".equals(target)))document=true;
        }
        return !packageRoot||document;
    }
    static AssistantArtifact exact(JSONObject row,List<String> expected)throws Exception{return exact(row,expected,false);}
    static AssistantArtifact exactSourceDocument(JSONObject row,List<String> expected)throws Exception{return exact(row,expected,true);}
    private static AssistantArtifact exact(JSONObject row,List<String> expected,boolean sourceDocument)throws Exception{
        if(row==null||expected.isEmpty()||!Boolean.TRUE.equals(row.opt("actualOriginalTraceVerified"))||!Boolean.FALSE.equals(row.opt("publicationAuthorized"))||!MIME.equals(row.opt("mime"))||!"base64".equals(row.opt("encoding")))return null;
        String name=row.getString("filename"),pin=row.getString("sha256"),encoding=row.getString("bytes");
        long count=row.getLong("byteLength"),grant=ProjectSourceText.availableHeap()/8;
        if(!name.matches("[A-Za-z0-9][A-Za-z0-9._-]*\\.docx")||!pin.matches("[0-9a-f]{64}")||count<1||count>grant||count>ProjectSourceText.MAX_ARRAY_BYTES||
            encoding.length()!=((count+2)/3)*4)return null;
        JSONArray claimed=row.getJSONArray("expectedParagraphs");if(claimed.length()!=expected.size())return null;for(int i=0;i<expected.size();i++)if(!expected.get(i).equals(claimed.getString(i)))return null;
        byte[] raw=android.util.Base64.decode(encoding,android.util.Base64.NO_WRAP);
        try{
            if(raw.length!=count||!encoding.equals(android.util.Base64.encodeToString(raw,android.util.Base64.NO_WRAP))||!pin.equals(NexusLibraryProtocol.hash(raw)))return null;
            boolean types=false,packageRel=false,document=false;long expanded=0;Set<String> seen=new HashSet<>();
            try(ZipInputStream zip=new ZipInputStream(new ByteArrayInputStream(raw))){
                byte[] buffer=new byte[16384];
                try{for(ZipEntry entry;(entry=zip.getNextEntry())!=null;){
                    String path=entry.getName();
                    // Match the native owned prose encoder's exact part
                    // inventory. Other offices/embedded content have their own
                    // review paths, not this particular trace receipt.
                    if(entry.isDirectory()||!ORIGINAL_CODEC_PARTS.contains(path)||!seen.add(path))return null;
                    try(Buffer out=new Buffer()){
                        for(int n;(n=zip.read(buffer))>=0;){if(n==0)continue;expanded=Math.addExact(expanded,n);if(expanded>grant||((long)out.size()+n)>ProjectSourceText.MAX_ARRAY_BYTES)return null;out.write(buffer,0,n);}
                        byte[] bytes=out.toByteArray();try{String xml=text(bytes);
                            if("[Content_Types].xml".equals(path))types=contentTypes(xml);
                            else if("_rels/.rels".equals(path))packageRel=relationships(xml,true);
                            else if("word/document.xml".equals(path))document=paragraphs(xml,sourceDocument).equals(expected);
                            else if(path.endsWith(".rels")&&!relationships(xml,false))return null;
                            else if(xml.contains("<!DOCTYPE")||xml.contains("<!ENTITY"))return null;
                        }finally{java.util.Arrays.fill(bytes,(byte)0);}
                    }zip.closeEntry();
                }}finally{java.util.Arrays.fill(buffer,(byte)0);}
            }
            return types&&packageRel&&document&&seen.equals(ORIGINAL_CODEC_PARTS)?AssistantArtifact.nativeDocument(name,MIME,raw):null;
        }finally{java.util.Arrays.fill(raw,(byte)0);}
    }
}
