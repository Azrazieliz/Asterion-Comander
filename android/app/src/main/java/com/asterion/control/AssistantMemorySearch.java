package com.asterion.control;

import java.text.Normalizer;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.function.Consumer;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Bounded, exact local memory retrieval. Excerpts always identify the original record and span. */
final class AssistantMemorySearch {
    private static final Pattern WORD=Pattern.compile("[\\p{L}\\p{N}][\\p{L}\\p{M}\\p{N}]*");
    private static final Pattern EAST_ASIAN=Pattern.compile("[\\p{IsHan}\\p{IsHiragana}\\p{IsKatakana}\\p{IsHangul}]+");
    private static final Set<String> COMMON=Set.of("the","and","for","with","that","this","from","have",
        "are","was","what","how","can","you","your","please","does","about","dans","avec","pour",
        "les","des","une","est","que","qui","sur","mon","mes","vos","nous","vous",
        "me","my","it","its","is","be","to","do","did","of","in","on","or","at","by","we","us",
        "ce","du","la","le","un","et","au","aux","de","en","je","tu","il","elle","ils","elles","te","se","moi");
    // Requests about a named subject should search for the subject, not the
    // conversational preamble. Index terms remain unchanged and conservative.
    private static final Pattern LEADING_REQUEST=Pattern.compile(
        "(?iu)^\\s*(?:(?:please\\s+)?(?:can|could|would)\\s+you\\s+)?"+
        "(?:tell\\s+me\\s+about|give\\s+me\\s+(?:information|details)\\s+(?:about|on)|"+
        "what\\s+do\\s+you\\s+know\\s+about)\\s+");
    private static final int LIMIT=4500, PASSAGE=1600, OVERLAP=200;
    static final class Hit {
        final String id,project,source,excerpt;
        final int start,end,length,score;
        final long created;
        Hit(String id,String project,String source,String content,int start,int end,int score,long created){
            this.id=id;this.project=project;this.source=source;this.excerpt=content.substring(start,end);
            this.start=start;this.end=end;this.length=content.length();this.score=score;this.created=created;
        }
        String render(){
            return "Memory ID: "+id+" | Project: "+project+" | Source: "+source+
                " | "+(start==0&&end==length?"Complete record":"Exact excerpt UTF-16 ["+start+","+end+") of "+length)+
                "\n"+excerpt+"\n---\n";
        }
    }
    private final Set<String> query=new HashSet<>();
    private final ArrayList<Hit> best=new ArrayList<>();
    private final boolean nativeScoped; private final long retainedByteBudget; private final int selectedCharacterBudget; private long retainedBytes=0; private boolean deferred=false;
    private static final Comparator<Hit> ORDER=Comparator.comparingInt((Hit h)->h.score).reversed()
        .thenComparing(Comparator.comparingLong((Hit h)->h.created).reversed())
        .thenComparing(h->h.id).thenComparingInt(h->h.start);
    AssistantMemorySearch(String text){this(text,20L*(PASSAGE*2L+512L),LIMIT,false);}
    AssistantMemorySearch(String text,long retainedByteBudget,int selectedCharacterBudget){this(text,retainedByteBudget,selectedCharacterBudget,true);}
    private AssistantMemorySearch(String text,long retainedByteBudget,int selectedCharacterBudget,boolean nativeScoped){
        this.nativeScoped=nativeScoped;this.retainedByteBudget=Math.max(0,retainedByteBudget);this.selectedCharacterBudget=Math.max(0,selectedCharacterBudget);
        terms(LEADING_REQUEST.matcher(text).replaceFirst(""),term->{if(COMMON.contains(term))return;if(nativeScoped||query.size()<128)query.add(term);else deferred=true;});
    }
    boolean deferred(){return deferred;}
    // Keep source metadata bounded by the actual retained ranker working set,
    // not the total number of original records the ranker has ever visited.
    Set<String> retainedIdentities(){HashSet<String> ids=new HashSet<>();for(Hit hit:best)ids.add(hit.id);return ids;}
    private static long retainedCost(Hit h){return 256L+2L*(h.id.length()+h.project.length()+h.source.length()+h.excerpt.length());}
    private void retain(Hit winner){
        long cost=retainedCost(winner);if(cost>retainedByteBudget){deferred=true;return;}best.add(winner);retainedBytes+=cost;best.sort(ORDER);
        while(retainedBytes>retainedByteBudget||!nativeScoped&&best.size()>20){Hit removed=best.remove(best.size()-1);retainedBytes-=retainedCost(removed);deferred=true;}
    }
    boolean empty(){return query.isEmpty();}
    private int score(String value){
        HashSet<String> matched=new HashSet<>();
        terms(value,term->{if(query.contains(term))matched.add(term);});
        return matched.size();
    }
    private static void terms(String value,Consumer<String> accept){
        String normalized=Normalizer.normalize(value,Normalizer.Form.NFKC).toLowerCase(Locale.ROOT);
        Matcher words=WORD.matcher(normalized);
        Matcher runs=EAST_ASIAN.matcher(normalized);
        while(words.find()){
            runs.region(words.start(),words.end());
            int ordinaryStart=words.start();
            while(runs.find()){
                ordinaryTerm(normalized,ordinaryStart,runs.start(),accept);
                int left=runs.start();
                int middle=normalized.offsetByCodePoints(left,1);
                if(middle==runs.end())accept.accept(normalized.substring(left,middle));
                while(middle<runs.end()){
                    int right=normalized.offsetByCodePoints(middle,1);
                    accept.accept(normalized.substring(left,right));
                    left=middle;middle=right;
                }
                ordinaryStart=runs.end();
            }
            ordinaryTerm(normalized,ordinaryStart,words.end(),accept);
        }
    }
    // Index precisely the same overlapping windows as the final exact ranker.
    // Index membership is only a conservative prefilter, never a search result.
    static void indexedTerms(String content,Consumer<String> accept){
        for(int start=0;start<content.length();){
            int end=safeEnd(content,Math.min(content.length(),start+PASSAGE));
            terms(content.substring(start,end),accept);
            if(end==content.length())break;
            start=safeEnd(content,end-OVERLAP);
        }
    }
    /** A single substantial exact source term can identify a named topic
     * even when a natural recall question otherwise contains common words.
     * This is retrieval relevance, never a proof of referent identity. */
    boolean distinctiveExactMatch(String content){
        boolean[] found={false};terms(content,term->{int n=term.codePointCount(0,term.length());if(query.contains(term)&&(n>=6||n>=3&&term.chars().anyMatch(Character::isDigit)))found[0]=true;});return found[0];
    }
    boolean matchesMetadata(String source){return score(source)>0;}
    boolean mightMatch(byte[] filter){
        for(String term:query)if(ProjectSourceIndex.contains(filter,term))return true;
        return false;
    }
    private static void ordinaryTerm(String word,int start,int end,Consumer<String> accept){
        if(word.codePointCount(start,end)>=2)accept.accept(word.substring(start,end));
    }
    private static int safeEnd(String value,int end){
        if(end>0&&end<value.length()&&Character.isHighSurrogate(value.charAt(end-1))
            &&Character.isLowSurrogate(value.charAt(end)))return end-1;
        return end;
    }
    void add(String id,String project,String source,String content,long created,boolean exactProject){
        if(empty()||content.isEmpty())return;
        int meta=score(source);
        Hit winner=null;ArrayList<Hit> independent=new ArrayList<>();
        for(int start=0;start<content.length();){
            int end=safeEnd(content,Math.min(content.length(),start+PASSAGE));
            int matches=score(content.substring(start,end));
            if(matches>0||meta>0){
                int rank=4*matches+2*meta+(exactProject?1:0);
                Hit candidate=new Hit(id,project,source,content,start,end,rank,created);
                if(winner==null||ORDER.compare(candidate,winner)<0)winner=candidate;
                if(nativeScoped&&matches>0){
                    // Preserve independently relevant original passage scopes,
                    // not several overlapping versions of the same words.
                    independent.add(candidate);
                }
            }
            if(end==content.length())break;
            start=safeEnd(content,end-OVERLAP);
        }
        if(nativeScoped&&!independent.isEmpty()){independent.sort(ORDER);ArrayList<Hit> exactScopes=new ArrayList<>();for(Hit hit:independent){boolean overlaps=false;for(Hit prior:exactScopes)if(Math.max(prior.start,hit.start)<Math.min(prior.end,hit.end)){overlaps=true;break;}if(!overlaps){exactScopes.add(hit);retain(hit);}}}
        else if(winner!=null)retain(winner);
    }
    /** The same relevance selection feeds legacy excerpts and native evidence.
     * The selected identities are immutable; the source owner reopens the exact
     * encrypted passages, never treating a generated excerpt as a source. */
    java.util.List<Hit> selectedHits(){
        ArrayList<Hit> selected=new ArrayList<>();int used=0;
        for(Hit hit:best){
            if(!nativeScoped&&selected.size()>=5){deferred=true;break;}
            int size=hit.render().length();
            if(size>selectedCharacterBudget-used){deferred=true;continue;}
            selected.add(hit);used+=size;
        }
        return java.util.List.copyOf(selected);
    }
    String render(){
        StringBuilder out=new StringBuilder();
        for(Hit hit:selectedHits())out.append(hit.render());
        return out.toString();
    }
}
