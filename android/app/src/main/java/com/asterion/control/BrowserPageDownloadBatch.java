package com.asterion.control;

import java.net.URI;
import java.util.Set;
import java.util.Locale;
import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only projection of one current rendered top-level page. It does
 * not enumerate hidden DOM, iframe data, network requests, credentials,
 * source manifests, decrypted media, or arbitrary page-supplied scripts. */
final class BrowserPageDownloadBatch {
    static final int WINDOW=16,MAX_URL=16384;
    private static final Set<String> KINDS=Set.of("link","file","image","audio","video","subtitle");
    private BrowserPageDownloadBatch(){}
    record Item(String url,String kind,String label){
        String displayUrl(){
            URI parsed=URI.create(url);
            String path=parsed.getRawPath();if(path==null||path.isBlank())path="/";
            if(path.length()>160)path=BrowserResearchText.completePrefix(path,160)+"…";
            return parsed.getHost()+(parsed.getPort()>0?":"+parsed.getPort():"")+path+(parsed.getRawQuery()==null?"":" · query retained privately");
        }
        String category(){return switch(kind){case "image"->"Image";case "audio"->"Audio";
            case "video"->"Video";case "subtitle"->"Subtitle";case "file"->"Download link";default->"Link";};}
        String display(){return (label.isBlank()?category():label)+"\n"+category()+" · "+displayUrl();}
        boolean matches(String filter){String q=filter.strip().toLowerCase(Locale.ROOT);
            return q.isEmpty()||(label+" "+category()+" "+displayUrl()).toLowerCase(Locale.ROOT).contains(q);}
    }
    record Page(int total,int next,java.util.List<Item> items,int unavailable){}
    static Item admit(String url,String kind,String label){
        if(!KINDS.contains(kind)||url==null||url.length()>MAX_URL||!BrowserNavigationPolicy.isWeb(url))return null;
        URI parsed=URI.create(url);
        if(parsed.getRawFragment()!=null)return null; // not a distinct network file
        String title=label==null?"":label.replaceAll("[\\p{Cntrl}\\p{Zl}\\p{Zp}]"," ").strip();
        return new Item(url,kind,BrowserResearchText.completePrefix(title,120));
    }
    static String script(int offset){
        if(offset<0)throw new IllegalArgumentException("Invalid page discovery offset");
        return SCRIPT.replace("__ASTERION_OFFSET__",Integer.toString(offset));
    }
    static Page decode(String raw,String document,int offset)throws Exception{
        JSONObject page=new JSONObject(new JSONArray("["+raw+"]").getString(0));
        if(!document.equals(page.opt("document"))||page.getInt("from")!=offset)throw new SecurityException("Current page changed");
        int total=page.getInt("total"),next=page.getInt("next");
        if(total<offset||next!=Math.min((long)total,(long)offset+WINDOW))throw new SecurityException("Page discovery position changed");
        JSONArray rows=page.getJSONArray("items");if(rows.length()>next-offset)throw new SecurityException("Unexpected discovery extent");
        java.util.ArrayList<Item> items=new java.util.ArrayList<>();int unavailable=page.getInt("unavailable");
        if(unavailable<0||unavailable>next-offset)throw new SecurityException("Invalid page discovery coverage");
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);
            Item item=admit(row.getString("url"),row.getString("kind"),row.optString("label"));if(item!=null)items.add(item);else unavailable++;}
        if(unavailable>next-offset)throw new SecurityException("Invalid page discovery coverage");
        return new Page(total,next,java.util.List.copyOf(items),unavailable);
    }
    private static final String SCRIPT="""
        (()=>{const from=__ASTERION_OFFSET__, nodes=document.querySelectorAll('a[href],img,video,audio,track[src]'), total=nodes.length,next=Math.min(total,from+16),items=[];let unavailable=0;
        function rendered(n){if(!n||!n.isConnected||!Array.from(n.getClientRects()).some(r=>r.width>0&&r.height>0))return false;for(let p=n;p&&p.nodeType===1;p=p.parentElement){const s=getComputedStyle(p);if(s.display==='none'||s.visibility==='hidden'||s.visibility==='collapse'||Number(s.opacity)===0)return false;}return true;}
        function direct(raw){if(!raw)return null;try{const u=new URL(raw,document.baseURI);if((u.protocol!=='http:'&&u.protocol!=='https:')||u.username||u.password||!u.hostname)return null;u.hash='';return u.href.length<=16384?u.href:null;}catch(e){return null;}}
        for(let i=from;i<next;i++){const n=nodes[i],tag=n.tagName.toLowerCase();let raw='',kind='',title='';
          if(tag==='track'){const p=n.parentElement;if(!p||!rendered(p)||!['video','audio'].includes(p.tagName.toLowerCase())||p.mediaKeys||!direct(p.currentSrc)||!['subtitles','captions'].includes(n.kind))continue;raw=n.src;kind='subtitle';title=n.label||n.srclang||'';}
          else{if(!rendered(n))continue;
            if(tag==='a'){raw=n.href;kind=n.hasAttribute('download')?'file':'link';title=n.getAttribute('download')||n.innerText||n.getAttribute('aria-label')||n.title||'';}
            else if(tag==='img'){if(!n.currentSrc||!n.naturalWidth)continue;raw=n.currentSrc;kind='image';title=n.alt||n.title||'';}
            else{if(!n.currentSrc||!n.readyState||n.mediaKeys)continue;raw=n.currentSrc;kind=tag;title=n.getAttribute('aria-label')||n.title||'';}}
          const url=direct(raw);if(!url){unavailable++;continue;}
          items.push({url,kind,label:String(title).slice(0,120)});
        }return JSON.stringify({document:location.href,from,total,next,items,unavailable});})()
        """;
}
