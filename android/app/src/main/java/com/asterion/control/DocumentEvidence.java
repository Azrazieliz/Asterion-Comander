package com.asterion.control;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Bounded, exact excerpts of one owner-selected, integrity-checked source. */
final class DocumentEvidence {
    private static final Pattern WORD=Pattern.compile("[\\p{L}\\p{N}]{3,}");
    private static final Pattern PAGE=Pattern.compile("(?m)^\\[PDF page (\\d{1,6})\\]\\r?$");
    private static final Set<String> COMMON=Set.of("and","are","can","does","for","from","have","how","please",
        "that","the","this","was","what","with","would","your","document","file","pdf","about","summary",
        "les","des","est","que","dans","sur","cette","fichier","texte","résumé");
    private static final Pattern SPEC=Pattern.compile("\\b(?:ctl-\\d{3}|[rmsb]\\d{2})\\b|\\b(?:specifications?|requirements?|roadmap|milestones?|exigences?|spécifications?)\\b");
    static boolean asksForRequirements(String query){
        if(query==null)return false;
        String lower=query.toLowerCase(Locale.ROOT);
        if(!SPEC.matcher(lower).find())return false;
        return lower.matches("(?s).*\\b(?:asterion|control|ctl-\\d{3}|[rmsb]\\d{2})\\b.*");
    }
    static boolean asksForInventory(String query){
        if(query==null||query.length()>300)return false;
        String cleaned=query.toLowerCase(Locale.ROOT).replaceAll("[?!.;,]+"," ").strip();
        cleaned=cleaned.replaceAll("\\s+"," ").replaceFirst("^(please |can you tell me )","");
        String intent="(?:what app(?:lication)? are you (?:in|part of)|what can (?:you|this app|asterion control) do|"
            +"what are (?:your|this app's) (?:capabilities|tools)|which tools (?:are available|can you use)|"
            +"list (?:your|available) (?:capabilities|tools))";
        return cleaned.matches(intent+"(?: (?:and )?"+intent+")?");
    }
    static final class Span {
        final int start,end,page,score;
        Span(int start,int end,int page,int score){
            this.start=start;this.end=end;this.page=page;this.score=score;
        }
        String label(){return (page==0?"":"p. "+page+", ")+"chars "+start+"–"+end;}
    }
    final List<Span> spans;
    private DocumentEvidence(List<Span> spans){this.spans=spans;}
    static DocumentEvidence select(String source,String question){
        if(source==null||source.isBlank())throw new IllegalArgumentException("selected_document_empty");
        Set<String> query=new HashSet<>();
        Matcher words=WORD.matcher(question.toLowerCase(Locale.ROOT));
        while(words.find()&&query.size()<48){
            String word=words.group();
            if(!COMMON.contains(word))query.add(word);
        }
        List<Span> spans=new ArrayList<>();
        int start=0,page=0;
        if(source.startsWith("PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: ")){
            Matcher marker=PAGE.matcher(source);
            while(marker.find()){
                if(page>0)add(spans,source,start,marker.start(),page,query);
                start=marker.end();page=Integer.parseInt(marker.group(1));
            }
        }
        add(spans,source,start,source.length(),page,query);
        if(spans.isEmpty())throw new IllegalArgumentException("selected_document_empty");
        List<Span> ranked=new ArrayList<>(spans);
        ranked.sort(Comparator.comparingInt((Span item)->item.score).reversed().thenComparingInt(item->item.start));
        List<Span> chosen=new ArrayList<>();
        for(Span span:ranked)if(span.score>0&&chosen.size()<3)chosen.add(span);
        for(int pos:new int[]{0,spans.size()/2,spans.size()-1}){
            Span span=spans.get(pos);
            if(chosen.size()<3&&!chosen.contains(span))chosen.add(span);
        }
        chosen.sort(Comparator.comparingInt(span->span.start));
        return new DocumentEvidence(chosen);
    }
    private static void add(List<Span> spans,String source,int start,int stop,int page,Set<String> query){
        while(start<stop){
            while(start<stop&&Character.isWhitespace(source.charAt(start)))start++;
            if(start==stop)break;
            int end=Math.min(stop,start+560);
            if(end<stop){
                if(Character.isLowSurrogate(source.charAt(end)))end--;
                int word=end;
                while(word>start+380&&!Character.isWhitespace(source.charAt(word-1)))word--;
                if(word>start+380)end=word;
            }
            Set<String> seen=new HashSet<>();
            Matcher matcher=WORD.matcher(source.substring(start,end).toLowerCase(Locale.ROOT));
            while(matcher.find())if(query.contains(matcher.group()))seen.add(matcher.group());
            spans.add(new Span(start,end,page,seen.size()));
            start=end;
        }
    }
    String excerpts(String source){
        StringBuilder text=new StringBuilder();
        for(Span span:spans)text.append('[').append(span.label()).append("]\n")
            .append(source,span.start,span.end).append('\n');
        return text.toString();
    }
    String receipt(String name){
        List<String> labels=new ArrayList<>();
        for(Span span:spans)labels.add(span.label());
        return "\n\nSource excerpts supplied · "+name+" · "+String.join(" / ",labels);
    }
}
