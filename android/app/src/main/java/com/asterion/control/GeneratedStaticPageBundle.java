package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.net.URI;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.UUID;
import java.util.function.BooleanSupplier;

/** A verified, owner-selected static page and its exact manifest-local
 * stylesheet/raster resources. No disk path, ambient URL fetch, executable
 * source or other candidate can enter this one ephemeral projection. */
final class GeneratedStaticPageBundle implements AutoCloseable {
    // Delivered as the main document response header, not inserted into or
    // rewriting the generated HTML. In particular file:///android_asset and
    // child documents are not admitted by the original page's markup.
    static final String STATIC_CSP="default-src 'none'; script-src 'none'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'none'; connect-src 'none'; frame-src 'none'; child-src 'none'; object-src 'none'; worker-src 'none'; form-action 'none'; base-uri 'none'; navigate-to 'none'";
    record Asset(String path,String mime,String sha256,byte[] bytes){ByteArrayInputStream input(){return new ByteArrayInputStream(bytes);}void wipe(){Arrays.fill(bytes,(byte)0);}}
    private final String origin,page;
    private final Map<String,Asset> assets;
    private final int skipped;
    private final java.util.Set<String> returned=new java.util.HashSet<>();
    private int denied;private boolean rootReturned,closed;
    private GeneratedStaticPageBundle(String page,Map<String,Asset> assets,int skipped){
        this.origin="https://preview-"+UUID.randomUUID()+".invalid";this.page=page;this.assets=assets;this.skipped=skipped;
    }
    String pageUrl(){return origin+"/"+page;}
    synchronized boolean mainReturned(){return rootReturned;}
    synchronized int verifiedCompanions(){return Math.max(0,assets.size()-1);}
    synchronized int returnedCompanions(){return Math.max(0,returned.size()-(rootReturned?1:0));}
    synchronized int deniedRequests(){return denied;}
    int skipped(){return skipped;}
    private static String assetMime(String path){String p=path.toLowerCase(Locale.ROOT);
        if(p.endsWith(".css"))return "text/css";if(p.endsWith(".png"))return "image/png";
        if(p.endsWith(".jpg")||p.endsWith(".jpeg"))return "image/jpeg";
        if(p.endsWith(".webp"))return "image/webp";if(p.endsWith(".gif"))return "image/gif";return null;
    }
    private static boolean prefix(byte[] b,int at,int... values){if(at<0||b.length-at<values.length)return false;for(int i=0;i<values.length;i++)if((b[at+i]&255)!=values[i])return false;return true;}
    private static boolean validImage(String mime,byte[] bytes){return switch(mime){
        case "image/png"->prefix(bytes,0,137,80,78,71,13,10,26,10);
        case "image/jpeg"->prefix(bytes,0,255,216,255);
        case "image/webp"->prefix(bytes,0,82,73,70,70)&&prefix(bytes,8,87,69,66,80);
        case "image/gif"->prefix(bytes,0,71,73,70,56,55,97)||prefix(bytes,0,71,73,70,56,57,97);
        default->false;};}
    private static long upperBytes(GeneratedWorkFiles.Entry entry)throws Exception{Object text=entry.original().opt("source");if(text instanceof String s)return 3L*s.length();return entry.original().getJSONArray("bytes").length();}
    static GeneratedStaticPageBundle prepare(GeneratedWorkFiles.Entry chosen,List<GeneratedWorkFiles.Entry> entries,long memory,BooleanSupplier stopped)throws Exception{
        if(chosen==null||!"text/html".equals(chosen.mime())||memory<=0||stopped.getAsBoolean())throw new SecurityException("The selected static page is unavailable.");
        Map<String,Asset> exact=new LinkedHashMap<>();GeneratedWorkFiles.Entry current=null;int skipped=0;long used=0;
        for(var e:entries)if(e.path().equals(chosen.path())){if(current!=null||!chosen.sha256().equals(e.sha256()))throw new SecurityException("Selected generated page changed.");current=e;}
        if(current==null||!"text/html".equals(current.mime())||upperBytes(current)>memory)throw new SecurityException("Exact selected page exceeds the current preview working set.");
        try{
            byte[] data=GeneratedWorkFiles.checkedBytes(current);
            if(GeneratedWorkFiles.previewText(current,data)==null){Arrays.fill(data,(byte)0);throw new SecurityException("Original HTML is not valid UTF-8.");}
            exact.put(current.path(),new Asset(current.path(),"text/html",current.sha256(),data));used=data.length;
            for(var e:entries){if(stopped.getAsBoolean())throw new InterruptedException("static_preview_withdrawn");
                String mime=assetMime(e.path());if(mime==null||e.path().equals(chosen.path()))continue;
                if(upperBytes(e)>memory-used||!e.textSource()&&e.original().getJSONArray("bytes").length()>4*1024*1024){skipped++;continue;}
                byte[] bytes=GeneratedWorkFiles.checkedBytes(e);boolean accepted=false;
                try{
                    if("text/css".equals(mime))java.nio.charset.StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT).onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(bytes));
                    else if(!validImage(mime,bytes)){skipped++;continue;}
                    if(bytes.length>memory-used||exact.containsKey(e.path()))throw new SecurityException("Generated static resource identity or extent changed.");
                    exact.put(e.path(),new Asset(e.path(),mime,e.sha256(),bytes));used+=bytes.length;accepted=true;
                }finally{if(!accepted)Arrays.fill(bytes,(byte)0);}
            }
            if(stopped.getAsBoolean())throw new InterruptedException("static_preview_withdrawn");
            return new GeneratedStaticPageBundle(current.path(),exact,skipped);
        }catch(Exception|OutOfMemoryError unavailable){for(Asset asset:exact.values())asset.wipe();throw unavailable;}
    }
    /** Only the host's one exact main load and GET subresources named in the
     * same admitted manifest. Every other request is refused, never delegated. */
    synchronized Asset request(String raw,String method,boolean mainFrame){
        if(closed||!"GET".equals(method)){denied++;return null;}
        try{
            URI url=new URI(raw),base=new URI(origin);String path=url.getRawPath();
            if(!"https".equals(url.getScheme())||!base.getRawAuthority().equals(url.getRawAuthority())||url.getRawUserInfo()!=null||url.getRawQuery()!=null||url.getRawFragment()!=null||path==null||!path.startsWith("/")){denied++;return null;}
            Asset asset=assets.get(path.substring(1));if(asset==null||!path.equals("/"+asset.path())){denied++;return null;}
            if(mainFrame){if(rootReturned||!asset.path().equals(page)){denied++;return null;}rootReturned=true;}
            else if(!rootReturned||asset.path().equals(page)){denied++;return null;}
            returned.add(asset.path());return asset;
        }catch(Exception invalid){denied++;return null;}
    }
    @Override public synchronized void close(){if(closed)return;closed=true;for(Asset asset:assets.values())asset.wipe();assets.clear();returned.clear();}
}
