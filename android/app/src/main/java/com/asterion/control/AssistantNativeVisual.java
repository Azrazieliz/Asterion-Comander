package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.Set;

/** Bounded data-only visual representation from an actual settled native
 * conversation result. This never runs generated scripts or accesses sources. */
final class AssistantNativeVisual {
    private static final String SCHEMA="asterion.control.native-conversation-visual/1";
    private AssistantNativeVisual(){}
    private static boolean yes(JSONObject o,String k){return Boolean.TRUE.equals(o.opt(k));}
    private static boolean no(JSONObject o,String k){return Boolean.FALSE.equals(o.opt(k));}
    private static boolean digest(String s){return s!=null&&s.matches("[0-9a-f]{64}");}
    private static String hash(String source)throws Exception{return java.util.HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(source.getBytes(StandardCharsets.UTF_8)));}
    private static boolean text(Object v,int max){return v instanceof String s&&!s.isBlank()&&s.length()<=max&&!s.codePoints().anyMatch(c->Character.isISOControl(c)||Character.getType(c)==Character.FORMAT);}
    private static boolean finite(Object v){return v instanceof Number n&&Double.isFinite(n.doubleValue())&&Math.abs(n.doubleValue())<=1e15;}
    private static boolean exact(Object x,Object y){
        if(x==null||x==JSONObject.NULL)return y==null||y==JSONObject.NULL;
        if(y==null||y==JSONObject.NULL)return false;
        if(x instanceof JSONObject a&&y instanceof JSONObject b){if(a.length()!=b.length())return false;for(var it=a.keys();it.hasNext();){String k=it.next();if(!b.has(k)||!exact(a.opt(k),b.opt(k)))return false;}return true;}
        if(x instanceof JSONArray a&&y instanceof JSONArray b){if(a.length()!=b.length())return false;for(int i=0;i<a.length();i++)if(!exact(a.opt(i),b.opt(i)))return false;return true;}
        if(x instanceof Number a&&y instanceof Number b)return Double.compare(a.doubleValue(),b.doubleValue())==0;
        return x.equals(y);
    }
    private static Object resolve(JSONObject root,String pointer){
        if(pointer==null||!pointer.startsWith("/")||pointer.length()>1024||pointer.contains("/visualAugmentation"))return null;
        Object v=root;for(String raw:pointer.substring(1).split("/",-1)){String k=raw.replace("~1","/").replace("~0","~");
            if(v instanceof JSONObject o&&o.has(k))v=o.opt(k);else if(v instanceof JSONArray a){try{int i=Integer.parseInt(k);if(i<0||i>=a.length())return null;v=a.opt(i);}catch(NumberFormatException e){return null;}}else return null;}
        return v;
    }
    static JSONObject fromResult(JSONObject envelope,String exactQuestion){
        if(envelope==null)return null;
        try{
            JSONObject nested=envelope.optJSONObject("result"),r="asterion.control.interaction-result/1".equals(envelope.opt("schema"))?envelope:nested;
            if(r==null||!"asterion.control.interaction-result/1".equals(r.opt("schema"))||!"answered".equals(r.opt("state")))return null;
            JSONObject answers=r.optJSONObject("answers"),v=answers==null?null:answers.optJSONObject("visualAugmentation");
            JSONObject valid=restore(v);if(valid==null)return null;
            if(exactQuestion!=null&&!exactQuestion.isBlank()&&!valid.optString("originalObjectiveSha256").equals(hash(exactQuestion))&&!valid.optString("originalObjectiveSha256").equals(hash(exactQuestion.strip())))return null;
            JSONObject meaning=r.optJSONObject("meaning");String source=meaning==null?"":meaning.optString("utteranceSource",meaning.optString("source",""));
            if(source.matches("(utterance|transient):[0-9a-f]{64}")&&!source.equals(valid.optString("sourceRoot")))return null;
            JSONObject original=new JSONObject().put("answers",answers).put("meaning",r.opt("meaning")).put("plan",r.opt("plan")).put("capabilityPlans",r.opt("capabilityPlans"));
            JSONArray trace=valid.getJSONArray("sourceTrace");
            for(int i=0;i<trace.length();i++){JSONObject row=trace.getJSONObject(i);
                if(!row.has("originalValue")||!exact(resolve(original,row.getString("pointer")),row.opt("originalValue")))return null;}
            if("source-evidence-atlas".equals(valid.getJSONObject("selectedRepresentation").optString("kind"))&&!verifyAtlasTrace(valid.getJSONObject("selectedRepresentation"),trace))return null;
            return valid;
        }catch(Exception invalid){return null;}
    }
    /** Reopen bounded historical data only; source evidence is not reacquired
     * and no current source validity is asserted by restoration. */
    static JSONObject restore(JSONObject v){
        if(v==null)return null;
        try{
            if(v.toString().getBytes(StandardCharsets.UTF_8).length>262144||!SCHEMA.equals(v.opt("schema"))||!"source-grounded-visual-representation-derived".equals(v.opt("state"))||
                !v.optString("sourceRoot").matches("(utterance|transient):[0-9a-f]{64}")||!digest(v.optString("originalObjectiveSha256"))||!digest(v.optString("originalAnswerDigest"))||
                !yes(v,"sourceAnswerPreserved")||!yes(v,"actualAnswerTraceIndependentlyRechecked")||!yes(v,"actualVisualSourceCreated")||!no(v,"actualVisualRenderedInThisRequest")||
                !no(v,"sourceWorldTruthInferred")||!no(v,"originalObjectiveFulfillmentEstablishedByVisual")||!no(v,"externalEffectsAuthorized")||!no(v,"publicationAuthorized"))return null;
            JSONArray trace=v.optJSONArray("sourceTrace");if(trace==null||trace.length()<1||trace.length()>192)return null;
            for(int i=0;i<trace.length();i++){JSONObject t=trace.optJSONObject(i);if(t==null||!t.optString("pointer").startsWith("/")||!t.has("originalValue"))return null;}
            JSONObject r=v.optJSONObject("selectedRepresentation"),svg=v.optJSONObject("editableVisualSource");
            if(r==null||!text(r.opt("title"),180)||!text(r.opt("qualification"),300)||svg==null||!"visual-explanation.svg".equals(svg.opt("path"))||!"image/svg+xml".equals(svg.opt("mime"))||
                !(svg.opt("source") instanceof String content)||content.length()>131072||!content.startsWith("<svg ")||!digest(svg.optString("sha256"))||!svg.optString("sha256").equals(hash(content)))return null;
            String k=r.optString("kind");JSONArray rows=r.optJSONArray("rows");
            if("quantitative-comparison".equals(k)){
                if(rows==null||rows.length()<2||rows.length()>12||!yes(r,"zeroBaseline"))return null;
                for(int i=0;i<rows.length();i++){JSONObject a=rows.optJSONObject(i);if(a==null||!text(a.opt("label"),180)||!finite(a.opt("value"))||!finite(a.opt("originalValue"))||Double.compare(a.optDouble("value"),a.optDouble("originalValue"))!=0)return null;
                    Object u=a.opt("uncertainty");if(u!=null&&u!=JSONObject.NULL&&(!finite(u)||a.optDouble("uncertainty")<0))return null;}
            }else if("relationship-diagram".equals(k)){
                JSONArray nodes=r.optJSONArray("nodes"),edges=r.optJSONArray("edges");if(nodes==null||edges==null||nodes.length()<3||nodes.length()>16||edges.length()<2||edges.length()>20||!yes(r,"predicateOrderNotCausalDirection"))return null;
                Set<String> ids=new HashSet<>();for(int i=0;i<nodes.length();i++){JSONObject a=nodes.optJSONObject(i);if(a==null||!text(a.opt("id"),512)||!text(a.opt("label"),180)||!ids.add(a.getString("id")))return null;}
                for(int i=0;i<edges.length();i++){JSONObject a=edges.optJSONObject(i);if(a==null||!ids.contains(a.optString("from"))||!ids.contains(a.optString("to"))||!text(a.opt("label"),180)||!no(a,"actualExecutionObserved"))return null;}
            }else if("ordered-sequence".equals(k)){
                JSONArray steps=r.optJSONArray("steps");if(steps==null||steps.length()<3||steps.length()>12||!no(r,"actualExecutionObserved"))return null;
                for(int i=0;i<steps.length();i++){JSONObject a=steps.optJSONObject(i);if(a==null||a.optInt("ordinal")!=i+1||!text(a.opt("label"),220)||!no(a,"executionObserved"))return null;}
            }else if("evidence-comparison".equals(k)){
                if(rows==null||rows.length()<2||rows.length()>16||!no(r,"sourceTruthEstablished"))return null;
                for(int i=0;i<rows.length();i++){JSONObject a=rows.optJSONObject(i);if(a==null||!text(a.opt("label"),220)||a.optInt("support",-1)<0||a.optInt("oppose",-1)<0)return null;}
            }else if("source-evidence-atlas".equals(k)){
                if(!validateAtlas(r))return null;
            }else return null;
            return new JSONObject(v.toString());
        }catch(Exception invalid){return null;}
    }
    private static String atlasCleanLabel(String s){StringBuilder b=new StringBuilder();for(int i=0,n=0;i<s.length()&&n<160;){int cp=s.codePointAt(i);i+=Character.charCount(cp);if(!Character.isISOControl(cp)){b.appendCodePoint(cp);n++;}}return b.toString();}
    private static boolean coordinateBounds(JSONArray b){
        if(b==null||b.length()!=4)return false;
        for(int i=0;i<4;i++){Object v=b.opt(i);if(!finite(v)||b.optDouble(i)<0||b.optDouble(i)>1)return false;}
        return b.optDouble(0)<b.optDouble(2)&&b.optDouble(1)<b.optDouble(3);
    }
    private static boolean validateAtlas(JSONObject r){
        if(!yes(r,"originalSourceRepresentationOnly")||!no(r,"originalSourcePixelsIncluded")||!no(r,"physicalIdentityOrCauseEstablished"))return false;
        JSONArray spatial=r.optJSONArray("spatialPanels"),temporal=r.optJSONArray("temporalPanels");if(spatial==null||temporal==null||spatial.length()>4||temporal.length()>3||spatial.length()+temporal.length()==0)return false;
        for(int i=0;i<spatial.length();i++){JSONObject p=spatial.optJSONObject(i);if(p==null||!text(p.opt("coordinateSpace"),1800)||!yes(p,"schematicNormalizedSourceCoordinates")||!no(p,"sourceRasterPixelsIncluded"))return false;JSONArray rows=p.optJSONArray("regions");if(rows==null||rows.length()<2||rows.length()>6)return false;Set<String> ids=new HashSet<>();
            for(int j=0;j<rows.length();j++){JSONObject a=rows.optJSONObject(j);if(a==null||!text(a.opt("id"),512)||!ids.add(a.optString("id"))||!text(a.opt("label"),180)||!text(a.opt("sourceRoot"),512)||a.optInt("ordinal")!=j+1||!coordinateBounds(a.optJSONArray("normalizedBounds"))||!(a.opt("conditionalLabel") instanceof Boolean)||!no(a,"physicalObjectExtentEstablished"))return false;}
        }
        for(int i=0;i<temporal.length();i++){JSONObject p=temporal.optJSONObject(i);if(p==null||!text(p.opt("coordinateSpace"),1800)||!yes(p,"unobservedTimeNotInterpolated")||!("microseconds".equals(p.optString("unit"))||"source sample ordinal".equals(p.optString("unit"))))return false;JSONArray rows=p.optJSONArray("intervals");if(rows==null||rows.length()<2||rows.length()>8)return false;Set<String> ids=new HashSet<>();
            for(int j=0;j<rows.length();j++){JSONObject a=rows.optJSONObject(j);if(a==null||!text(a.opt("id"),512)||!ids.add(a.optString("id"))||!text(a.opt("label"),180)||!text(a.opt("sourceRoot"),512)||!finite(a.opt("start"))||!finite(a.opt("end"))||!finite(a.opt("guard"))||a.optLong("start")>=a.optLong("end")||a.optLong("guard")<0||a.optLong("guard")>1000000000000L||!(a.opt("conditionalLabel") instanceof Boolean)||!no(a,"physicalOrCausalEventEstablished"))return false;}
        }return true;
    }
    private static boolean verifyAtlasTrace(JSONObject r,JSONArray traces){
        try{
            java.util.Map<String,Object> map=new java.util.HashMap<>();
            for(int i=0;i<traces.length();i++){JSONObject t=traces.getJSONObject(i);map.put(t.getString("pointer"),t.get("originalValue"));}
            for(String section:new String[]{"spatialPanels","temporalPanels"}){
                JSONArray panels=r.getJSONArray(section);boolean spatial=section.equals("spatialPanels");
                for(int i=0;i<panels.length();i++){JSONObject panel=panels.getJSONObject(i);JSONArray rows=panel.getJSONArray(spatial?"regions":"intervals");String coordinate=panel.getString("coordinateSpace");
                    for(int j=0;j<rows.length();j++){JSONObject a=rows.getJSONObject(j);boolean matched=false;
                        for(var entry:map.entrySet()){String path=entry.getKey();if(!path.endsWith("/id")&&!path.endsWith("/eventKey"))continue;if(!a.getString("id").equals(entry.getValue()))continue;
                            String base=path.substring(0,path.lastIndexOf('/'));
                            if(path.endsWith("/eventKey")){if(spatial||!coordinate.equals("event-ordinal:"+a.getString("sourceRoot"))||!a.getString("sourceRoot").equals(map.get(base+"/sourceRoot"))||!exact(a.opt("start"),map.get(base+"/sourceStartOrdinal"))||!exact(a.opt("end"),map.get(base+"/sourceEndOrdinal"))||a.optLong("guard")!=0||!yes(a,"conditionalLabel")||!map.containsKey(base+"/originalSourceEventWitness/actualSupportingFramePins"))continue;String kind=String.valueOf(map.get(base+"/projectedEventKind")).replace('-', ' ');Object rawLabels=map.get(base+"/conditionalSourceRoleLabels");StringBuilder name=new StringBuilder(kind).append(' ');if(rawLabels instanceof JSONArray labels){for(int k=0;k<Math.min(2,labels.length());k++){if(k>0)name.append(" / ");name.append(labels.optString(k));}}String exactLabel=atlasCleanLabel(name.toString());if(!exactLabel.equals(a.getString("label")))continue;matched=true;break;}
                            if(!a.getString("sourceRoot").equals(map.get(base+"/source")))continue;boolean hasLabel=false;
                            for(var label:map.entrySet())if(label.getKey().startsWith(base+"/labels/")&&label.getKey().endsWith("/value")&&label.getValue() instanceof String original&&atlasCleanLabel(original).equals(a.getString("label"))){Object rawKind=map.get(label.getKey().substring(0,label.getKey().length()-6)+"/kind");if(rawKind instanceof String labelKind){boolean originalLabel=labelKind.startsWith("exact-original-")||labelKind.equals("observed-candidate-receipt")||labelKind.equals("original-document-text-geometry");if(a.optBoolean("conditionalLabel")==!originalLabel)hasLabel=true;}}
                            if(!hasLabel)continue;
                            for(var m:map.entrySet()){if(!m.getKey().startsWith(base+"/measurements/")||!(m.getValue() instanceof JSONObject proof))continue;String kind=proof.optString("kind");
                                if(spatial&&kind.equals("source-relative-image-region-box")&&exact(a.opt("normalizedBounds"),proof.opt("normalizedBounds"))){
                                    String expected=proof.optString("exactHostDecodedRasterCoordinateIdentity").isBlank()?"raster:"+a.getString("sourceRoot")+":"+proof.optString("actualOriginalRasterSha256")+":"+proof.optString("sourceCoordinateSpace"):"decoded:"+proof.optString("actualCommonDecodedRasterRawSha256")+":"+proof.optString("exactHostDecodedRasterCoordinateIdentity");
                                    if(expected.equals(coordinate)){matched=true;break;}
                                }else if(!spatial&&kind.equals("source-presentation-time-interval-us")&&coordinate.equals("clock:"+a.getString("sourceRoot")+":"+proof.optString("sourceTimelineReceiptSha256"))&&exact(a.opt("start"),proof.opt("sourceStartUs"))&&exact(a.opt("end"),proof.opt("sourceEndUs"))&&exact(a.opt("guard"),proof.opt("sourceTimingGuardUs"))){matched=true;break;}
                                else if(!spatial&&kind.equals("source-supported-temporal-interval")&&coordinate.equals("ordinal:"+a.getString("sourceRoot")+":"+proof.optString("sourceTemporalCoordinateSpace"))&&exact(a.opt("start"),proof.opt("firstOrdinal"))&&exact(a.opt("end"),proof.opt("lastOrdinal"))&&a.optLong("guard")==0){matched=true;break;}
                            }if(matched)break;
                        }if(!matched)return false;
                    }
                }
            }return true;
        }catch(Exception invalid){return false;}
    }
}
