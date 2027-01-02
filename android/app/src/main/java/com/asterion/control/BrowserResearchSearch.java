package com.asterion.control;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Search only captured rendered evidence, never metadata or live web pages.
 * Each match retains the exact capture digest and immutable record offsets. */
final class BrowserResearchSearch {
    private BrowserResearchSearch(){}
    record Hit(String id,String digest,String title,String address,String captured,String coverage,
               int count,int firstMatch,int matchEnd,int excerptStart,int excerptEnd,String excerpt){
        String stableLabel(){return digest.substring(0,12);}
        String citation(){
            return title+"\nRecorded URL (query/fragment removed): "+address+"\nCaptured UTC: "+captured+
                "\nCapture SHA-256: "+digest+"\nExact record UTF-16 ["+excerptStart+","+excerptEnd+")"+
                "\nLiteral match UTF-16 ["+firstMatch+","+matchEnd+")\n"+coverage;
        }
    }
    static String query(String raw){
        String value=raw==null?"":raw.strip();
        if(value.isEmpty()||value.length()>120||value.codePoints().anyMatch(Character::isISOControl))
            throw new IllegalArgumentException("Invalid capture search term");
        return value;
    }
    static Hit find(String id,String digest,String capture,String raw)throws Exception{
        String term=query(raw);
        if(id==null||id.isEmpty()||digest==null||!digest.matches("[a-f0-9]{64}")||!digest.equals(BrowserResearchText.sha(capture)))
            throw new IllegalArgumentException("Capture revision changed");
        int start=BrowserResearchText.validateCapture(capture);
        String[] header=capture.substring(0,start-2).split("\n",-1);
        Matcher matcher=Pattern.compile(Pattern.quote(term),Pattern.CASE_INSENSITIVE|Pattern.UNICODE_CASE).matcher(capture);
        matcher.region(start,capture.length());
        int count=0,first=-1,last=-1;
        while(matcher.find()){
            if(count++==0){first=matcher.start();last=matcher.end();}
        }
        if(count==0)return null;
        int from=Math.max(start,first-120),to=Math.min(capture.length(),last+120);
        if(from>start&&Character.isLowSurrogate(capture.charAt(from)))from--;
        if(to<capture.length()&&Character.isHighSurrogate(capture.charAt(to-1)))to++;
        return new Hit(id,digest,header[2].substring("Title: ".length()),
            header[1].substring("URL (query/fragment removed): ".length()),
            header[3].substring("Captured UTC: ".length()),header[5],
            count,first,last,from,to,capture.substring(from,to));
    }
    static List<Hit> ranked(List<Hit> hits){
        ArrayList<Hit> copy=new ArrayList<>(hits);
        copy.sort(Comparator.comparingInt(Hit::count).reversed().thenComparing(hit->java.time.Instant.parse(hit.captured()),Comparator.reverseOrder())
            .thenComparing(Hit::digest).thenComparing(Hit::id));
        return List.copyOf(copy);
    }
}
