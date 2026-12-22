package com.asterion.control;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.function.BooleanSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Extractive reading of a single owner-selected revision. No instructions are taken from the text. */
final class DocumentLookup {
    private DocumentLookup(){}
    record Answer(String text,boolean complete){}
    private static final Pattern READ=Pattern.compile(
        "(?iu)^(?:(?:please|can you|could you|would you|peux-tu|pouvez-vous)\\s+){0,3}"+
        "(?:what|which|who|whose|when|where|why|how|does|do|is|are|did|has|was|were|"+
        "find|locate|search|show|quote|read|extract|explain|describe|summari[sz]e|overview|list|"+
        "tell me|give me|look up|compare|pages?|quel(?:le)?s?|qu['’]est|que|qui|quand|où|comment|"+
        "pourquoi|combien|trouve|cherche|montre|cite|lis|décris|résume|résumé|explique)\\b");
    private static final Pattern PAGE=Pattern.compile("(?iu)\\b(?:pages?|p\\.)\\s*(\\d{1,6})\\b");
    private static final Pattern MARK=Pattern.compile("(?m)^\\[PDF page (\\d{1,6})\\]\\r?$");
    private static final Pattern QUOTE=Pattern.compile("\"([^\"\\n]+)\"|«([^»\\n]+)»|“([^”\\n]+)”");
    private static final Pattern TOKEN=Pattern.compile("[\\p{L}\\p{N}]+");
    private static final Pattern END=Pattern.compile("[.!?。！？](?=\\s|$)|[\\r\\n]+");
    private static final Set<String> SKIP=Set.of(
        "a","an","as","at","by","in","of","or","to","on","it","if","and","are","be","can","could","would","you",
        "did","do","does","for","from","have","has","how","please","that","the","these","this","was","what","with",
        "where","which","why","when","who","is","were","your","me","about","say","says","said","mention","mentions",
        "document","file","text","pdf","report","source","attached","selected","according","contains","contain",
        "find","locate","search","look","up","show","quote","read","tell","give","extract","list","explain","describe",
        "overview","summarize","summarise","summary","whole","entire","contents","compare",
        "à","le","la","un","une","du","de","ce","cette","au","les","des","dans","sur","est","et","il","dit","par",
        "l","d","que","qu","qui","quand","où","quel","quels","quelle","quelles","comment","pourquoi","combien",
        "résume","résumé","explique","fichier","texte","trouve","cherche","montre","cite","lis","décris","ceci");
    static boolean requested(String prompt){
        String q=prompt.strip();
        // An exact replacement can itself end in punctuation.
        if(q.matches("(?isu)^(?:replace|rename|change|repair|fix|insert|delete|append|remove|edit|update)\\b.*"))return false;
        return READ.matcher(q).find()||q.endsWith("?")||q.endsWith("？");
    }
    private static final Comparator<DocumentEvidence.Span> BEST=Comparator
        .comparingInt((DocumentEvidence.Span s)->s.score).reversed().thenComparingInt(s->s.start);
    static Answer read(String source,String question,BooleanSupplier cancelled)throws InterruptedException{
        String q=question.strip();
        Matcher quotes=QUOTE.matcher(q);
        List<String> phrases=new ArrayList<>();
        while(quotes.find()){
            String value=q.substring(quotes.start()+1,quotes.end()-1).strip();
            if(value.isEmpty()||value.length()>300||phrases.size()>=8)
                return new Answer("Use up to eight short quoted phrases.",false);
            phrases.add(value.toLowerCase(Locale.ROOT));
        }
        String unquoted=quotes.replaceAll(" ");
        Matcher page=PAGE.matcher(unquoted);
        int requestedPage=-1;
        if(page.find()){
            requestedPage=Integer.parseInt(page.group(1));
            String tail=unquoted.substring(page.end()).stripLeading();
            if(requestedPage<1||page.find()||tail.matches("(?isu)^(?:[-–—,]|to|through|and|à|et)\\s*\\d.*"))
                return new Answer("Choose a single page for this search.",false);
        }
        Matcher words=TOKEN.matcher(page.replaceAll(" ").toLowerCase(Locale.ROOT));
        Set<String> terms=new HashSet<>();
        while(words.find()){
            if(!SKIP.contains(words.group()))terms.add(words.group());
            if(terms.size()>48)return new Answer("Narrow the search to 48 terms or fewer.",false);
        }
        boolean pdf=source.startsWith("PDF text extraction (not image or OCR analysis)\nOriginal PDF SHA-256: ");
        if(requestedPage>0&&!pdf)return new Answer("This source has no PDF page references.",false);
        if(terms.isEmpty()&&phrases.isEmpty()&&requestedPage<0){
            if(!q.toLowerCase(Locale.ROOT).matches("(?s).*(?:summari[sz]e|summary|overview|explain|describe|résum|explique|décris|read|contents|about).*"))
                return new Answer("Give a search term, a quoted phrase or a page number.",false);
            DocumentEvidence selected=DocumentEvidence.select(source,q,3600,5);
            return new Answer("Selected passages · "+selected.coverage()+"\n\n"+selected.excerpts(source),false);
        }
        List<DocumentEvidence.Span> hits=new ArrayList<>();
        Matcher markers=MARK.matcher(source);
        int start=0,number=0;
        if(pdf){
            if(!markers.find())return new Answer("PDF page references are missing.",false);
            number=Integer.parseInt(markers.group(1));start=markers.end();
        }
        boolean foundPage=false;
        while(true){
            if(cancelled.getAsBoolean())throw new InterruptedException();
            boolean more=pdf&&markers.find();
            int end=more?markers.start():source.length();
            if(requestedPage<0||number==requestedPage){
                foundPage=true;
                scan(source,start,end,number,terms,phrases,hits,cancelled);
            }
            if(!more)break;
            number=Integer.parseInt(markers.group(1));start=markers.end();
        }
        if(!foundPage)return new Answer("This page is outside the imported text.",false);
        if(hits.isEmpty())return new Answer("No matching passage in the selected text.",false);
        boolean literal=!phrases.isEmpty();
        StringBuilder out=new StringBuilder(literal?"Matching quotations":"Closest text passages");
        for(var hit:hits)out.append("\n\n[").append(hit.label()).append("]\n").append(source,hit.start,hit.end);
        boolean lookup=q.toLowerCase(Locale.ROOT).matches("(?s)^(?:find|locate|quote|trouve|cherche|cite)\\b.*");
        return new Answer(out.toString(),lookup&&(literal||!terms.isEmpty())&&hits.get(0).score==terms.size());
    }
    private static void scan(String source,int from,int end,int page,Set<String> terms,List<String> phrases,
                             List<DocumentEvidence.Span> hits,BooleanSupplier cancelled)throws InterruptedException{
        Matcher boundary=END.matcher(source).region(from,end);
        int overlap=0;
        for(String phrase:phrases)overlap=Math.max(overlap,phrase.length());
        for(String term:terms)overlap=Math.max(overlap,Math.min(300,term.length()));
        while(from<end){
            if(cancelled.getAsBoolean())throw new InterruptedException();
            int stop=boundary.find()?boundary.end():end;
            while(from<stop){
                while(from<stop&&Character.isWhitespace(source.charAt(from)))from++;
                if(from==stop)break;
                if(cancelled.getAsBoolean())throw new InterruptedException();
                int next=Math.min(stop,from+800);
                if(next<stop&&Character.isLowSurrogate(source.charAt(next)))next--;
                int limit=next;
                while(limit>from&&Character.isWhitespace(source.charAt(limit-1)))limit--;
                String line=source.substring(from,limit).toLowerCase(Locale.ROOT);
                if(!line.equals("[no extractable text on this page]")&&phrases.stream().allMatch(line::contains)){
                    Matcher words=TOKEN.matcher(line);
                    Set<String> seen=new HashSet<>();
                    while(words.find())if(terms.contains(words.group()))seen.add(words.group());
                    int score=seen.size();
                    if((score>0||terms.isEmpty()||!phrases.isEmpty())&&(hits.size()<3||hits.get(2).score<score)){
                        int previous=-1;
                        for(int i=0;i<hits.size();i++)if(hits.get(i).end>from){previous=i;break;}
                        if(previous<0||hits.get(previous).score<score){
                            if(previous>=0)hits.remove(previous);
                            hits.add(new DocumentEvidence.Span(from,limit,page,score));hits.sort(BEST);
                        }
                        if(hits.size()>3)hits.remove(3);
                    }
                }
                // Keep a phrase intact when a long paragraph needs multiple windows.
                from=next==stop?next:next-overlap;
                if(from<stop&&Character.isLowSurrogate(source.charAt(from)))from--;
            }
        }
    }
}
