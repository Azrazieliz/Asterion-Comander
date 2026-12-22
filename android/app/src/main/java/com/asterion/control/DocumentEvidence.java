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
    private static final String PDF_HEADER="PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: ";
    private static final String TOKEN_HEADER="PDF page marker token: ";
    static Matcher pdfMarkers(String source){
        if(!source.startsWith(PDF_HEADER))return Pattern.compile("(?!)").matcher(source);
        int newline=source.indexOf('\n',PDF_HEADER.length());
        if(newline<0)return Pattern.compile("(?!)").matcher(source);
        int start=newline+1;
        if(!source.startsWith(TOKEN_HEADER,start))return PAGE.matcher(source); // existing imported revision
        int end=source.indexOf('\n',start);
        if(end<0)return Pattern.compile("(?!)").matcher(source);
        String token=source.substring(start+TOKEN_HEADER.length(),end);
        if(!token.matches("[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}"))return Pattern.compile("(?!)").matcher(source);
        return Pattern.compile("(?m)^\\[PDF page ([0-9]{1,10}) @"+Pattern.quote(token)+"\\]\\r?$").matcher(source);
    }
    private static final Set<String> COMMON=Set.of("and","are","can","does","for","from","have","how","please",
        "that","the","this","was","what","with","would","your","document","file","pdf","about","summary",
        "les","des","est","que","dans","sur","cette","fichier","texte","résumé",
        "understand","explain","summarize","summarise","overview","comprehensive","describe","contents","read",
        "expliquer","explique","résumer","comprendre","compris","ensemble","contenu");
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
    final int totalSpans,sourceCharacters,coveredCharacters,totalPages,coveredPages;
    private DocumentEvidence(List<Span> spans,List<Span> all){
        this.spans=List.copyOf(spans);totalSpans=all.size();
        int source=0,covered=0;Set<Integer> pages=new HashSet<>(),included=new HashSet<>();
        for(Span s:all){source+=s.end-s.start;if(s.page>0)pages.add(s.page);}
        for(Span s:spans){covered+=s.end-s.start;if(s.page>0)included.add(s.page);}
        sourceCharacters=source;coveredCharacters=covered;totalPages=pages.size();coveredPages=included.size();
    }
    static DocumentEvidence select(String source,String question){return select(source,question,7200,3);}
    /** Exact source blocks, bounded UTF-8 envelope; native tokenization remains final authority. */
    static DocumentEvidence select(String source,String question,int byteBudget,int maxSpans){
        if(source==null||source.isBlank())throw new IllegalArgumentException("selected_document_empty");
        if(byteBudget<256||maxSpans<1||maxSpans>64)throw new IllegalArgumentException("selected_document_budget");
        if(question==null)question="";
        Set<String> query=new HashSet<>();
        Matcher words=WORD.matcher(question.toLowerCase(Locale.ROOT));
        while(words.find()&&query.size()<48){
            String word=words.group();
            if(!COMMON.contains(word))query.add(word);
        }
        List<Span> spans=new ArrayList<>();
        int start=0,page=0;
        if(source.startsWith("PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: ")){
            Matcher marker=pdfMarkers(source);
            while(marker.find()){
                if(page>0)add(spans,source,start,marker.start(),page,query);
                try{page=Integer.parseInt(marker.group(1));start=marker.end();}
                catch(NumberFormatException invalid){throw new IllegalArgumentException("invalid_pdf_page_marker",invalid);}
            }
        }
        add(spans,source,start,source.length(),page,query);
        if(spans.isEmpty())throw new IllegalArgumentException("selected_document_empty");
        List<Span> ranked=new ArrayList<>(spans);
        ranked.sort(Comparator.comparingInt((Span item)->item.score).reversed().thenComparingInt(item->item.start));
        List<Span> chosen=new ArrayList<>();
        java.util.Map<Span,Integer> costs=new java.util.IdentityHashMap<>();
        long allBytes=0;
        for(Span s:spans){int cost=bytes(source,s);costs.put(s,cost);allBytes+=cost;}
        if(spans.size()<=maxSpans&&allBytes<=byteBudget)return new DocumentEvidence(spans,spans);
        boolean overview=query.isEmpty()||question.toLowerCase(Locale.ROOT).matches(
            "(?s).*(?:summari[sz]|overview|understand|entire document|whole document|résum|compris|ensemble du document).*");
        int relevantLimit=overview?Math.max(1,maxSpans/3):Math.max(1,(maxSpans*2+2)/3);
        Set<Integer> selectedPages=new HashSet<>();int used=0;
        for(Span span:ranked){
            if(span.score<=0||chosen.size()>=relevantLimit)break;
            if(overview&&span.page>0&&selectedPages.contains(span.page))continue;
            int cost=costs.get(span);if(used+cost>byteBudget)continue;
            chosen.add(span);selectedPages.add(span.page);used+=cost;
        }
        // Spread the remaining budget over distinct pages and regions, rather than
        // filling the entire overview with adjacent matches from a single page.
        while(chosen.size()<maxSpans){
            Span best=null;double priority=-1;
            for(Span span:spans){
                if(chosen.contains(span)||used+costs.get(span)>byteBudget)continue;
                double distance=chosen.isEmpty()?1.0-(double)span.start/Math.max(1,source.length()):1.0;
                for(Span other:chosen)distance=Math.min(distance,
                    (double)Math.abs(span.start-other.start)/Math.max(1,source.length()));
                double value=distance+(span.page>0&&!selectedPages.contains(span.page)?2.0:0.0)+
                    (overview?0.0:Math.min(1.0,span.score/8.0));
                if(value>priority){priority=value;best=span;}
            }
            if(best==null)break;
            chosen.add(best);selectedPages.add(best.page);used+=costs.get(best);
        }
        if(chosen.isEmpty())throw new IllegalArgumentException("selected_document_context_too_small");
        chosen.sort(Comparator.comparingInt(span->span.start));
        return new DocumentEvidence(chosen,spans);
    }
    private static int bytes(String source,Span span){
        int n=span.label().getBytes(java.nio.charset.StandardCharsets.UTF_8).length+12;
        for(int i=span.start;i<span.end;){
            int cp=source.codePointAt(i);i+=Character.charCount(cp);
            n+=cp<32?6:cp=='"'||cp==92?2:cp<128?1:cp<2048?2:cp<65536?3:4;
        }
        return n;
    }
    String coverage(){
        return spans.size()+" of "+totalSpans+" text blocks; "+coveredCharacters+" of "+sourceCharacters+
            " extracted text characters"+(totalPages>0?"; "+coveredPages+" of "+totalPages+" text-bearing pages represented":"")+
            (spans.size()==totalSpans?" · complete extracted text":" · partial excerpt coverage");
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
        return "\n\nSource excerpts supplied · "+name+" · "+coverage()+"\n"+String.join(" / ",labels);
    }
}
