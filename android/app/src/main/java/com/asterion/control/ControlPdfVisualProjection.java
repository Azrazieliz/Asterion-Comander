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
    private record Candidate(int page,int pointsW,int pointsH,JSONArray lines,double score){}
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
    private static byte[] render(PdfRenderer.Page page,int w,int h)throws Exception{
        Bitmap bmp=Bitmap.createBitmap(w,h,Bitmap.Config.ARGB_8888);int[] row=new int[w];byte[] gray=new byte[w*h];boolean complete=false;
        try{bmp.eraseColor(Color.WHITE);Matrix matrix=new Matrix();matrix.setScale((float)w/page.getWidth(),(float)h/page.getHeight());page.render(bmp,null,matrix,PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY);
            for(int y=0;y<h;y++){bmp.getPixels(row,0,w,0,y,w,1);for(int x=0;x<w;x++){
                int p=row[x],a=p>>>24,r=(p>>>16)&255,g=(p>>>8)&255,b=p&255;int l=(r*54+g*183+b*19+128)/256;gray[y*w+x]=(byte)((a*l+255*(255-a)+127)/255);}}
            complete=true;return gray;
        }finally{Arrays.fill(row,0);if(!complete)Arrays.fill(gray,(byte)0);bmp.recycle();}
    }
    static byte[] project(PdfRenderer pdf,String documentPin,String objective)throws Exception{
        if(!documentPin.matches("[0-9a-f]{64}")||objective.isBlank()||objective.length()>4096)throw new IllegalArgumentException("invalid_pdf_visual_objective");
        int count=pdf.getPageCount();if(count<=0)throw new IllegalArgumentException("invalid_pdf_range_or_size");
        Set<String> q=terms(objective);TreeSet<Integer> explicit=new TreeSet<>();java.util.regex.Matcher m=java.util.regex.Pattern.compile("(?:page|p\\.)\\s*(\\d{1,6})",java.util.regex.Pattern.CASE_INSENSITIVE).matcher(objective);while(m.find()){try{int n=Integer.parseInt(m.group(1));if(n>=1&&n<=count)explicit.add(n);}catch(NumberFormatException ignored){}}
        TreeSet<Integer> inspect=new TreeSet<>(explicit);int scan=Math.min(count,120);for(int i=0;i<scan;i++)inspect.add(scan<=1?1:1+(int)((long)i*(count-1)/(scan-1)));
        ArrayList<Candidate> chosen=new ArrayList<>();int extractedPages=0;
        for(int n:inspect){try(PdfRenderer.Page page=pdf.openPage(n-1)){
            int pw=page.getWidth(),ph=page.getHeight();if(pw<1||ph<1)continue;JSONArray rows=sourceText(page,pw,ph);double score=explicit.contains(n)?10000:0;
            HashSet<String> covered=new HashSet<>();double local=0;boolean figureHead=false;for(int j=0;j<rows.length();j++){String text=rows.getJSONObject(j).getString("text");Set<String> r=terms(text);r.retainAll(q);covered.addAll(r);local=Math.max(local,r.size());String low=text.strip().toLowerCase(Locale.ROOT);if((low.startsWith("figure ")||low.startsWith("fig.")||low.startsWith("chart ")||low.startsWith("diagram ")||low.startsWith("table "))&&r.size()>=2)figureHead=true;}
            score+=covered.size()*4+local*2+(figureHead?8:0)+(n==1?0.2:0);chosen.add(new Candidate(n,pw,ph,rows,score));extractedPages++;
            chosen.sort((a,b)->{int cmp=Double.compare(b.score,a.score);return cmp!=0?cmp:Integer.compare(a.page,b.page);});if(chosen.size()>20)chosen.remove(chosen.size()-1);
        }}
        ArrayList<Candidate> textCandidates=new ArrayList<>(chosen);chosen=new ArrayList<>(chosen.subList(0,Math.min(8,chosen.size())));chosen.sort(java.util.Comparator.comparingInt(Candidate::page));JSONArray pages=new JSONArray();long bytes=0;
        for(Candidate c:chosen){try(PdfRenderer.Page page=pdf.openPage(c.page-1)){
            if(c.pointsW!=page.getWidth()||c.pointsH!=page.getHeight())throw new SecurityException("original_pdf_page_geometry_changed");
            double scale=Math.min(2.,960./Math.max(c.pointsW,c.pointsH));int w=Math.max(1,(int)Math.round(c.pointsW*scale)),h=Math.max(1,(int)Math.round(c.pointsH*scale));
            if(w<48||h<48||w>1700||h>2200)continue;byte[] gray=render(page,w,h);
            try{bytes+=gray.length*2L+c.lines.toString().getBytes(StandardCharsets.UTF_8).length;if(bytes>MAX_BYTES-65536)break;
                pages.put(new JSONObject().put("page",c.page).put("width",w).put("height",h).put("gray",hex(gray)).put("graySha256",digest(gray)).put("textLines",c.lines));}
            finally{Arrays.fill(gray,(byte)0);}
        }}
        if(pages.length()==0)throw new IllegalArgumentException("pdf_visual_no_rendered_source_page");
        JSONObject document=new JSONObject().put("format","original-pdf-render-and-text-layer-v1").put("documentSha256",documentPin).put("pageCount",count).put("pages",pages);
        HashSet<Integer> rendered=new HashSet<>();for(int i=0;i<pages.length();i++)rendered.add(pages.getJSONObject(i).getInt("page"));JSONArray textObservations=new JSONArray();long textBudget=1L<<20;
        for(Candidate c:textCandidates){if(c.lines.length()==0||textBudget<=0)continue;JSONArray actual=new JSONArray();
            for(int j=0;j<c.lines.length();j++){JSONObject line=c.lines.getJSONObject(j);long cost=line.toString().getBytes(StandardCharsets.UTF_8).length+2L;if(cost>textBudget)break;textBudget-=cost;actual.put(line);}
            if(actual.length()>0)textObservations.put(new JSONObject().put("page",c.page).put("originalPointWidth",c.pointsW).put("originalPointHeight",c.pointsH).put("textLines",actual)
                .put("actualAvailableOriginalTextGeometryCount",c.lines.length()).put("actualRetainedOriginalTextGeometryCount",actual.length()).put("originalRenderedPageAvailable",rendered.contains(c.page)));
        }
        byte[] output=new JSONObject().put("schema","asterion.control.android-original-selected-pdf-visual-projection/1").put("document",document)
            .put("actualTextGeometryScannedPageCount",extractedPages).put("actualOriginalPdfTextObservations",textObservations).put("actualRenderedPageCount",pages.length())
            .put("originalTextLayerAvailableOnPlatform",Build.VERSION.SDK_INT>=35).put("unprocessedOriginalPageCount",count-pages.length())
            .put("allOriginalPageVisualContentEstablished",false).put("pdfSourceRetentionAuthorized",false).toString().getBytes(StandardCharsets.UTF_8);
        if(output.length>MAX_BYTES){Arrays.fill(output,(byte)0);throw new IllegalArgumentException("pdf_visual_projection_budget");}return output;
    }
}
