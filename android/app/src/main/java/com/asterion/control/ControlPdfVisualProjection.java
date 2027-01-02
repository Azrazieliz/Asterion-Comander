package com.asterion.control;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Matrix;
import android.graphics.RectF;
import android.graphics.pdf.PdfRenderer;
import android.os.Build;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Locale;
import java.util.Set;
import java.util.TreeSet;

/** Runs only inside the existing isolated, permissionless selected-PDF worker.
 * Actual grayscale renders and original PDF text bounds are separate source
 * observations. Unbounded text or multiline spans with unknown exact splits
 * are never fabricated into per-word locations.
 */
final class ControlPdfVisualProjection {
    static final int MAX_BYTES=24<<20;
    private ControlPdfVisualProjection(){}
    private record Candidate(int page,int pointsW,int pointsH,Set<String> covered,double score,int textGeometryCount){}
    private static String hex(byte[] b){final char[] alphabet="0123456789abcdef".toCharArray(),out=new char[b.length*2];for(int i=0;i<b.length;i++){int v=b[i]&255;out[i*2]=alphabet[v>>>4];out[i*2+1]=alphabet[v&15];}String value=new String(out);Arrays.fill(out,'\0');return value;}
    private static String digest(byte[] raw)throws Exception{return hex(MessageDigest.getInstance("SHA-256").digest(raw));}
    private static Set<String> terms(String text){HashSet<String> out=new HashSet<>();for(String t:text.toLowerCase(Locale.ROOT).split("[^\\p{L}\\p{N}]+"))if(!t.isBlank()&&(!Set.of("what","how","the","and","for","this","that","with","from","which","where","about","document","pdf","page","explain","show").contains(t)))out.add(t);return out;}
    private static JSONArray bounds(RectF box,int w,int h){
        if(!Float.isFinite(box.left)||!Float.isFinite(box.top)||!Float.isFinite(box.right)||!Float.isFinite(box.bottom))return null;
        int l=(int)Math.floor(Math.max(0,Math.min(w,box.left))*10000.0/w),t=(int)Math.floor(Math.max(0,Math.min(h,box.top))*10000.0/h),
            r=(int)Math.ceil(Math.max(0,Math.min(w,box.right))*10000.0/w),b=(int)Math.ceil(Math.max(0,Math.min(h,box.bottom))*10000.0/h);
        return l<r&&t<b?new JSONArray().put(l).put(t).put(r).put(b):null;
    }
    private static JSONArray sourceText(PdfRenderer.Page page,int w,int h)throws Exception{
        JSONArray lines=new JSONArray();if(Build.VERSION.SDK_INT<35)return lines;
        int kept=0;
        for(android.graphics.pdf.content.PdfPageTextContent part:page.getTextContents()){
            String value=part.getText();if(value==null||value.isEmpty()||value.length()>8192)continue;
            java.util.List<RectF> boxes=part.getBounds();if(boxes==null||boxes.isEmpty())continue;
            String[] split=value.split("\\r?\\n",-1);
            if(split.length==boxes.size()){
                for(int i=0;i<split.length;i++){if(split[i].isBlank())continue;JSONArray b=bounds(boxes.get(i),w,h);if(b==null)continue;kept+=split[i].length();
                    lines.put(new JSONObject().put("b",b).put("text",split[i]).put("geometryScope","original-pdf-text-line-bounds"));
                    if(lines.length()>=3000||kept>=100000)return lines;}
            }else{
                RectF union=new RectF(boxes.get(0));for(int i=1;i<boxes.size();i++)union.union(boxes.get(i));JSONArray b=bounds(union,w,h);if(b==null)continue;
                kept+=value.length();lines.put(new JSONObject().put("b",b).put("text",value).put("geometryScope",boxes.size()==1?"original-pdf-text-line-bounds":"original-unsplit-text-content-bounds-union"));
                if(lines.length()>=3000||kept>=100000)return lines;
            }
        }
        return lines;
    }
    private static byte[] renderRgb(PdfRenderer.Page page,int w,int h)throws Exception{
        Bitmap bmp=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);int[] row=new int[w];byte[] rgb=new byte[w*h*3];boolean complete=false;
        try{bmp.eraseColor(Color.WHITE);Matrix matrix=new Matrix();matrix.setScale((float)w/page.getWidth(),(float)h/page.getHeight());page.render(bmp,null,matrix,PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
            for(int y=0;y<h;y++){bmp.getPixels(row,0,w,0,y,w,1);for(int x=0;x<w;x++)ControlPdfPageRgb.composite(row[x],rgb,(y*w+x)*3);}
            complete=true;return rgb;
        }finally{Arrays.fill(row,0);if(!complete)Arrays.fill(rgb,(byte)0);bmp.recycle();}
    }
    static byte[] project(PdfRenderer pdf,String documentPin,String objective)throws Exception{
        if(!documentPin.matches("[0-9a-f]{64}")||objective.isBlank())throw new IllegalArgumentException("invalid_pdf_visual_objective");
        int count=pdf.getPageCount();if(count<=0)throw new IllegalArgumentException("invalid_pdf_range_or_size");
        Set<String> q=terms(objective);TreeSet<Integer> explicit=ControlPdfPageSelection.explicit(objective,count);
        java.util.ArrayDeque<Integer> explicitOrder=new java.util.ArrayDeque<>(explicit);explicitOrder.add(1);if(count>1)explicitOrder.add(count);
        long scanDeadline=System.nanoTime()+java.util.concurrent.TimeUnit.SECONDS.toNanos(22);
        // Progressive interval subdivision does not allocate an inventory of
        // every page in a substantial document before bounded inspection.
        java.util.ArrayDeque<int[]> intervals=new java.util.ArrayDeque<>();intervals.add(new int[]{1,count});HashSet<Integer> scanned=new HashSet<>();
        ArrayList<Candidate> chosen=new ArrayList<>();int extractedPages=0;
        while(!explicitOrder.isEmpty()||!intervals.isEmpty()){if(explicitOrder.isEmpty()&&System.nanoTime()>=scanDeadline&&extractedPages>0)break;int n;if(!explicitOrder.isEmpty())n=explicitOrder.removeFirst();else{int[] interval=intervals.removeFirst();if(interval[1]-interval[0]<=1)continue;n=interval[0]+(interval[1]-interval[0])/2;intervals.addLast(new int[]{interval[0],n});intervals.addLast(new int[]{n,interval[1]});}if(!scanned.add(n))continue;try(PdfRenderer.Page page=pdf.openPage(n-1)){
            int pw=page.getWidth(),ph=page.getHeight();if(pw<1||ph<1)continue;JSONArray rows=sourceText(page,pw,ph);double score=explicit.contains(n)?10000:0;
            HashSet<String> covered=new HashSet<>();double local=0;boolean figureHead=false;for(int j=0;j<rows.length();j++){String text=rows.getJSONObject(j).getString("text");Set<String> r=terms(text);r.retainAll(q);covered.addAll(r);local=Math.max(local,r.size());String low=text.strip().toLowerCase(Locale.ROOT);if((low.startsWith("figure ")||low.startsWith("fig.")||low.startsWith("chart ")||low.startsWith("diagram ")||low.startsWith("table "))&&r.size()>=2)figureHead=true;}
            score+=covered.size()*4+local*2+(figureHead?8:0)+(n==1?0.2:0);chosen.add(new Candidate(n,pw,ph,Set.copyOf(covered),score,rows.length()));extractedPages++;
        }}
        ArrayList<Candidate> textCandidates=new ArrayList<>(chosen);ArrayList<Candidate> pending=new ArrayList<>(chosen);chosen=new ArrayList<>();HashSet<String> alreadyCovered=new HashSet<>();java.util.HashMap<Integer,Integer> distance=new java.util.HashMap<>();
        JSONArray pages=new JSONArray();long bytes=0;long rasterBudget=MAX_BYTES-(2L<<20);int remainingExplicit=explicit.size();
        // Cover distinct original objective terms and spread unresolved
        // source views before adding redundant adjacent pages. Reconsider
        // priorities only for the source pages that can actually fit the
        // current transport budget, not a quadratic full document ordering.
        while(!pending.isEmpty()&&rasterBudget-bytes>48L*48*2+512){
            Candidate best=null;double bestPriority=Double.NEGATIVE_INFINITY;
            for(Candidate c:pending){long novelty=c.covered.stream().filter(t->!alreadyCovered.contains(t)).count();int separation=distance.getOrDefault(c.page,count);
                double priority=c.score+novelty*8.0+(chosen.isEmpty()?0.0:Math.min(3.0,3.0*separation/Math.max(1,count-1)));
                if(best==null||explicit.contains(c.page)&&!explicit.contains(best.page)||explicit.contains(c.page)==explicit.contains(best.page)&&(priority>bestPriority||priority==bestPriority&&c.page<best.page)){best=c;bestPriority=priority;}}
            Candidate c=best;pending.remove(c);try(PdfRenderer.Page page=pdf.openPage(c.page-1)){
                if(c.pointsW!=page.getWidth()||c.pointsH!=page.getHeight())throw new SecurityException("original_pdf_page_geometry_changed");
                boolean requested=explicit.contains(c.page);long available=rasterBudget-bytes;
                // A long explicitly selected range must not be crowded out by
                // full-resolution first pages. Share the actual remaining
                // transport allowance between requested pages; unrelated pages
                // use only the remainder and retain the established quality.
                long share=requested?available/Math.max(1,remainingExplicit--):available;
                JSONArray actualText=sourceText(page,c.pointsW,c.pointsH);long overhead=actualText.toString().getBytes(StandardCharsets.UTF_8).length+512L;
                ControlPdfPageSelection.Extent extent=ControlPdfPageSelection.extent(c.pointsW,c.pointsH,share-overhead);
                if(extent==null)continue;int w=extent.width(),h=extent.height();long cost=extent.rasterBytes()+overhead;
                if(cost>available)continue;byte[] rgb=renderRgb(page,w,h),gray=null;
                try{gray=ControlPdfPageRgb.gray(rgb,w,h);JSONObject row=new JSONObject().put("page",c.page).put("width",w).put("height",h).put("graySha256",digest(gray)).put("textLines",actualText);
                    String packed=ControlPdfPageRgb.pack(rgb,w,h);long colorCost=overhead+packed.length()+160L;
                    // Compressed RGB replaces (rather than duplicates) gray
                    // transport. Preserve previous grayscale coverage when a
                    // high-entropy page cannot fit the actual selected share.
                    if(colorCost<=share&&colorCost<=available){row.put("rgbDeflate",packed).put("rgbSha256",ControlPdfPageRgb.sha(rgb));bytes+=Math.max(cost,colorCost);}
                    else{row.put("gray",hex(gray));bytes+=cost;}pages.put(row);}
                finally{Arrays.fill(rgb,(byte)0);if(gray!=null)Arrays.fill(gray,(byte)0);}
                chosen.add(c);alreadyCovered.addAll(c.covered);for(Candidate rest:pending)distance.merge(rest.page,Math.abs(c.page-rest.page),Math::min);
            }
        }
        // The serialized original coordinate scopes remain in page order.
        ArrayList<JSONObject> orderedPages=new ArrayList<>();for(int i=0;i<pages.length();i++)orderedPages.add(pages.getJSONObject(i));orderedPages.sort(java.util.Comparator.comparingInt(v->v.optInt("page")));pages=new JSONArray(orderedPages);
        if(pages.length()==0)throw new IllegalArgumentException("pdf_visual_no_rendered_source_page");
        JSONObject document=new JSONObject().put("format","original-pdf-render-and-text-layer-v1").put("documentSha256",documentPin).put("pageCount",count).put("pages",pages);
        HashSet<Integer> rendered=new HashSet<>();for(int i=0;i<pages.length();i++)rendered.add(pages.getJSONObject(i).getInt("page"));JSONArray textObservations=new JSONArray();long textBudget=1L<<20;
        textCandidates.sort(java.util.Comparator.comparingDouble(Candidate::score).reversed().thenComparingInt(Candidate::page));HashSet<Integer> selectedText=new HashSet<>();ArrayList<Candidate> orderedText=new ArrayList<>();for(Candidate c:chosen)if(selectedText.add(c.page))orderedText.add(c);for(Candidate c:textCandidates)if(selectedText.add(c.page))orderedText.add(c);for(Candidate c:orderedText){if(textBudget<=0)break;if(c.textGeometryCount==0)continue;JSONArray lines;try(PdfRenderer.Page page=pdf.openPage(c.page-1)){lines=sourceText(page,c.pointsW,c.pointsH);}if(lines.length()==0)continue;JSONArray actual=new JSONArray();
            for(int j=0;j<lines.length();j++){JSONObject line=lines.getJSONObject(j);long cost=line.toString().getBytes(StandardCharsets.UTF_8).length+2L;if(cost>textBudget)break;textBudget-=cost;actual.put(line);}
            if(actual.length()>0)textObservations.put(new JSONObject().put("page",c.page).put("originalPointWidth",c.pointsW).put("originalPointHeight",c.pointsH).put("textLines",actual)
                .put("actualAvailableOriginalTextGeometryCount",lines.length()).put("actualRetainedOriginalTextGeometryCount",actual.length()).put("originalRenderedPageAvailable",rendered.contains(c.page)));
        }
        byte[] output=new JSONObject().put("schema","asterion.control.android-original-selected-pdf-visual-projection/1").put("document",document)
            .put("actualTextGeometryScannedPageCount",extractedPages).put("actualRemainingUnscannedOriginalPageCount",count-extractedPages).put("actualOriginalPdfTextObservations",textObservations).put("actualRenderedPageCount",pages.length())
            .put("originalTextLayerAvailableOnPlatform",Build.VERSION.SDK_INT>=35).put("unprocessedOriginalPageCount",count-pages.length())
            .put("allOriginalPageVisualContentEstablished",false).put("pdfSourceRetentionAuthorized",false).toString().getBytes(StandardCharsets.UTF_8);
        if(output.length>MAX_BYTES){Arrays.fill(output,(byte)0);throw new IllegalArgumentException("pdf_visual_projection_budget");}return output;
    }
}
