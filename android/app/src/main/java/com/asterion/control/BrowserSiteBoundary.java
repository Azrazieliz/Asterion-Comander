package com.asterion.control;

import java.io.BufferedReader;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.IDN;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.text.Normalizer;
import java.util.Collections;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/** An offline, pinned ICANN + PRIVATE Public Suffix List for filter party scope.
 * This is not a DNS lookup, a permission boundary, or a claim that two origins
 * under one registrable name are identical. */
final class BrowserSiteBoundary {
    enum Party { FIRST, THIRD, UNKNOWN }
    static final String ASSET="browser/public_suffix_list.dat";
    static final String SHA256="4d0a367574d89792bf8f3ec4b6b7cc5676fb8f4af21e796bb391a00bcbcdc503";
    private static final int MAX_BYTES=512*1024,MAX_RULES=20000,MAX_CACHE=512;
    private static final BrowserSiteBoundary UNAVAILABLE=new BrowserSiteBoundary(
        Collections.emptySet(),Collections.emptySet(),Collections.emptySet(),false);
    private final Set<String> exact,wildcards,exceptions;
    private final boolean loaded;
    // Host-only, process local and bounded. No page URLs or history are stored.
    private final Map<String,String> domains=Collections.synchronizedMap(
        new LinkedHashMap<String,String>(64,0.75f,true){
            @Override protected boolean removeEldestEntry(Map.Entry<String,String> eldest){
                return size()>MAX_CACHE;
            }
        });

    private BrowserSiteBoundary(Set<String> exact,Set<String> wildcards,Set<String> exceptions,boolean loaded){
        this.exact=Collections.unmodifiableSet(exact);
        this.wildcards=Collections.unmodifiableSet(wildcards);
        this.exceptions=Collections.unmodifiableSet(exceptions);
        this.loaded=loaded;
    }
    static BrowserSiteBoundary unavailable(){return UNAVAILABLE;}
    boolean isLoaded(){return loaded;}

    /** Owns/always closes input. A partial, altered or missing list cannot be
     * replaced with a guessed multi-label boundary. */
    static BrowserSiteBoundary readPinned(InputStream input){
        if(input==null)return UNAVAILABLE;
        try(InputStream asset=input){
            ByteArrayOutputStream bytes=new ByteArrayOutputStream(384*1024);
            byte[] buffer=new byte[8192];
            for(int n;(n=asset.read(buffer))!=-1;){
                if(n==0||bytes.size()+n>MAX_BYTES)return UNAVAILABLE;
                bytes.write(buffer,0,n);
            }
            byte[] data=bytes.toByteArray();
            return SHA256.equals(digest(data))?parse(data):UNAVAILABLE;
        }catch(IOException|RuntimeException invalid){return UNAVAILABLE;}
    }
    private static String digest(byte[] bytes){
        try{
            StringBuilder result=new StringBuilder(64);
            for(byte b:MessageDigest.getInstance("SHA-256").digest(bytes)){
                result.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
            }
            return result.toString();
        }catch(NoSuchAlgorithmException impossible){throw new IllegalStateException("SHA-256 unavailable",impossible);}
    }
    private static BrowserSiteBoundary parse(byte[] file)throws IOException{
        Set<String> exact=new HashSet<>(),wildcards=new HashSet<>(),exceptions=new HashSet<>();
        int region=0,icann=0,privateRules=0;
        try(BufferedReader lines=new BufferedReader(new InputStreamReader(new ByteArrayInputStream(file),
            StandardCharsets.UTF_8.newDecoder()))){
            for(String raw;(raw=lines.readLine())!=null;){
                String line=raw.trim();
                switch(line){
                    case "// ===BEGIN ICANN DOMAINS===":if(region!=0)return UNAVAILABLE;region=1;continue;
                    case "// ===END ICANN DOMAINS===":if(region!=1)return UNAVAILABLE;region=2;continue;
                    case "// ===BEGIN PRIVATE DOMAINS===":if(region!=2)return UNAVAILABLE;region=3;continue;
                    case "// ===END PRIVATE DOMAINS===":if(region!=3)return UNAVAILABLE;region=4;continue;
                    default:break;
                }
                if(line.isEmpty()||line.startsWith("//"))continue;
                if(region!=1&&region!=3)return UNAVAILABLE;
                int wordEnd=0;
                while(wordEnd<line.length()&&!Character.isWhitespace(line.charAt(wordEnd)))wordEnd++;
                String token=line.substring(0,wordEnd);
                Set<String> set=exact;
                if(token.startsWith("*.")){set=wildcards;token=token.substring(2);}
                else if(token.startsWith("!")){set=exceptions;token=token.substring(1);}
                String host=canonicalHost(token);
                if(host==null||ipLiteral(host)||!set.add(host))return UNAVAILABLE;
                if(region==1)icann++;else privateRules++;
                if(icann+privateRules>MAX_RULES)return UNAVAILABLE;
            }
        }
        if(region!=4||icann<2000||privateRules<1000||wildcards.isEmpty()||exceptions.isEmpty())return UNAVAILABLE;
        return new BrowserSiteBoundary(exact,wildcards,exceptions,true);
    }

    /** Canonical DNS (ASCII/IDNA) or literal IP host. Reject ambiguous legacy
     * numeric forms instead of guessing that they are registrable DNS names.
     * A WebView URL normally has already canonicalized legacy IP spellings. */
    static String canonicalHost(String input){
        if(input==null||input.isEmpty()||input.length()>1024)return null;
        if(input.indexOf(':')>=0||input.startsWith("["))return ipv6(input);
        String host=input;
        if(host.chars().anyMatch(c->c>127)){
            int flags=IDN.USE_STD3_ASCII_RULES|IDN.ALLOW_UNASSIGNED;
            String normalized=Normalizer.normalize(host.replace('。','.').replace('．','.').replace('｡','.'),
                Normalizer.Form.NFC).toLowerCase(Locale.ROOT);
            try{
                host=IDN.toASCII(normalized,flags);
                // The JVM IDN API also performs legacy lossy substitutions
                // (e.g. sharp s -> ss). Do not merge distinct WebView sites.
                if(!IDN.toUnicode(host,flags).toLowerCase(Locale.ROOT).equals(normalized))return null;
            }catch(IllegalArgumentException invalid){return null;}
        }
        host=host.toLowerCase(Locale.ROOT);
        if(host.endsWith("."))host=host.substring(0,host.length()-1);
        if(host.isEmpty()||host.length()>253)return null;
        int labelStart=0;
        for(int i=0;i<=host.length();i++){
            char c=i==host.length()?'.':host.charAt(i);
            if(c=='.'){
                if(i==labelStart||i-labelStart>63||host.charAt(labelStart)=='-'||host.charAt(i-1)=='-')return null;
                labelStart=i+1;
            }else if(!((c>='a'&&c<='z')||(c>='0'&&c<='9')||c=='-'))return null;
        }
        // Use the canonical dotted form, not Java's legacy one-/two-/three-
        // part IPv4 handling or a DNS classification by the final numbers.
        int tailStart=host.lastIndexOf('.')+1;
        char last=host.charAt(host.length()-1);
        if((last>='0'&&last<='9'&&decimal(host.substring(tailStart)))||
            (host.startsWith("0x",tailStart)&&host.substring(tailStart+2).chars().allMatch(
                c->(c>='0'&&c<='9')||(c>='a'&&c<='f')))){
            if(ipv4(host)==null)return null;
        }
        return host;
    }
    private static boolean decimal(String value){
        return !value.isEmpty()&&value.chars().allMatch(c->c>='0'&&c<='9');
    }
    private static int[] ipv4(String literal){
        String[] parts=literal.split("\\.",-1);
        if(parts.length!=4)return null;
        int[] octets=new int[4];
        for(int i=0;i<4;i++){
            String part=parts[i];
            if(!decimal(part)||part.length()>3||(part.length()>1&&part.charAt(0)=='0'))return null;
            octets[i]=Integer.parseInt(part);
            if(octets[i]>255)return null;
        }
        return octets;
    }
    private static String ipv6(String input){
        boolean bracketed=input.startsWith("[")&&input.endsWith("]");
        String literal=bracketed?input.substring(1,input.length()-1):input;
        if(literal.length()>64||literal.indexOf(':')<0||!literal.matches("[0-9A-Fa-f:.]+"))return null;
        // Parse numerically, not through a DNS-capable InetAddress lookup.
        int compressed=literal.indexOf("::"),usedLeft,usedRight=0;
        int[] left=new int[8],right=new int[8];
        if(compressed<0){
            usedLeft=v6Words(literal,true,left);
            if(usedLeft!=8)return null;
        }else{
            if(literal.indexOf("::",compressed+2)>=0)return null;
            usedLeft=v6Words(literal.substring(0,compressed),false,left);
            usedRight=v6Words(literal.substring(compressed+2),true,right);
            if(usedLeft<0||usedRight<0||usedLeft+usedRight>=8)return null;
        }
        StringBuilder key=new StringBuilder("[");
        for(int i=0;i<8;i++){
            if(i>0)key.append(':');
            key.append(Integer.toHexString(i<usedLeft?left[i]:i>=8-usedRight?right[i-(8-usedRight)]:0));
        }
        return key.append(']').toString();
    }
    private static int v6Words(String half,boolean lastHalf,int[] destination){
        if(half.isEmpty())return 0;
        String[] pieces=half.split(":",-1);
        int n=0;
        for(int i=0;i<pieces.length;i++){
            String group=pieces[i];
            if(group.indexOf('.')>=0){
                if(!lastHalf||i!=pieces.length-1||n>6)return -1;
                int[] octets=ipv4(group);
                if(octets==null)return -1;
                destination[n++]=(octets[0]<<8)|octets[1];
                destination[n++]=(octets[2]<<8)|octets[3];
            }else{
                if(n==8||group.isEmpty()||group.length()>4)return -1;
                destination[n++]=Integer.parseInt(group,16);  // numeric grammar checked above
            }
        }
        return n;
    }
    private static boolean ipLiteral(String canonical){
        char last=canonical.charAt(canonical.length()-1);
        return canonical.startsWith("[")||(last>='0'&&last<='9'&&decimal(canonical.substring(canonical.lastIndexOf('.')+1)));
    }
    Party party(String target,String origin){
        return canonicalParty(canonicalHost(target),canonicalHost(origin));
    }
    Party canonicalParty(String target,String origin){
        if(target==null||origin==null)return Party.UNKNOWN;
        if(target.equals(origin))return Party.FIRST;
        if(ipLiteral(target)||ipLiteral(origin))return Party.THIRD;
        if(!loaded)return Party.UNKNOWN;
        return site(target).equals(site(origin))?Party.FIRST:Party.THIRD;
    }
    private static int labels(String host){
        int count=1;
        for(int i=host.indexOf('.');i>=0;i=host.indexOf('.',i+1))count++;
        return count;
    }
    private int listedSuffixLabels(String host,int labels){
        int suffix=0; // No explicit list match; caller decides whether "*" is admissible.
        String part=host;
        for(int n=labels;n>=1;n--){
            if(exceptions.contains(part))return n-1;
            if(exact.contains(part))suffix=Math.max(suffix,n);
            if(n<labels&&wildcards.contains(part))suffix=Math.max(suffix,n+1);
            if(n>1)part=part.substring(part.indexOf('.')+1);
        }
        return suffix;
    }
    /** Full subdomain + registrant part used by cosmetic list entity scopes.
     * E.g. www.brand.co.uk -> www.brand.*; never infer a suffix from the
     * number of dots or treat a public suffix / IP as its own registrant. */
    String cosmeticEntity(String domain){
        if(!loaded)return null;
        String host=canonicalHost(domain);
        if(host==null||ipLiteral(host))return null;
        int n=labels(host),suffix=listedSuffixLabels(host,n);
        if(suffix==0||suffix>=n)return null;
        int end=host.length();
        for(int i=0;i<suffix;i++)end=host.lastIndexOf('.',end-1);
        return host.substring(0,end)+".*";
    }
    private String site(String host){
        String cached=domains.get(host);
        if(cached!=null)return cached;
        int labels=labels(host),suffix=Math.max(1,listedSuffixLabels(host,labels)); // PSL implicit "*" for party scope
        // A public suffix alone (or a single-label host) has no registrable
        // parent; give it an exact identity rather than grouping other users.
        int start=0;
        for(int skip=labels-suffix-1;skip>0;skip--)start=host.indexOf('.',start)+1;
        String result=host.substring(start);
        domains.put(host,result);
        return result;
    }
}
