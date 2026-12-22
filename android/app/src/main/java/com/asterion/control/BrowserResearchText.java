package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Browser-owned captured text; shared project store owns persistence. */
final class BrowserResearchText {
    static final String PROJECT="Browser Research";
    static final int LIMIT=32000;
    private static final String LEGACY_EXTRACTION="Extraction: rendered DOM; maximum "+LIMIT+" UTF-16 characters. Content is observed, not verified truth.";
    private static final Pattern EXTENT=Pattern.compile("Extraction: rendered DOM; retained ([0-9]+) of ([0-9]+) observed UTF-16 characters; (complete observed text|truncated prefix)\\. Content is observed, not verified truth\\.");
    static String sha(String text)throws Exception{
        StringBuilder out=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8)))
            out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    // Only for the pin's recorded address, never for navigation or page
    // identity. Preserve the exact path of the already admitted full URL.
    static String recordedUrl(String safeUrl){
        String address=safeUrl.split("[?#]",2)[0];
        if(address.isBlank()||!headerLine(address))throw new IllegalArgumentException("Invalid browser capture");
        return address;
    }
    // UTF-16 limits can fall between the two units of a supplementary
    // character. Never encode a split suffix as a literal replacement byte.
    static String completePrefix(String value,int limit){
        int end=Math.min(value.length(),limit);
        if(end>0&&Character.isHighSurrogate(value.charAt(end-1)))end--;
        return value.substring(0,end);
    }
    private static boolean headerLine(String value){
        return value!=null&&value.codePoints().noneMatch(c->Character.isISOControl(c)||c==0x2028||c==0x2029);
    }
    private static boolean wellFormed(String value){
        for(int i=0;i<value.length();i++){
            char unit=value.charAt(i);
            if(Character.isHighSurrogate(unit)){
                if(++i>=value.length()||!Character.isLowSurrogate(value.charAt(i)))return false;
            }else if(Character.isLowSurrogate(unit))return false;
        }
        return true;
    }
    /** The browser transmits only a bounded prefix plus the observed DOM extent.
     * A split surrogate at the capture boundary is not a source character. */
    static String visiblePrefix(String raw,long observed){
        if(raw==null||observed<0||observed>Integer.MAX_VALUE||raw.length()!=Math.min(observed,LIMIT))
            throw new IllegalArgumentException("Invalid observed browser extent");
        String text=observed>raw.length()?completePrefix(raw,LIMIT):raw;
        if(!wellFormed(text))throw new IllegalArgumentException("Ill-formed browser text");
        return text;
    }
    static String coverage(int retained,long observed){
        if(retained<0||retained>LIMIT||observed<retained||observed>Integer.MAX_VALUE)
            throw new IllegalArgumentException("Invalid browser capture coverage");
        return retained==observed?"Complete observed rendered text: "+retained+" UTF-16 characters.":
            "Captured prefix: "+retained+" of "+observed+" observed UTF-16 characters. Remaining text was not retained.";
    }
    private static String record(String safeUrl,String title,String text,long time,String extraction)throws Exception{
        if(safeUrl==null||safeUrl.length()>1200||safeUrl.isBlank()||title==null||
            title.length()>160||!headerLine(title)||!wellFormed(title)||text==null||text.isBlank()||text.length()>LIMIT||!wellFormed(text)||time<=0)
            throw new IllegalArgumentException("Invalid browser capture");
        return "Browser source capture\nURL (query/fragment removed): "+recordedUrl(safeUrl)+"\nTitle: "+title+
            "\nCaptured UTC: "+java.time.Instant.ofEpochMilli(time)+"\nVisible text SHA-256: "+sha(text)+"\n"+extraction+"\n\n"+text;
    }
    // Existing stored captures did not retain the full observed DOM extent.
    // Keep their exact compatibility format, never invent a completeness claim.
    static String capture(String safeUrl,String title,String text,long time)throws Exception{
        if(text!=null&&text.length()==LIMIT)text=completePrefix(text,LIMIT);
        return record(safeUrl,title,text,time,LEGACY_EXTRACTION);
    }
    static String capture(String safeUrl,String title,String raw,long observed,long time)throws Exception{
        String text=visiblePrefix(raw,observed);
        String extraction="Extraction: rendered DOM; retained "+text.length()+" of "+observed+" observed UTF-16 characters; "+
            (text.length()==observed?"complete observed text":"truncated prefix")+". Content is observed, not verified truth.";
        return record(safeUrl,title,text,time,extraction);
    }
    /** Both old captures and explicit new coverage receipts retain the exact
     * body hash. Reject malformed imported metadata before using a citation. */
    static int validateCapture(String value)throws Exception{
        int end=value==null?-1:value.indexOf("\n\n");
        if(end<1||end>2400)throw new IllegalArgumentException("Invalid browser capture metadata");
        String[] fields=value.substring(0,end).split("\n",-1);
        String body=value.substring(end+2);
        if(fields.length!=6||!fields[0].equals("Browser source capture")||
            !fields[1].startsWith("URL (query/fragment removed): ")||
            fields[1].length()=="URL (query/fragment removed): ".length()||
            !fields[2].startsWith("Title: ")||
            !fields[3].startsWith("Captured UTC: ")||
            !fields[4].equals("Visible text SHA-256: "+sha(body))||
            body.isBlank()||body.length()>LIMIT||!wellFormed(body))
            throw new IllegalArgumentException("Invalid browser capture metadata");
        for(String field:fields)if(!headerLine(field)||!wellFormed(field))throw new IllegalArgumentException("Invalid browser capture metadata");
        String address=fields[1].substring("URL (query/fragment removed): ".length());
        if(!recordedUrl(address).equals(address))throw new IllegalArgumentException("Invalid recorded browser address");
        java.time.Instant.parse(fields[3].substring("Captured UTC: ".length()));
        if(!fields[5].equals(LEGACY_EXTRACTION)){
            Matcher match=EXTENT.matcher(fields[5]);
            if(!match.matches())throw new IllegalArgumentException("Invalid browser capture coverage");
            long retained=Long.parseLong(match.group(1)),observed=Long.parseLong(match.group(2));
            if(retained!=body.length()||observed<retained||observed>Integer.MAX_VALUE||
                (retained==observed)!=match.group(3).equals("complete observed text")||
                (observed<=LIMIT?retained!=observed:retained<LIMIT-1))
                throw new IllegalArgumentException("Invalid browser capture coverage");
        }
        return end+2;
    }
    static String excerpt(String text,String term){
        if(term==null||term.isBlank()||term.length()>120||term.codePoints().anyMatch(Character::isISOControl))
            throw new IllegalArgumentException("Invalid comparison term");
        // Compare captured content, not URL/title/timestamp/hash metadata.
        int boundary=text.startsWith("Browser source capture\n")?text.indexOf("\n\n"): -1;
        int contentStart=boundary<0?0:boundary+2;
        Matcher match=Pattern.compile(Pattern.quote(term.strip()),Pattern.CASE_INSENSITIVE|Pattern.UNICODE_CASE).matcher(text);
        match.region(contentStart,text.length());
        if(!match.find())return "No literal match in captured text.";
        int start=Math.max(contentStart,match.start()-120),end=Math.min(text.length(),match.end()+120);
        if(start>0&&Character.isLowSurrogate(text.charAt(start)))start--;
        if(end<text.length()&&Character.isHighSurrogate(text.charAt(end-1)))end++;
        return "Exact record UTF-16 ["+start+","+end+"):\n"+text.substring(start,end);
    }
}
