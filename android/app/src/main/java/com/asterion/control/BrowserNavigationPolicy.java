package com.asterion.control;

import java.net.URI;
import java.net.URLDecoder;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.text.Normalizer;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.Set;
import java.util.regex.Pattern;

/** Original Browser navigation and privacy rules, independent of the Android view lifecycle. */
final class BrowserNavigationPolicy {
    static final String HOME="about:blank";
    private BrowserNavigationPolicy(){}
    static String resolve(String raw,String prefix){
        String value=raw==null?"":raw.trim();
        if(value.isEmpty()||HOME.equals(value)||TorAddressPolicy.looksOnion(value))return HOME;
        if(value.length()>16384||value.chars().anyMatch(c->c<32||c==127)||value.indexOf('\\')>=0)return HOME;
        String lower=value.toLowerCase(Locale.ROOT);
        if(lower.startsWith("http://")||lower.startsWith("https://"))
            return isWeb(value)?value:HOME;
        // A bare hostname with an explicit port is an address, not a scheme.
        boolean hostPort=value.matches("(?i)^[a-z0-9.-]+\\.[a-z0-9.-]+:[0-9]+(?:[/?#].*)?$");
        if(!hostPort&&value.matches("(?i)^[a-z][a-z0-9+.-]*:.*"))return HOME;
        if(value.contains(" ")||!value.contains("."))return prefix+URLEncoder.encode(value,StandardCharsets.UTF_8);
        String address="https://"+value;
        return isWeb(address)?address:HOME;
    }
    static boolean isWeb(String value){
        if(value==null||value.indexOf('\\')>=0||TorRoutePolicy.onionHost(value))return false;
        try{
            URI u=URI.create(value);String scheme=u.getScheme();
            return ("https".equalsIgnoreCase(scheme)||"http".equalsIgnoreCase(scheme))&&
                u.getHost()!=null&&!u.getHost().isBlank()&&u.getRawUserInfo()==null&&
                (u.getPort()==-1||(u.getPort()>0&&u.getPort()<=65535));
        }catch(Exception invalid){return false;}
    }
    // Persist an exact replayable destination or none. Never silently turn a
    // search, deep link or protected callback into a different page. The
    // conservative navigation allowlist is intentionally narrower than isWeb().
    private static final Set<String> NAVIGATION_KEYS=Set.of(
        "q","query","search","page","p","offset","start","limit","sort","order",
        "lang","hl","locale","category","tag","topic","section","view","type","id",
        "v","t","tab","filter","slug","ref","utm_source","utm_medium","utm_campaign",
        "utm_term","utm_content","word","mode","s_mode","search_type","artwork_id","illust_id",
        "work_id","novel_id","chapter","chapter_id","volume","episode","episode_id","post_id",
        "thread_id","comment_id","index","cursor","offset_id","before","after","rating",
        "duration","quality","resolution","size","width","height","format","media","content_type",
        "ai_type","display","layout","view_mode","selected","item","item_id","collection","series");
    private static final Set<String> BING_KEYS=Set.of(
        "form","first","count","qft","filters","qpvt","pq","qs","sc","sk","sp",
        "cvid","ghsh","ghacc","ghpl","ajaxhist","ajaxserp","vt","sim","cw","ch",
        "tsc","adlt","setlang","setmkt","mkt","cc","safesearch","rdr","lq","iss");
    private static final Set<String> GOOGLE_KEYS=Set.of(
        "tbm","udm","oq","source","sourceid","ie","oe","safe","num","filter",
        "gl","ei","ved","biw","bih","sclient","client","uact","sa","gs_lcrp",
        "gs_lp","sca_esv");
    private static final Set<String> DUCKDUCKGO_KEYS=Set.of(
        "ia","iax","iar","iaf","kl","kp","kz","k1","kae","kav","df","t","atb");
    private static final Set<String> BRAVE_KEYS=Set.of("source","spellcheck","offset","country","safesearch","tf");
    private static boolean hostOrSubdomain(String host,String domain){
        return host.equals(domain)||host.endsWith("."+domain);
    }
    private static boolean publicSearch(String host,String path,String key){
        if(hostOrSubdomain(host,"bing.com")&&(path.equals("/search")||path.equals("/images/search")||
            path.equals("/videos/search")||path.equals("/news/search")))return BING_KEYS.contains(key);
        if((host.equals("www.google.com")||host.equals("google.com"))&&path.equals("/search"))
            return GOOGLE_KEYS.contains(key);
        if(hostOrSubdomain(host,"duckduckgo.com")&&(path.isEmpty()||path.equals("/")))
            return DUCKDUCKGO_KEYS.contains(key);
        if(host.equals("search.brave.com")&&(path.equals("/search")||path.equals("/images")||
            path.equals("/videos")||path.equals("/news")))return BRAVE_KEYS.contains(key);
        return false;
    }
    private static final Pattern PRIVATE_ROUTE=Pattern.compile(
        "(?i)(?:^|/)(?:oauth2?|auth|authorize|authorization|callback|sso|signin|sign-in|login|logout|token|password|reset|reset-password|verify|magic-link|session)(?:[/;?#]|$)");
    private static final Pattern PRIVATE_ARGUMENT=Pattern.compile(
        "(?i)https?://|(?:access_token|refresh_token|id_token|client_secret|password|authorization|oauth_token|api_key|signature|session_id|\\btoken|\\bjsessionid|\\bphpsessid)\\s*="+
        "|[?&#;]\\s*[^?&#;=\\s]+\\s*=");
    private static final Pattern ESCAPE=Pattern.compile("%[0-9A-Fa-f]{2}");
    private static final Pattern LITERAL_PERCENT=Pattern.compile("%(?![0-9A-Fa-f]{2})");
    // Inspect only. Do not retain nested arguments, credential routes, or
    // ambiguous encoding beyond the inspection budget. A literal percent in
    // a search term is data. The only replayable result is the original URL.
    private static boolean retainablePart(String decoded,boolean path){
        for(int layer=1;;layer++){
            if(decoded.chars().anyMatch(c->c<32||c==127)||
                PRIVATE_ARGUMENT.matcher(decoded).find()||(path&&PRIVATE_ROUTE.matcher(decoded).find()))return false;
            if(!ESCAPE.matcher(decoded).find())return true;
            if(layer==3)return false;
            decoded=URLDecoder.decode(LITERAL_PERCENT.matcher(decoded).replaceAll("%25"),StandardCharsets.UTF_8);
        }
    }
    static String sessionUrl(String value){
        if(!isWeb(value)||value.length()>4096)return HOME;
        try{
            URI u=URI.create(value);
            String rawPath=u.getRawPath()==null?"":u.getRawPath();
            if(u.getScheme().length()+3+u.getRawAuthority().length()+rawPath.length()>1200)return HOME;
            String path=u.getPath()==null?"":u.getPath().toLowerCase(Locale.ROOT);
            // Do not retain authentication, authorization or password-reset
            // destinations. Never accept nested/encoded query delimiters in keys.
            if(!retainablePart(path,true))return HOME;
            String host=u.getHost().toLowerCase(Locale.ROOT);
            if(!safeQuery(u.getRawQuery(),host,path))return HOME;
            String fragment=u.getRawFragment();
            if(fragment!=null&&!fragment.isEmpty()){
                // Split literal delimiters before decoding. The admitted
                // path and query remain exactly as originally entered.
                int question=fragment.indexOf('?');
                if(question>=0){
                    String route=URLDecoder.decode(fragment.substring(0,question),StandardCharsets.UTF_8);
                    if(!safeFragmentRoute(route)||!safeQuery(fragment.substring(question+1),"",""))return HOME;
                }else{
                    String anchor=URLDecoder.decode(fragment,StandardCharsets.UTF_8);
                    if(!anchor.matches("[\\p{L}\\p{N}_.:-]{1,160}")&&
                        !safeFragmentRoute(anchor))return HOME;
                }
            }
            return value;
        }catch(IllegalArgumentException invalid){return HOME;}
    }
    private static boolean safeQuery(String query,String host,String path){
        if(query==null||query.isEmpty())return true;
        String[] parts=query.split("&",-1);
        if(parts.length>64)return false;
        for(String part:parts){
            int split=part.indexOf('=');
            if(split<=0||part.indexOf(';')>=0)return false;
            String key=URLDecoder.decode(part.substring(0,split),StandardCharsets.UTF_8).toLowerCase(Locale.ROOT);
            if(!key.matches("[a-z][a-z0-9_]{0,40}")||
                (!NAVIGATION_KEYS.contains(key)&&!publicSearch(host,path,key)))return false;
            String decoded=URLDecoder.decode(part.substring(split+1),StandardCharsets.UTF_8);
            if(decoded.length()>2048||!retainablePart(decoded,false))return false;
        }
        return true;
    }
    // Hash routers use a path rather than a simple HTML anchor. Keep the
    // exact raw fragment after checking the decoded route for credential
    // destinations and nested delimiters. Never strip its route.
    private static boolean safeFragmentRoute(String route){
        if(route.startsWith("!/"))route=route.substring(1);
        if("/".equals(route))return true;
        if(!route.matches("/[\\p{L}\\p{N}_.~/-]{1,512}")||route.contains("//"))return false;
        if(PRIVATE_ROUTE.matcher(route.toLowerCase(Locale.ROOT)).find())return false;
        for(String segment:route.split("/"))
            if(segment.equals(".")||segment.equals(".."))return false;
        return true;
    }
    enum FailureKind { HTTP, CERTIFICATE, DNS, NETWORK, TIMEOUT, OTHER }
    static final class NavigationFailure {
        final String url;
        final FailureKind kind;
        final int status;
        final boolean retryable;
        private NavigationFailure(String url,FailureKind kind,int status,boolean retryable){
            this.url=url;this.kind=kind;this.status=status;this.retryable=retryable;
        }
        String message(){
            switch(kind){
                case HTTP:return "Page returned HTTP "+status;
                case CERTIFICATE:return "Secure connection blocked: certificate verification failed";
                case DNS:return "Browser could not find this site";
                case NETWORK:return "Browser could not connect to this site";
                case TIMEOUT:return "The page took too long to respond";
                default:return "The page could not load";
            }
        }
    }
    static NavigationFailure mainFrameFailure(String attempted,String callback,String method,FailureKind kind,int status){
        if(kind==null||!sameDocument(attempted,callback)||
            (kind==FailureKind.HTTP&&(status<400||status>599)))return null;
        // WebView's SSL callback has no request method, and repeating a form
        // or an unknown request might cause the operation to happen twice.
        return new NavigationFailure(callback,kind,status,"GET".equals(method)&&kind!=FailureKind.CERTIFICATE);
    }
    /** Main-frame response errors can arrive before WebView posts the start
     * notification. The response is staged only until the next exact start
     * or completion, and never survives an explicit new dispatch. */
    static final class NavigationFailures {
        private static final long EARLY_WINDOW_MS=5000;
        private NavigationFailure pending;
        private long receivedAt;
        private boolean started;
        void prepare(){started=false;pending=null;}
        NavigationFailure response(String active,String callback,String method,FailureKind kind,int status,long now){
            NavigationFailure evidence=mainFrameFailure(callback,callback,method,kind,status);
            if(evidence==null)return null;
            if(started&&sameDocument(active,callback))return evidence;
            if(pending==null||!pending.url.equals(evidence.url)||
                pending.kind!=FailureKind.CERTIFICATE||now-receivedAt>EARLY_WINDOW_MS){
                pending=evidence;receivedAt=now;
            }
            return null;
        }
        NavigationFailure start(String url,long now){started=true;return match(url,now,true,true);}
        NavigationFailure commit(String url,long now){return match(url,now,false,started);}
        NavigationFailure finish(String url,long now){started=false;return match(url,now,false,true);}
        private NavigationFailure match(String url,long now,boolean discardMismatch,boolean consume){
            if(pending==null)return null;
            if(now<receivedAt||now-receivedAt>EARLY_WINDOW_MS){pending=null;return null;}
            if(!pending.url.equals(url)){if(discardMismatch)pending=null;return null;}
            NavigationFailure previous=pending;if(consume)pending=null;return previous;
        }
    }
    static String committedSessionUrl(String current,String committed,String failed){
        return sameDocument(committed,current)&&!current.equals(failed)?sessionUrl(current):HOME;
    }
    /** The browser supplies a singleton Referer, not a list. Ignore
     * conflicting spellings, impossible wire fragments and credentials. */
    static String observedHttpReferrer(Map<String,String> headers){
        if(headers==null)return "";
        String referrer=null;
        for(Map.Entry<String,String> entry:headers.entrySet()){
            if(!"Referer".equalsIgnoreCase(entry.getKey()))continue;
            String value=entry.getValue();
            if(value==null||value.isEmpty()||referrer!=null&&!referrer.equals(value))return "";
            referrer=value;
        }
        if(referrer==null||referrer.length()>8192||referrer.indexOf('#')>=0||referrer.indexOf(',')>=0||!isWeb(referrer))return "";
        return referrer;
    }
    private static boolean offersDocumentPath(String referrer){
        URI address=URI.create(referrer);
        String path=address.getRawPath(),query=address.getRawQuery();
        return path!=null&&!path.isEmpty()&&!"/".equals(path)||query!=null&&!query.isEmpty();
    }
    /** Fetch strips fragments from Referer. An origin-only value cannot
     * distinguish a root document from a reduced referrer of another page. */
    static String exactWorkerReferrer(Map<String,String> headers){
        String referrer=observedHttpReferrer(headers);
        return !referrer.isEmpty()&&offersDocumentPath(referrer)?referrer:"";
    }
    /** Only the browser's no-cors hyperlink audit signature can supply a
     * ping type. Ping-To is a destination, never the initiating document.
     * When Ping-From is withheld, reduced, conflicting, or no longer the
     * tab's committed address, the ordinary unknown-type policy remains. */
    static boolean boundHyperlinkAudit(Map<String,String> headers,String tabPage,String committed){
        if(headers==null||committed==null||committed.length()>8192||!committed.equals(tabPage))return false;
        String destination=null,mode=null,content=null,from=null,to=null;
        for(var entry:headers.entrySet()){
            String name=entry.getKey();
            if(name==null)continue;
            String value=entry.getValue();
            if("referer".equalsIgnoreCase(name))return false; // hyperlink auditing suppresses Referer
            if("sec-fetch-dest".equalsIgnoreCase(name)){
                if(destination!=null||!"empty".equals(value))return false;
                destination=value;
            }else if("sec-fetch-mode".equalsIgnoreCase(name)){
                if(mode!=null||!"no-cors".equals(value))return false;
                mode=value;
            }else if("content-type".equalsIgnoreCase(name)){
                if(content!=null||!"text/ping".equals(value))return false;
                content=value;
            }else if("ping-from".equalsIgnoreCase(name)){
                if(from!=null||!committed.equals(value))return false;
                from=value;
            }else if("ping-to".equalsIgnoreCase(name)){
                if(to!=null||value==null||value.length()>8192||value.indexOf(',')>=0||!isWeb(value))return false;
                to=value;
            }
        }
        return destination!=null&&mode!=null&&content!=null&&from!=null&&to!=null&&isWeb(committed);
    }
    static String resourceRulePage(String tabPage,Map<String,String> headers){
        String referrer=observedHttpReferrer(headers);
        // WebView can supply the requesting frame's authority even when
        // the referrer is reduced to an origin. This is sufficient for
        // network domain/party matching, not document-wide exceptions.
        return referrer.isEmpty()?tabPage:referrer;
    }
    static final class WorkerContext<T> {
        private final String wireReferrer;
        private String document;
        private T first;
        private int matches;
        private boolean conflict;
        WorkerContext(String wireReferrer){this.wireReferrer=wireReferrer;}
        boolean include(T source,String committed){
            if(source==null||wireReferrer==null||wireReferrer.isEmpty()||committed==null||committed.length()>8192||
                !wireReferrer.equals(withoutFragment(committed))||!isWeb(committed))return false;
            if(matches++==0){document=committed;first=source;}
            // Hash routes can carry different path-specific exceptions. If
            // several live tabs collapse to the same wire URL, never choose
            // between different routes and never charge an arbitrary tab.
            else if(!document.equals(committed))conflict=true;
            return true;
        }
        String document(){return conflict?null:document;}
        T uniqueSource(){return !conflict&&matches==1?first:null;}
    }
    /** Raw, ephemeral owner input. Null is intentionally distinct from an
     * explicitly edited empty field (which opens Browser Home). This value
     * is not a navigation receipt and must never be serialized. */
    static final class AddressDraft {
        private String typed;
        private int anchor=-1,extent=-1;
        String typed(){return typed;}
        String display(String observed){return typed!=null?typed:isWeb(observed)?observed:"";}
        void edit(String value){typed=value;}
        void selection(int start,int end){
            if(typed!=null){anchor=start;extent=end;}
        }
        int start(){return bounded(anchor);}
        int end(){return bounded(extent);}
        private int bounded(int boundary){return typed==null?0:boundary<0?typed.length():Math.min(boundary,typed.length());}
        void clear(){typed=null;anchor=-1;extent=-1;}
    }
    /** Represent the real committed web address, without passively exposing
     * paths or arguments classified as sensitive/unrestorable. Do not decode,
     * normalize, or reconstruct the raw search and hash-route delimiters. */
    static String compactAddress(String raw,boolean committed){
        if(!isWeb(raw))return "";
        URI uri=URI.create(raw);
        String authority=uri.getRawAuthority();
        if(!committed||!raw.equals(sessionUrl(raw)))return authority;
        String path=uri.getRawPath(),query=uri.getRawQuery(),fragment=uri.getRawFragment();
        return authority+(path==null||"/".equals(path)&&query==null&&fragment==null?"":path)+
            (query==null?"":"?"+query)+(fragment==null?"":"#"+fragment);
    }
    /** A title callback has no destination of its own. Retain it only
     * against the exact WebView URL at which its live text was confirmed. */
    static final class DocumentTitle {
        private String url,text;
        void clear(){url=null;text=null;}
        boolean observe(String current,String announced,String live){
            if(!isWeb(current)||!Objects.equals(announced,live))return false;
            url=current;
            text=live==null||live.isBlank()?null:live;
            return true;
        }
        String forPage(String committed,String fallback){
            return text!=null&&url.equals(committed)?text:fallback;
        }
    }
    /** Local Bookmarks/History filter. Decoding is for comparison only:
     * navigation, editing and removal always receive the exact saved URL. */
    static final class SavedPageFilter {
        private final String term;
        SavedPageFilter(String input){term=fold(input==null?"":input.strip());}
        boolean empty(){return term.isEmpty();}
        private static String fold(String value){
            return Normalizer.normalize(value,Normalizer.Form.NFC).toLowerCase(Locale.ROOT);
        }
        private boolean matches(String value){return value!=null&&fold(value).contains(term);}
        private boolean matchesQuery(String raw){
            return raw!=null&&matches(URLDecoder.decode(raw,StandardCharsets.UTF_8));
        }
        String matchingUrl(String raw,String title){
            String url=sessionUrl(raw);
            if(HOME.equals(url)||empty()||matches(title)||matches(url))return url;
            URI page=URI.create(url);
            // Do not turn a literal plus on a path into whitespace. Query
            // values do use form semantics, including hash-router queries.
            if(matches(page.getPath())||matches(page.getFragment())||matchesQuery(page.getRawQuery()))return url;
            String route=page.getRawFragment();
            int query=route==null?-1:route.indexOf('?');
            return query>=0&&matchesQuery(route.substring(query+1))?url:HOME;
        }
    }
    // A legacy session has no recovery record. Once present the parallel
    // list must align with the whole regular-tab snapshot; only an explicit
    // normal marker in the originating format can resume automatically.
    static boolean bundleRecovery(boolean recorded,int tabCount,List<?> flags,int index){
        return recorded&&(flags==null||flags.size()!=tabCount||index<0||index>=tabCount||
            !Integer.valueOf(0).equals(flags.get(index)));
    }
    static boolean diskRecovery(boolean recorded,int tabCount,int flagCount,Object flag){
        return recorded&&(tabCount!=flagCount||!Boolean.FALSE.equals(flag));
    }
    static boolean allowPopup(boolean gesture,boolean foreground,boolean hasRoom){
        return gesture&&foreground&&hasRoom;
    }
    /** A click anywhere is not consent to an unrelated new window. With
     * shielding active admit only a native hit-tested web link or an exact
     * site exception for deliberately initiated scripted windows. */
    static boolean allowPopupIntent(boolean gesture,boolean foreground,boolean hasRoom,
            boolean shieldActive,boolean scriptedSiteAllowed,String clickedLink){
        return allowPopup(gesture,foreground,hasRoom)&&
            (!shieldActive||scriptedSiteAllowed||isWeb(clickedLink));
    }
    static boolean samePopupDestination(String link,String target){
        if(!isWeb(link)||!isWeb(target))return false;
        try{
            java.net.URI a=java.net.URI.create(link).normalize(),b=java.net.URI.create(target).normalize();
            String ap=a.getRawPath(),bp=b.getRawPath();
            if(ap==null||ap.isEmpty())ap="/";if(bp==null||bp.isEmpty())bp="/";
            int aport=a.getPort()<0?("https".equalsIgnoreCase(a.getScheme())?443:80):a.getPort();
            int bport=b.getPort()<0?("https".equalsIgnoreCase(b.getScheme())?443:80):b.getPort();
            return a.getScheme().equalsIgnoreCase(b.getScheme())&&a.getHost().equalsIgnoreCase(b.getHost())&&
                aport==bport&&ap.equals(bp)&&java.util.Objects.equals(a.getRawQuery(),b.getRawQuery());
        }catch(RuntimeException invalid){return false;}
    }
    /** A permission prompt approves one exact displayed route in one
     * navigation generation, not all pages served by that origin. */
    static boolean samePermissionDocument(String reviewed,String visible,long reviewedEpoch,long visibleEpoch){
        return reviewedEpoch==visibleEpoch&&sameDocument(reviewed,visible);
    }
    static boolean permissionResultAllows(String[] expected,String[] received,int[] results,
            int grantCode,int denyCode,boolean anySuffices){
        if(expected==null||received==null||results==null||expected.length==0||
            expected.length!=received.length||received.length!=results.length)return false;
        java.util.HashSet<String> remaining=new java.util.HashSet<>(java.util.Arrays.asList(expected));
        if(remaining.size()!=expected.length||remaining.contains(null))return false;
        boolean any=false;
        for(int i=0;i<received.length;i++){
            if(!remaining.remove(received[i]))return false;
            if(results[i]==grantCode)any=true;
            else if(results[i]!=denyCode||!anySuffices)return false;
        }
        return remaining.isEmpty()&&any;
    }
    static boolean sameHttpsOrigin(String requested,String visible){
        return sameWebOrigin(requested,visible)&&"https".equalsIgnoreCase(URI.create(requested).getScheme());
    }
    private static boolean sameWebOrigin(String requested,String visible){
        if(!isWeb(requested)||!isWeb(visible))return false;
        URI a=URI.create(requested),b=URI.create(visible);
        if(!a.getScheme().equalsIgnoreCase(b.getScheme())||!a.getHost().equalsIgnoreCase(b.getHost()))return false;
        int defaultPort="https".equalsIgnoreCase(a.getScheme())?443:80;
        return (a.getPort()==-1?defaultPort:a.getPort())==(b.getPort()==-1?defaultPort:b.getPort());
    }
    /** WebView does not pair fragment/history edits with onPageStarted. A
     * change still needs the exact current top-level URL AND history item;
     * neither a stale callback nor a new origin is evidence of a commit. */
    static boolean confirmsHistoryNavigation(String previous,String callback,String current,String history,String failed,boolean reload){
        return !reload&&sameWebOrigin(previous,callback)&&callback.equals(current)&&callback.equals(history)&&!callback.equals(failed);
    }
    static boolean fragmentOnlyNavigation(String previous,String requested){
        if(!isWeb(previous)||!isWeb(requested)||previous.equals(requested))return false;
        return withoutFragment(previous).equals(withoutFragment(requested));
    }
    private static String withoutFragment(String url){
        int hash=url.indexOf('#');return hash<0?url:url.substring(0,hash);
    }
    static boolean sameDocument(String committed,String current){
        return isWeb(committed)&&isWeb(current)&&committed.equals(current);
    }
    /** One native-created child may present one initial web destination.
     * UI-thread only, never persisted. A provisional about:blank can precede
     * it. Explicit owner navigation, reload, another opener generation,
     * a prior web start or a redirect cannot reuse this launch. */
    static final class PopupStart {
        private final String originPage;
        private final long openerEpoch;
        private long childEpoch;
        private boolean pending=true, blankStarted;
        private PopupStart(String page,long opener,long child){
            originPage=page;openerEpoch=opener;childEpoch=child;
        }
        static PopupStart from(String committed,String visible,long opener,long child){
            return sameDocument(committed,visible)&&committed.length()<=8192?
                new PopupStart(committed,opener,child):null;
        }
        boolean pending(){return pending;}
        boolean started(String url,long before){
            if(pending&&!blankStarted&&childEpoch==before&&HOME.equals(url)){
                blankStarted=true;childEpoch++;return true;
            }
            pending=false;return false;
        }
        String take(String target,boolean redirect,String committed,String visible,long opener,long child){
            if(!pending||openerEpoch!=opener||childEpoch!=child||!originPage.equals(committed)||
                !originPage.equals(visible)){
                pending=false;return null;
            }
            if(HOME.equals(target)&&!redirect)return null;
            pending=false;
            return !redirect&&isWeb(target)?originPage:null;
        }
    }
}
