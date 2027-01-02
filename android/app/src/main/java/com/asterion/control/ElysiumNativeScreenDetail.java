package com.asterion.control;

import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.function.BooleanSupplier;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact source-detail re-observation. The native RGB publication and its
 * lossy preview are different rasters sharing an observed viewport and time.
 * No pixel equivalence, content identity, new capture or temporal endpoint
 * is inferred from this relationship. */
final class ElysiumNativeScreenDetail {
    private ElysiumNativeScreenDetail(){}
    record Snapshot(int nativeWidth,int nativeHeight,int previewWidth,int previewHeight,long generation,long elapsed,byte[] rgb) implements AutoCloseable{
        synchronized byte[] copy(){return rgb.clone();}
        int bytes(){return rgb.length;}
        @Override public synchronized void close(){Arrays.fill(rgb,(byte)0);}
    }
    private static String pin(byte[] bytes,int width,int height)throws Exception{
        MessageDigest sha=MessageDigest.getInstance("SHA-256");sha.update(ByteBuffer.allocate(8).putInt(width).putInt(height).array());StringBuilder out=new StringBuilder(64);for(byte b:sha.digest(bytes)){out.append(Character.forDigit((b>>>4)&15,16));out.append(Character.forDigit(b&15,16));}return out.toString();
    }
    static int[] project(int[] nativeBox,int nw,int nh,int pw,int ph){
        if(nw<1||nh<1||pw<1||ph<1||pw>nw||ph>nh||nativeBox==null||nativeBox.length!=4||nativeBox[0]<0||nativeBox[1]<0||
            nativeBox[2]>nw||nativeBox[3]>nh||nativeBox[0]>=nativeBox[2]||nativeBox[1]>=nativeBox[3])throw new IllegalArgumentException("native screen detail extent");
        return new int[]{(int)((long)nativeBox[0]*pw/nw),(int)((long)nativeBox[1]*ph/nh),(int)(((long)nativeBox[2]*pw+nw-1)/nw),(int)(((long)nativeBox[3]*ph+nh-1)/nh)};
    }
    private static boolean overlaps(int[] a,int[] b){return Math.min(a[2],b[2])>Math.max(a[0],b[0])&&Math.min(a[3],b[3])>Math.max(a[1],b[1]);}
    private record Region(String entity,String text,int[] box){}
    private static JSONArray box(int[] a){return new JSONArray().put(a[0]).put(a[1]).put(a[2]).put(a[3]);}
    private static int[] parseBox(JSONArray a,int offset)throws Exception{return new int[]{a.getInt(offset),a.getInt(offset+1),a.getInt(offset+2),a.getInt(offset+3)};}
    private static JSONObject fact(String root,String predicate,JSONArray args,boolean hypothesized)throws Exception{
        return new JSONObject().put("id",root+":"+predicate+":"+ControlReviewedEvidence.sha(args.toString())).put("atom",new JSONObject().put("predicate",predicate).put("arguments",args).put("negative",false)).put("epistemic",hypothesized?"hypothesis":"observed").put("sources",new JSONArray().put(root));
    }
    private static void add(JSONArray facts,Set<String> ids,JSONObject row)throws Exception{if(ids.add(row.getString("id")))facts.put(row);}
    private static void check(BooleanSupplier stop)throws InterruptedException{if(stop.getAsBoolean())throw new InterruptedException("native screen detail source retired");}
    /** Existing native OCR on the actual native source, not a rescaled preview.
     * Every promoted candidate includes its exact native box and conservative
     * outward-rounded projection into the existing preview coordinate frame.
     * Competing overlapping original/preview readings remain hypotheses. */
    static boolean observe(JSONObject source,Snapshot snapshot,byte[] rgb,String question,BooleanSupplier stop)throws Exception{
        check(stop);int nw=snapshot.nativeWidth(),nh=snapshot.nativeHeight(),pw=snapshot.previewWidth(),ph=snapshot.previewHeight();
        if((long)nw*nh*3!=rgb.length)throw new SecurityException("native screen detail extent");
        String root=source.getString("sourceRoot");if(!root.equals("reviewed-image:"+source.getString("sourceRevision")))throw new SecurityException("native screen detail preview identity");
        String nativePin=pin(rgb,nw,nh),objective=ControlReviewedEvidence.sha(question);
        var reading=ControlImageTextRecognition.inspect(nw,nh,rgb,stop);
        if(reading==null||!reading.resourceAdmitted())return false;
        reading=ControlImageTextRecognition.refineTable(nw,nh,rgb,reading,question,stop);
        check(stop);if(reading==null||!reading.resourceAdmitted()||!reading.modelRevision().matches("[a-f0-9]{64}"))return false;
        JSONArray facts=source.getJSONArray("facts");Set<String> ids=new HashSet<>();List<Region> regions=new ArrayList<>();java.util.Map<String,String> words=new java.util.HashMap<>();
        List<JSONArray> boxes=new ArrayList<>();for(int i=0;i<facts.length();i++){JSONObject f=facts.getJSONObject(i),atom=f.getJSONObject("atom");ids.add(f.getString("id"));JSONArray a=atom.getJSONArray("arguments");if("local_ocr_candidate_text".equals(atom.optString("predicate"))&&a.length()==2)words.put(a.getString(0),a.getString(1));else if("local_ocr_candidate_bounds".equals(atom.optString("predicate"))&&a.length()==5)boxes.add(a);}
        for(JSONArray a:boxes)regions.add(new Region(a.getString(0),words.get(a.getString(0)),parseBox(a,1)));
        JSONArray scope=new JSONArray().put(root).put(nativePin).put(nw).put(nh).put(pw).put(ph).put(snapshot.generation()).put(snapshot.elapsed()).put(objective).put(reading.modelRevision());
        JSONObject receipt=fact(root,"image_original_screen_native_detail_projection_receipt",scope,false);String receiptId=receipt.getString("id");add(facts,ids,receipt);
        for(var line:reading.lines()){
            check(stop);if(line.admitted()<2||line.admitted()>line.total()||line.text().isBlank())continue;
            int[] original={line.left(),line.top(),line.right(),line.bottom()},projected;try{projected=project(original,nw,nh,pw,ph);}catch(IllegalArgumentException invalid){continue;}
            List<Region> overlap=regions.stream().filter(r->overlaps(r.box(),projected)).toList();
            String entity=root+":ocr-line:native-detail-"+ControlReviewedEvidence.sha(box(original).toString());boolean candidate=overlap.isEmpty();
            if(!candidate){if(overlap.size()!=1)continue;entity=overlap.get(0).entity();}
            JSONArray witness=new JSONArray().put(entity).put(receiptId).put(box(original)).put(box(projected)).put(line.text()).put(line.tentative()).put(line.admitted()).put(line.total()).put(candidate);
            add(facts,ids,fact(root,"local_ocr_native_detail_projection",witness,!candidate));
            if(!candidate)continue;
            add(facts,ids,fact(root,"local_ocr_candidate",new JSONArray().put(root).put(entity),false));
            add(facts,ids,fact(root,"local_ocr_candidate_text",new JSONArray().put(entity).put(line.text()),false));
            add(facts,ids,fact(root,"local_ocr_tentative_text",new JSONArray().put(entity).put(line.tentative()),false));
            add(facts,ids,fact(root,"local_ocr_candidate_bounds",new JSONArray().put(entity).put(projected[0]).put(projected[1]).put(projected[2]).put(projected[3]),false));
            add(facts,ids,fact(root,"local_ocr_candidate_support",new JSONArray().put(entity).put(line.admitted()).put(line.total()),false));
            add(facts,ids,fact(root,"image_text_hypothesis",new JSONArray().put(entity).put(line.tentative()),true));
            regions.add(new Region(entity,line.text(),projected));
        }
        check(stop);return true;
    }
    /** Only the exact emitted detail facts are host-pinned. Later compatible
     * original preview/temporal observations can extend the packet. */
    static String detailPin(JSONObject source)throws Exception{
        JSONArray detail=new JSONArray(),facts=source.getJSONArray("facts");Set<String> entities=new HashSet<>();
        for(int i=0;i<facts.length();i++){JSONObject f=facts.getJSONObject(i),a=f.getJSONObject("atom");String p=a.getString("predicate");if("image_original_screen_native_detail_projection_receipt".equals(p)||"local_ocr_native_detail_projection".equals(p)){detail.put(f);if("local_ocr_native_detail_projection".equals(p)&&Boolean.TRUE.equals(a.getJSONArray("arguments").opt(8)))entities.add(a.getJSONArray("arguments").getString(0));}}
        for(int i=0;i<facts.length();i++){JSONObject f=facts.getJSONObject(i),a=f.getJSONObject("atom");JSONArray args=a.getJSONArray("arguments");String predicate=a.getString("predicate");if(Set.of("local_ocr_candidate_text","local_ocr_tentative_text","local_ocr_candidate_bounds","local_ocr_candidate_support","image_text_hypothesis").contains(predicate)&&entities.contains(args.optString(0))||"local_ocr_candidate".equals(predicate)&&entities.contains(args.optString(1)))detail.put(f);}
        return detail.length()==0?"":ControlReviewedEvidence.sha(detail.toString());
    }
}
