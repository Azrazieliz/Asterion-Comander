package com.asterion.control;

import java.net.URI;
import java.util.*;

/**
 * Bounded network-rule subset for BrowserProtection's existing subscriptions.
 * Does not execute subscription code or unrestricted regular expressions.
 * A scoped regular subset uses a bounded linear-space NFA. Rules whose
 * required context WebView cannot establish are not treated as host blocks.
 */
final class BrowserNetworkRules {
    private static final int MAX_RULES=120000, MAX_PATTERN=256, MAX_URL=8192, GRAM=5, MIN_GRAM=3;
    static final int GENERIC_HIDE=1,SPECIFIC_HIDE=2;
    private static final int GENERIC_BLOCK=4, MAX_TARGET_INDEX_ENTRIES=MAX_RULES;
    private static final Set<String> TYPES=Set.of("script","image","stylesheet","font","media","subdocument","xmlhttprequest","document","object","ping","websocket","other","popup");
    private static final java.util.regex.Pattern QUALITY=java.util.regex.Pattern.compile(
        "0(?:\\.[0-9]{0,3})?|1(?:\\.0{0,3})?");
    // Curated lists use ||canonical.host*/literal/path to find a resource in
    // subdirectories of shared CDNs. Accept only a mandatory literal path
    // (and optionally literal query text); never widen this to wildcard hosts.
    private static final java.util.regex.Pattern NESTED_PATH=java.util.regex.Pattern.compile(
        "\\*/[A-Za-z0-9][A-Za-z0-9._/-]{2,}(?:\\?[A-Za-z0-9%._=&/-]*)?\\|?");
    private BrowserNetworkRules(){}

    private static String lower(String s){return s.toLowerCase(Locale.ROOT);}
    private static String scopeHost(String raw){
        // Keep host scopes literal. Do not turn malformed scopes, wildcard
        // domains, entity scopes, or regular expressions into broad rules.
        if(!raw.contains(".")||raw.indexOf(':')>=0||raw.endsWith("."))return null;
        return BrowserSiteBoundary.canonicalHost(raw);
    }
    private static boolean under(String h,String d){return h.equals(d)||h.endsWith("."+d);}
    private static boolean withinScope(String host,Set<String> include,Set<String> exclude){
        // An explicit exclusion is protective; exact labels are required
        // rather than string suffixes such as notexample.test.
        for(String d:exclude)if(under(host,d))return false;
        if(include.isEmpty())return true;
        for(String d:include)if(under(host,d))return true;
        return false;
    }
    private static boolean readScope(String option,Set<String> include,Set<String> exclude){
        String[] domains=option.substring(option.indexOf('=')+1).split("\\|",-1);
        if(domains.length>64)return false;
        for(String d:domains){
            boolean excluded=d.startsWith("~");
            String host=scopeHost(excluded?d.substring(1):d);
            if(host==null)return false;
            (excluded?exclude:include).add(host);
        }
        return true;
    }
    private static final class Address {
        final String raw,folded,host,tail;
        Address(String value){
            URI u=URI.create(value);
            if(value.length()>MAX_URL||u.getHost()==null||u.getRawUserInfo()!=null||
               !("http".equalsIgnoreCase(u.getScheme())||"https".equalsIgnoreCase(u.getScheme())))
                throw new IllegalArgumentException("Invalid web address");
            // Fragments are not sent to the origin. A local anchor change
            // must not lose an exact document exception or start matching an
            // unanchored network rule whose needle appears only after '#'.
            String fragment=u.getRawFragment();
            raw=fragment==null?value:value.substring(0,value.length()-fragment.length()-1);
            folded=lower(raw);host=BrowserSiteBoundary.canonicalHost(u.getHost());
            if(host==null)throw new IllegalArgumentException("Invalid web hostname");
            String path=u.getRawPath();
            tail=(u.getPort()<0?"":":"+u.getPort())+(path==null?"":path)+
                (u.getRawQuery()==null?"":"?"+u.getRawQuery());
        }
    }
    /** Use explicit destination metadata, or a single unambiguous Accept category.
     * Never infer a script, XHR or beacon from a filename or generic MIME header. */
    static String requestType(Map<String,String> headers){
        if(headers==null)return "";
        String dest=null,mode=null,accept=null;
        boolean acceptValid=true;
        for(Map.Entry<String,String> e:headers.entrySet()){
            String name=e.getKey(),value=e.getValue();
            if(name==null)continue;
            boolean accepts="accept".equalsIgnoreCase(name);
            if(!accepts&&!"sec-fetch-dest".equalsIgnoreCase(name)&&!"sec-fetch-mode".equalsIgnoreCase(name))continue;
            if(value==null||value.length()>(accepts?4096:64)||value.isBlank()){
                if(!accepts)return "";
                acceptValid=false;continue;
            }
            value=lower(value.trim());
            // HTTP field names are case-insensitive. A Map can still contain
            // two spellings; never make a security/content decision depend on
            // which spelling happens to iterate last.
            if("sec-fetch-dest".equalsIgnoreCase(name)){
                if(dest!=null&&!dest.equals(value))return "";
                dest=value;
            }else if("sec-fetch-mode".equalsIgnoreCase(name)){
                if(mode!=null&&!mode.equals(value))return "";
                mode=value;
            }else{
                if(accept!=null&&!accept.equals(value))acceptValid=false;
                accept=value;
            }
        }
        if(dest==null)return !acceptValid||"navigate".equals(mode)?"":acceptType(accept);
        switch(dest){
            case "script":case "worker":case "sharedworker":case "serviceworker":return "script";
            case "image":return "image";
            case "style":return "stylesheet";
            case "font":return "font";
            case "audio":case "video":case "track":return "media";
            case "iframe":case "frame":return "subdocument";
            case "document":return "document";
            case "object":case "embed":return "object";
            // Fetch/XHR request metadata. An absent destination is not the
            // literal "empty" destination. No-cors empty also covers beacons
            // and ping requests; do not guess a type there.
            case "empty":return "cors".equals(mode)||"same-origin".equals(mode)?"xmlhttprequest":"";
            default:return "";
        }
    }
    private static String acceptType(String accept){
        if(accept==null||accept.length()>4096)return "";
        String found="";
        for(String entry:accept.split(",",-1)){
            String[] fields=entry.split(";",-1);
            String mime=fields[0].trim();
            boolean hasQuality=false,excluded=false;
            for(int i=1;i<fields.length;i++){
                String[] param=fields[i].trim().split("=",2);
                if(!"q".equals(param[0].trim()))continue;
                if(hasQuality||param.length!=2)return "";
                String q=param[1].trim();
                // Reject malformed weights. Keep multiple non-zero types
                // ambiguous regardless of which one is preferred.
                if(!QUALITY.matcher(q).matches())return "";
                hasQuality=true;
                excluded=q.charAt(0)=='0'&&q.substring(1).chars().noneMatch(c->c>='1'&&c<='9');
            }
            if(excluded||mime.equals("*/*"))continue;
            String candidate=mime.startsWith("image/")?"image":
                mime.equals("text/css")?"stylesheet":
                Set.of("application/javascript","text/javascript","application/ecmascript","text/ecmascript","application/x-javascript").contains(mime)?"script":
                mime.startsWith("font/")||mime.equals("application/font-woff")?"font":
                mime.startsWith("audio/")||mime.startsWith("video/")?"media":"";
            // Mixed HTML/image or generic application requests are ambiguous.
            if(candidate.isEmpty()||(!found.isEmpty()&&!found.equals(candidate)))return "";
            found=candidate;
        }
        return found;
    }
    private static final class Rule {
        String domain="",pattern="",gram="",primaryHost="",nestedNeedle=null;
        boolean exception,caseSensitive,start,end,important;
        LinearRegex regex;
        int documentPolicy=0;
        int party=0; // 0 any, 1 third-party, -1 first-party
        final Set<String> include=new HashSet<>(),exclude=new HashSet<>(),
            targets=new HashSet<>(),excludedTargets=new HashSet<>(),
            types=new HashSet<>(),excludedTypes=new HashSet<>();
        boolean applies(Address a,Address page,String type,boolean navigation,BrowserSiteBoundary.Party relationship){
            if(navigation){
                // Automatic main-frame redirect protection is deliberately
                // narrower than resource interception. Do not treat arbitrary
                // path/asset filters as document-navigation policy.
                if(!exception){
                    if(relationship!=BrowserSiteBoundary.Party.THIRD)return false;
                    boolean explicitDocument=types.size()==1&&types.contains("document")&&
                        !excludedTypes.contains("document");
                    boolean hostOnly=!domain.isEmpty()&&"^".equals(pattern)&&
                        types.isEmpty()&&excludedTypes.isEmpty()&&party!=-1;
                    if(!explicitDocument&&!hostOnly)return false;
                }
            }
            if(!domain.isEmpty()&&!under(a.host,domain))return false;
            if(!withinScope(a.host,targets,excludedTargets))return false;
            if(page==null){
                // Only an explicitly armed popup can have no observed frame
                // origin here. A missing Referer is not the top document.
                // Keep plausible scoped exceptions; do not infer a scope
                // or party to apply a normal (or important) blocking rule.
                if(!exception&&(party!=0||!include.isEmpty()||!exclude.isEmpty()))return false;
            }else{
                if(!withinScope(page.host,include,exclude))return false;
                if(party!=0&&relationship!=(party==1?BrowserSiteBoundary.Party.THIRD:BrowserSiteBoundary.Party.FIRST))return false;
            }
            if((!types.isEmpty()||!excludedTypes.isEmpty())&&type.isEmpty())return false;
            if(!types.isEmpty()&&!types.contains(type)||excludedTypes.contains(type))return false;
            String value=domain.isEmpty()?a.raw:a.tail;
            if(!caseSensitive)value=domain.isEmpty()?a.folded:lower(value);
            if(regex!=null)return regex.matches(value);
            if(nestedNeedle!=null){
                // The leading star can step over the port and path segments
                // of the admitted authority, but never find a nested URL in
                // the query or a fragment. Keep a literal question mark in
                // the filter significant; preserve any explicit end anchor.
                int at=end?value.length()-nestedNeedle.length():value.indexOf(nestedNeedle);
                if(at<0||(end&&!value.startsWith(nestedNeedle,at)))return false;
                int query=value.indexOf('?');
                return query<0||at<query;
            }
            return glob(value,pattern,start||!domain.isEmpty(),end);
        }
    }

    /** Linear-space wildcard NFA: '*' matches any sequence and '^' matches
     * an ABP separator (or end of URL). No regex backtracking on network data. */
    private static boolean glob(String value,String pattern,boolean start,boolean end){
        if(pattern.isEmpty()||pattern.equals("*"))return true;
        if(pattern.indexOf('*')<0&&pattern.indexOf('^')<0){
            if(start&&end)return value.equals(pattern);
            if(start)return value.startsWith(pattern);
            if(end)return value.endsWith(pattern);
            return value.contains(pattern);
        }
        int m=pattern.length();
        boolean[] state=new boolean[m+1],next=new boolean[m+1];
        state[0]=true;
        for(int i=0;i<=value.length();i++){
            if(!start)state[0]=true;
            for(int j=0;j<m;j++)if(state[j]&&(pattern.charAt(j)=='*'||
                (i==value.length()&&pattern.charAt(j)=='^')))state[j+1]=true;
            if(state[m]&&(!end||i==value.length()))return true;
            if(i==value.length())break;
            Arrays.fill(next,false);
            char c=value.charAt(i);
            for(int j=0;j<m;j++)if(state[j]){
                char p=pattern.charAt(j);
                if(p=='*')next[j]=true;
                else if(p=='^'?separator(c):p==c)next[j+1]=true;
            }
            boolean[] swap=state;state=next;next=swap;
        }
        return false;
    }
    private static boolean separator(char c){
        return !((c>='a'&&c<='z')||(c>='A'&&c<='Z')||
            (c>='0'&&c<='9')||c=='_'||c=='-'||c=='.'||c=='%');
    }
    private static String gram(String pattern){
        String best="";
        for(String literal:pattern.split("[*^]",-1))
            if(literal.length()>best.length())best=literal;
        return best.length()<MIN_GRAM?"":lower(best.substring(Math.max(0,best.length()-GRAM)));
    }
    /** Restricted concatenation-only regular language. No Java Pattern,
     * groups, alternatives, backreferences, lookarounds or counted repeats.
     * Each admitted expression has a mandatory literal index and an explicit
     * source/destination domain. Quantifiers are handled by a linear NFA. */
    private static final class LinearRegex {
        private record Atom(Character literal,BitSet members,boolean negated,boolean any,char repeat){
            boolean accepts(char c){
                if(any)return c!='\n'&&c!='\r'&&c!='\u2028'&&c!='\u2029';
                if(literal!=null)return c==literal;
                return members!=null&&(members.get(c)!=negated);
            }
            boolean optional(){return repeat=='*'||repeat=='?';}
            boolean loop(){return repeat=='*'||repeat=='+';}
        }
        final List<Atom> atoms;
        final boolean start,end;
        final String mandatory;
        LinearRegex(List<Atom> atoms,boolean start,boolean end,String mandatory){
            this.atoms=List.copyOf(atoms);this.start=start;this.end=end;this.mandatory=mandatory;
        }
        private static boolean escapeLiteral(char c){return "\\/.?*+^$[](){}|:-".indexOf(c)>=0;}
        private static char fold(char c,boolean sensitive){return sensitive?c:Character.toLowerCase(c);}
        static LinearRegex compile(String raw,boolean sensitive){
            if(raw.isEmpty()||raw.length()>MAX_PATTERN||raw.chars().anyMatch(c->c<33||c>126))return null;
            boolean start=raw.startsWith("^"),end=false;
            int at=start?1:0,limit=raw.length();
            if(raw.charAt(limit-1)=='$'){
                int slashes=0;for(int i=limit-2;i>=0&&raw.charAt(i)=='\\';i--)slashes++;
                if((slashes&1)==0){end=true;limit--;}
            }
            List<Atom> atoms=new ArrayList<>();StringBuilder run=new StringBuilder();String longest="";
            while(at<limit){
                char c=raw.charAt(at++);Character literal=null;BitSet members=null;boolean negated=false,any=false;
                if(c=='\\'){
                    if(at==limit)return null;char e=raw.charAt(at++);
                    if(e=='d'){members=new BitSet(128);members.set('0','9'+1);}
                    else if(escapeLiteral(e))literal=fold(e,sensitive);else return null;
                }else if(c=='.')any=true;
                else if(c=='['){
                    members=new BitSet(128);if(at<limit&&raw.charAt(at)=='^'){negated=true;at++;}
                    boolean closed=false,seen=false;
                    while(at<limit){
                        char first=raw.charAt(at++);
                        if(first==']'){closed=true;break;}
                        if(first=='\\'){
                            if(at>=limit)return null;char e=raw.charAt(at++);
                            if(e=='d'){members.set('0','9'+1);seen=true;continue;}
                            if(!escapeLiteral(e))return null;first=e;
                        }else if(first=='['||first=='-')return null;
                        char last=first;
                        if(at+1<limit&&raw.charAt(at)=='-'&&raw.charAt(at+1)!=']'){
                            at++;last=raw.charAt(at++);
                            if(last=='\\'||last=='['||last=='-'||last<first)return null;
                        }
                        for(int value=first;value<=last;value++)members.set(fold((char)value,sensitive));
                        seen=true;
                    }
                    if(!closed||!seen)return null;
                }else{
                    if("^$*+?(){}|]".indexOf(c)>=0)return null;
                    literal=fold(c,sensitive);
                }
                char repeat=0;
                if(at<limit&&"*+?".indexOf(raw.charAt(at))>=0)repeat=raw.charAt(at++);
                atoms.add(new Atom(literal,members,negated,any,repeat));
                if(literal!=null&&repeat==0){run.append(literal);if(run.length()>longest.length())longest=run.toString();}
                else run.setLength(0);
            }
            return atoms.isEmpty()||longest.length()<MIN_GRAM?null:new LinearRegex(atoms,start,end,longest);
        }
        String gram(){String folded=lower(mandatory);return folded.substring(Math.max(0,folded.length()-GRAM));}
        boolean matches(String value){
            if(value.length()>MAX_URL||!value.contains(mandatory))return false;
            int n=atoms.size();boolean[] state=new boolean[n+1],next=new boolean[n+1];
            state[0]=true;
            for(int i=0;i<=value.length();i++){
                if(!start)state[0]=true;
                for(int j=0;j<n;j++)if(state[j]&&atoms.get(j).optional())state[j+1]=true;
                if(state[n]&&(!end||i==value.length()))return true;
                if(i==value.length())break;
                Arrays.fill(next,false);char c=value.charAt(i);
                for(int j=0;j<n;j++)if(state[j]&&atoms.get(j).accepts(c)){
                    next[j+1]=true;if(atoms.get(j).loop())next[j]=true;
                }
                boolean[] swap=state;state=next;next=swap;
            }
            return false;
        }
    }
    /** Regex closing delimiter precedes the ABP option suffix. In particular
     * a dollar end anchor inside /...$/ is not an option separator. */
    private static int regexClosing(String text){
        int start=text.startsWith("@@")?2:0;
        if(start>=text.length()||text.charAt(start)!='/')return -1;
        for(int i=text.length()-1;i>start;i--){
            if(text.charAt(i)!='/'||(i+1<text.length()&&text.charAt(i+1)!='$'))continue;
            int escaped=0;for(int j=i-1;j>start&&text.charAt(j)=='\\';j--)escaped++;
            if((escaped&1)==0)return i;
        }
        return -1;
    }
    private static int optionIndex(String text){
        int closing=regexClosing(text);
        return closing>=0?(closing+1<text.length()?closing+1:-1):text.indexOf('$');
    }
    private static Rule parse(String raw){
        if(raw==null)return null;
        String s=raw.trim();
        if(s.isEmpty()||s.length()>1000||s.startsWith("!")||s.startsWith("[")||
            s.startsWith("#")||s.contains("##")||s.contains("#@#")||
            s.contains("#?#")||s.contains("#$#"))return null;
        Rule r=new Rule();
        if(s.startsWith("@@")){r.exception=true;s=s.substring(2);}
        int closing=regexClosing(s),dollar=optionIndex(s);
        if(dollar>=0){
            String options=s.substring(dollar+1);s=s.substring(0,dollar);
            if(options.isEmpty())return null;
            boolean sourceScope=false,targetScope=false;
            for(String option:options.split(",",-1)){
                String opt=lower(option);
                if("3p".equals(opt))opt="third-party";
                else if("~3p".equals(opt)||"1p".equals(opt))opt="~third-party";
                else if("~1p".equals(opt))opt="third-party";
                if("third-party".equals(opt)||"~third-party".equals(opt)){
                    int n=opt.startsWith("~")?-1:1;
                    if(r.party!=0&&r.party!=n)return null;
                    r.party=n;
                }else if("match-case".equals(opt))r.caseSensitive=true;
                else if("important".equals(opt)){if(r.exception)return null;r.important=true;}
                else if("elemhide".equals(opt)||"generichide".equals(opt)||"specifichide".equals(opt)||
                        "genericblock".equals(opt)){
                    if(!r.exception)return null;
                    r.documentPolicy|="elemhide".equals(opt)?GENERIC_HIDE|SPECIFIC_HIDE:
                        "generichide".equals(opt)?GENERIC_HIDE:"specifichide".equals(opt)?SPECIFIC_HIDE:GENERIC_BLOCK;
                }
                else if(opt.startsWith("domain=")||opt.startsWith("from=")){
                    if(sourceScope||!readScope(option,r.include,r.exclude))return null;
                    sourceScope=true;
                }else if(opt.startsWith("to=")){
                    if(targetScope||!readScope(option,r.targets,r.excludedTargets))return null;
                    targetScope=true;
                }else{
                    boolean excluded=opt.startsWith("~");
                    String type=excluded?opt.substring(1):opt;
                    if(type.equals("xhr"))type="xmlhttprequest";
                    else if(type.equals("css"))type="stylesheet";
                    else if(type.equals("frame"))type="subdocument";
                    if(!TYPES.contains(type))return null;
                    (excluded?r.excludedTypes:r.types).add(type);
                }
            }
        }
        if(r.documentPolicy!=0&&(!r.types.isEmpty()||!r.excludedTypes.isEmpty()))return null;
        if(closing>=0){
            // Preserve explicit scope and mandatory indexing. An unscoped
            // subscription regex remains unsupported, not a broad deny rule.
            if(r.include.isEmpty()&&r.targets.isEmpty()||closing!=s.length()-1)return null;
            String body=s.substring(1,closing);
            r.regex=LinearRegex.compile(body,r.caseSensitive);
            if(r.regex==null)return null;
            r.pattern=r.caseSensitive?body:lower(body);r.gram=r.regex.gram();
            return r;
        }
        if(s.startsWith("||")){
            s=s.substring(2);int at=0;
            while(at<s.length()){
                char c=s.charAt(at);
                if((c>='A'&&c<='Z')||(c>='a'&&c<='z')||(c>='0'&&c<='9')||c=='.'||c=='-')at++;
                else break;
            }
            r.domain=scopeHost(s.substring(0,at));
            if(r.domain==null)return null;
            r.primaryHost=r.domain;
            s=s.substring(at);
            // Do not mistake a partial domain glob for a whole hostname.
            if(!s.isEmpty()&&s.charAt(0)!='^'&&s.charAt(0)!='/'&&s.charAt(0)!=':'&&s.charAt(0)!='|'&&
                !NESTED_PATH.matcher(s).matches())return null;
            if(s.isEmpty())s="^";
            r.start=true;
        }else if(s.startsWith("|")){r.start=true;s=s.substring(1);}
        if(s.endsWith("|")){r.end=true;s=s.substring(0,s.length()-1);}
        if(s.isEmpty()||s.length()>MAX_PATTERN||s.indexOf('|')>=0||s.indexOf('\\')>=0||
            (r.domain.isEmpty()&&s.startsWith("/")&&s.endsWith("/"))||
            s.chars().anyMatch(c->c<33||c>126))return null;
        r.pattern=r.caseSensitive?s:lower(s);
        if(!r.domain.isEmpty()&&s.startsWith("*/"))r.nestedNeedle=r.pattern.substring(1);
        if(r.domain.isEmpty()){
            r.gram=gram(s);
            if(r.gram.isEmpty()){
                // A wildcard restricted to positive destination suffixes
                // has an exact host index even without a lexical needle.
                if(!"*".equals(s)||r.targets.isEmpty()||r.start||r.end)return null;
                r.primaryHost=Collections.min(r.targets);
            }
        }
        return r;
    }
    static final class Builder {
        private final Map<String,List<Rule>> byHost=new HashMap<>(),byGram=new HashMap<>();
        private final Set<String> seen=new HashSet<>(),disabled=new HashSet<>();
        // Most entries are bare host rules. Store them once, not as six
        // empty scope sets, a wildcard object and a per-host list each.
        private final Set<String> allHosts=new HashSet<>(),thirdHosts=new HashSet<>();
        private final Set<String> badAll=new HashSet<>(),badThird=new HashSet<>();
        private final ArrayList<String> supplemental=new ArrayList<>();
        private static final int MAX_SUPPLEMENTAL=200000;
        int supplementalCount(){return supplemental.size();}
        void acceptSupplemental(String line)throws java.io.IOException{
            if(line.isEmpty()||line.startsWith("!")||line.equals("[Adblock Plus]"))return;
            if(!line.startsWith("||")||!line.endsWith("^")||line.length()>257)
                throw new java.io.IOException("Unexpected supplemental domain rule");
            String raw=line.substring(2,line.length()-1);
            if(!raw.equals(scopeHost(raw)))throw new java.io.IOException("Invalid supplemental domain");
            if(supplemental.size()>=MAX_SUPPLEMENTAL)
                throw new java.io.IOException("Supplemental domain capacity exceeded");
            supplemental.add(raw);
        }
        private int count=0,targetIndexEntries=0;
        private boolean overflow;
        boolean overflowed(){return overflow;}
        private final BrowserSiteBoundary sites;
        Builder(){this(BrowserSiteBoundary.unavailable());}
        Builder(BrowserSiteBoundary sites){this.sites=Objects.requireNonNull(sites);}
        private static String identity(Rule r){
            return r.domain+"|"+r.pattern+"|"+(r.regex!=null)+"|"+r.exception+"|"+r.caseSensitive+"|"+r.start+"|"+r.end+"|"+r.important+"|"+r.party+"|"+r.documentPolicy+
                "|"+new TreeSet<>(r.include)+"|"+new TreeSet<>(r.exclude)+"|"+new TreeSet<>(r.targets)+"|"+
                new TreeSet<>(r.excludedTargets)+"|"+new TreeSet<>(r.types)+"|"+new TreeSet<>(r.excludedTypes);
        }
        private static String removeBadfilter(String line){
            int dollar=optionIndex(line);if(dollar<0)return null;
            List<String> options=new ArrayList<>(Arrays.asList(line.substring(dollar+1).split(",",-1)));
            if(!options.remove("badfilter")||options.contains("badfilter"))return null;
            return line.substring(0,dollar)+(options.isEmpty()?"":"$"+String.join(",",options));
        }
        boolean accept(String line){
            if(line==null)return false;
            String cleaned=removeBadfilter(line.trim());
            if(cleaned!=null){
                Rule target=parse(cleaned);
                if(target!=null&&disabled.size()<MAX_RULES){
                    disabled.add(identity(target));
                    // Use the parsed form so aliases, a missing ^ and reordered
                    // options disable exactly their own semantic identity.
                    if(!target.domain.isEmpty()&&target.pattern.equals("^")&&target.start&&!target.end&&
                        !target.exception&&!target.caseSensitive&&!target.important&&target.documentPolicy==0&&
                        target.include.isEmpty()&&target.exclude.isEmpty()&&target.types.isEmpty()&&
                        target.excludedTypes.isEmpty()&&target.targets.isEmpty()&&target.excludedTargets.isEmpty()){
                        if(target.party==0)badAll.add(target.domain);
                        if(target.party==1)badThird.add(target.domain);
                    }
                }
                return false;
            }
            if(count>=MAX_RULES){overflow=true;return false;}
            if(seen.contains(line))return false;
            // Exact canonical spellings only. Anything with options, scopes,
            // exceptions, unusual encodings, aliases or globs stays on the
            // general matching path. This preserves existing duplicate counts.
            if(line.startsWith("||")&&line.length()<=1000){
                boolean third=line.endsWith("^$third-party");
                int end=line.length()-(third?"^$third-party".length():1);
                if(end>2&&(third||line.endsWith("^"))){
                    String raw=line.substring(2,end);
                    if(raw.equals(scopeHost(raw))){
                        if(!(third?thirdHosts:allHosts).add(raw))return false;
                        count++;return true;
                    }
                }
            }
            Rule r=parse(line);
            if(r==null)return false;
            if(r.domain.isEmpty()&&r.gram.isEmpty()){
                // Bound host-index amplification separately from rule count;
                // do not admit a partially indexed multi-host rule.
                if(r.targets.size()>MAX_TARGET_INDEX_ENTRIES-targetIndexEntries){overflow=true;return false;}
                targetIndexEntries+=r.targets.size();
            }
            seen.add(line);
            if(!r.domain.isEmpty()){
                byHost.computeIfAbsent(r.domain,k->new ArrayList<>()).add(r);
            }else if(!r.gram.isEmpty()){
                byGram.computeIfAbsent(r.gram,k->new ArrayList<>()).add(r);
            }else{
                for(String host:r.targets)byHost.computeIfAbsent(host,k->new ArrayList<>()).add(r);
            }
            count++;return true;
        }
        Book build(){
            // Pack the additional feed before building general rule maps:
            // a refresh retains the previous book while validating the next.
            // Avoid two large supplemental HashSets plus temporary copies.
            supplemental.sort(String::compareTo);
            String previous=null;
            int extraCount=0,bytes=0;
            for(String domain:supplemental){
                if(domain.equals(previous))throw new IllegalArgumentException("Duplicate supplemental domain");
                previous=domain;
                if(allHosts.contains(domain)||thirdHosts.contains(domain)||badAll.contains(domain)||badThird.contains(domain))continue;
                extraCount++;bytes+=domain.length();
            }
            byte[] flat=new byte[bytes];int[] offsets=new int[extraCount+1];
            int pos=0,domainEntry=0;
            for(String domain:supplemental){
                if(allHosts.contains(domain)||thirdHosts.contains(domain)||badAll.contains(domain)||badThird.contains(domain))continue;
                offsets[domainEntry++]=pos;
                for(int n=0;n<domain.length();n++)flat[pos++]=(byte)domain.charAt(n);
            }
            offsets[domainEntry]=pos;
            supplemental.clear();supplemental.trimToSize();
            DomainIndex extra=new DomainIndex(flat,offsets);
            seen.clear();
            Map<String,List<Rule>> h=withoutDisabled(byHost),g=withoutDisabled(byGram);
            int total=g.values().stream().mapToInt(List::size).sum();
            for(Map.Entry<String,List<Rule>> entry:h.entrySet())
                for(Rule r:entry.getValue())if(r.primaryHost.equals(entry.getKey()))total++;
            allHosts.removeAll(badAll);thirdHosts.removeAll(badThird);
            int size=total+allHosts.size()+thirdHosts.size()+extraCount;
            DomainIndex all=DomainIndex.pack(allHosts),third=DomainIndex.pack(thirdHosts);
            // Builder is consumed at publication; immutable books retain only
            // packed host data and the final pattern maps.
            allHosts.clear();thirdHosts.clear();byHost.clear();byGram.clear();disabled.clear();
            return new Book(h,g,size,sites,all,third,extra);
        }
        private Map<String,List<Rule>> withoutDisabled(Map<String,List<Rule>> source){
            Map<String,List<Rule>> result=new HashMap<>();
            source.forEach((key,values)->{
                List<Rule> kept=new ArrayList<>();
                for(Rule rule:values)if(disabled.isEmpty()||!disabled.contains(identity(rule)))kept.add(rule);
                if(!kept.isEmpty())result.put(key,kept);
            });
            return result;
        }
    }
    /** Sorted, compact immutable ASCII domain index. Lookup cost is
     * logarithmic per hostname suffix without allocating a domain object. */
    private static final class DomainIndex {
        final byte[] bytes;final int[] offsets;
        DomainIndex(byte[] bytes,int[] offsets){this.bytes=bytes;this.offsets=offsets;}
        static DomainIndex pack(Set<String> domains){
            String[] sorted=domains.toArray(new String[0]);Arrays.sort(sorted);
            int size=0;for(String domain:sorted)size+=domain.length();
            byte[] flat=new byte[size];int[] offsets=new int[sorted.length+1];
            int pos=0;
            for(int i=0;i<sorted.length;i++){
                offsets[i]=pos;
                for(int n=0;n<sorted[i].length();n++)flat[pos++]=(byte)sorted[i].charAt(n);
            }
            offsets[sorted.length]=pos;return new DomainIndex(flat,offsets);
        }
        boolean contains(String host){
            int low=0,high=offsets.length-2;
            while(low<=high){
                int middle=(low+high)>>>1,start=offsets[middle],length=offsets[middle+1]-start;
                int n=0,cmp=0;
                for(;n<Math.min(length,host.length());n++){
                    cmp=(bytes[start+n]&255)-host.charAt(n);if(cmp!=0)break;
                }
                if(cmp==0)cmp=length-host.length();
                if(cmp==0)return true;
                if(cmp<0)low=middle+1;else high=middle-1;
            }
            return false;
        }
    }
    static final class Book {
        private final Map<String,List<Rule>> hosts,grams;
        private final int count;
        private final BrowserSiteBoundary sites;
        private final boolean threeGrams,fourGrams;
        private final DomainIndex allHosts,thirdHosts,supplementalHosts;
        // Document exceptions are evaluated for every resource of the same
        // page. Reuse the result in memory; no page URL is persisted here.
        private final Map<String,Integer> policyCache=Collections.synchronizedMap(
            new LinkedHashMap<String,Integer>(64,0.75f,true){
                @Override protected boolean removeEldestEntry(Map.Entry<String,Integer> eldest){
                    return size()>64;
                }
            });
        private final Map<String,Boolean> documentCache=Collections.synchronizedMap(
            new LinkedHashMap<String,Boolean>(64,0.75f,true){
                @Override protected boolean removeEldestEntry(Map.Entry<String,Boolean> eldest){
                    return size()>64;
                }
            });
        Book(Map<String,List<Rule>> h,Map<String,List<Rule>> g,int n,BrowserSiteBoundary sites,
                DomainIndex all,DomainIndex third,DomainIndex supplemental){
            allHosts=all;thirdHosts=third;
            supplementalHosts=supplemental;
            hosts=copy(h);grams=copy(g);count=n;this.sites=sites;
            threeGrams=grams.keySet().stream().anyMatch(k->k.length()==3);
            fourGrams=grams.keySet().stream().anyMatch(k->k.length()==4);
        }
        private static Map<String,List<Rule>> copy(Map<String,List<Rule>> from){
            from.replaceAll((k,v)->Collections.unmodifiableList(v));
            return Collections.unmodifiableMap(from);
        }
        int count(){return count;}
        /** Explicit document allow rules disable shielding for the admitted
         * document itself. They are not inferred from arbitrary resource
         * exceptions or a cross-origin redirect. */
        boolean documentAllowed(String page){
            if(page==null||page.length()>MAX_URL)return false;
            Boolean known=documentCache.get(page);
            if(known!=null)return known;
            final Address a;
            try{a=new Address(page);}catch(IllegalArgumentException ex){return false;}
            boolean allowed=false;
            for(Rule rule:candidates(a)){
                if(rule.exception&&rule.types.contains("document")&&
                   rule.applies(a,a,"document",false,BrowserSiteBoundary.Party.FIRST)){allowed=true;break;}
            }
            documentCache.put(page,allowed);
            return allowed;
        }
        /** Cosmetic and generic-block exceptions change only the admitted
         * document policy. Neither is an ordinary request allow rule. */
        int hideExceptions(String page){return documentPolicies(page)&(GENERIC_HIDE|SPECIFIC_HIDE);}
        boolean genericBlocksDisabled(String page){return (documentPolicies(page)&GENERIC_BLOCK)!=0;}
        private int documentPolicies(String page){
            if(page==null||page.length()>MAX_URL)return 0;
            Integer known=policyCache.get(page);
            if(known!=null)return known;
            final Address a;
            try{a=new Address(page);}catch(IllegalArgumentException ex){return 0;}
            int mask=0;
            for(Rule r:candidates(a)){
                if(r.documentPolicy!=0&&r.applies(a,a,"document",false,BrowserSiteBoundary.Party.FIRST))mask|=r.documentPolicy;
            }
            policyCache.put(page,mask);
            return mask;
        }
        private Set<Rule> candidates(Address a){
            Set<Rule> candidates=new LinkedHashSet<>();
            for(String h=a.host;;){
                List<Rule> rules=hosts.get(h);if(rules!=null)candidates.addAll(rules);
                int dot=h.indexOf('.');if(dot<0)break;h=h.substring(dot+1);
            }
            for(int length=MIN_GRAM;length<=GRAM;length++){
                if(length==3&&!threeGrams||length==4&&!fourGrams)continue;
                for(int i=0;i+length<=a.folded.length();i++){
                    List<Rule> rules=grams.get(a.folded.substring(i,i+length));
                    if(rules!=null)candidates.addAll(rules);
                }
            }
            return candidates;
        }
        private boolean possibleException(Rule r,Address a,Address o,String type,boolean nav,
                                          BrowserSiteBoundary.Party relationship){
            if(nav||!r.exception)return false;
            BrowserSiteBoundary.Party assumed=relationship;
            if(relationship==BrowserSiteBoundary.Party.UNKNOWN&&r.party!=0)
                assumed=r.party==1?BrowserSiteBoundary.Party.THIRD:BrowserSiteBoundary.Party.FIRST;
            if(!type.isEmpty())return assumed!=relationship&&r.applies(a,o,type,false,assumed);
            // A missing destination or party classification cannot turn a
            // narrowly excepted request into an unconditional generic block.
            // An untyped subresource can never be the initial navigation
            // of a newly created top-level WebView.
            for(String possible:TYPES)if(!possible.equals("popup")&&r.applies(a,o,possible,false,assumed))return true;
            return false;
        }
        private boolean hostBlock(String host,boolean third,boolean navigation){
            for(String suffix=host;;){
                if(allHosts.contains(suffix)||(third&&(thirdHosts.contains(suffix)||(!navigation&&supplementalHosts.contains(suffix)))))return true;
                int dot=suffix.indexOf('.');
                if(dot<0)return false;
                suffix=suffix.substring(dot+1);
            }
        }
        // -1 exception, 0 no match, 1 block
        int decision(String resource,String page,String type,boolean navigation){
            return decision(resource,page,type,navigation,genericBlocksDisabled(page));
        }
        int decision(String resource,String page,String type,boolean navigation,boolean skipGenericBlocks){
            boolean popup=!navigation&&"popup".equals(type);
            if(resource==null||(!popup&&page==null)||resource.length()>MAX_URL||page!=null&&page.length()>MAX_URL)return 0;
            final Address a,o;
            try{a=new Address(resource);o=page==null?null:new Address(page);}catch(IllegalArgumentException ex){return 0;}
            Set<Rule> candidates=candidates(a);
            String effectiveType=navigation?"document":type==null?"":type;
            BrowserSiteBoundary.Party relationship=o==null?BrowserSiteBoundary.Party.UNKNOWN:sites.canonicalParty(a.host,o.host);
            boolean third=relationship==BrowserSiteBoundary.Party.THIRD;
            // Host-only matches are generic, not final decisions. Preserve all
            // document policies, exceptions and important-rule precedence.
            boolean blocked=!popup&&!skipGenericBlocks&&(!navigation||third)&&hostBlock(a.host,third,navigation);
            boolean excepted=false;
            for(Rule r:candidates){
                if(r.documentPolicy!=0||(popup&&!r.types.contains("popup")))continue;
                // A target-host anchor restricts the resource, not the
                // website using it. Only a positive origin restriction
                // makes an ordinary block specific.
                if(skipGenericBlocks&&!r.exception&&!r.important&&r.include.isEmpty())continue;
                if(!r.applies(a,o,effectiveType,navigation,relationship)){
                    if(possibleException(r,a,o,effectiveType,navigation,relationship))excepted=true;
                    continue;
                }
                if(r.important&&!r.exception)return 1;
                if(r.exception)excepted=true;else blocked=true;
            }
            return excepted?-1:blocked?1:0;
        }
    }
}
