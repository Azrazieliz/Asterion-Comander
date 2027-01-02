package com.asterion.control;

import java.text.BreakIterator;
import java.time.Instant;
import java.util.*;
import java.util.function.BooleanSupplier;
import java.util.concurrent.CancellationException;

/** Local exact retained-text alignment. No live retrieval, semantic claims
 * or inference that a redacted recorded address proves the same URL. */
final class BrowserResearchRevision {
    private static final long ALIGNMENT_CELLS=250_000;
    private BrowserResearchRevision(){}
    record Capture(String id,String digest,String title,String address,Instant time,String coverage,int bodyStart,String text){
        String provenance(){
            return title+"\nRecorded URL (query/fragment removed): "+address+"\nCaptured UTC: "+time+
                "\nCapture SHA-256: "+digest+"\n"+coverage;
        }
    }
    record Change(int beforeStart,int beforeEnd,String before,int afterStart,int afterEnd,String after){
        String type(){return before.isEmpty()?"Added":after.isEmpty()?"Removed":"Changed";}
    }
    record Comparison(Capture earlier,Capture later,List<Change> changes,boolean groupedAmbiguity){}
    private record Token(int start,int end,String text){}
    private record Pair(int a,int b){}
    private record Window(int a0,int a1,int b0,int b1){}

    static Capture capture(String id,String digest,String raw)throws Exception{
        if(id==null||id.isEmpty()||digest==null||!digest.matches("[a-f0-9]{64}")||!digest.equals(BrowserResearchText.sha(raw)))
            throw new IllegalArgumentException("Capture revision changed");
        int body=BrowserResearchText.validateCapture(raw);
        String[] header=raw.substring(0,body-2).split("\n",-1);
        return new Capture(id,digest,header[2].substring("Title: ".length()),
            header[1].substring("URL (query/fragment removed): ".length()),
            Instant.parse(header[3].substring("Captured UTC: ".length())),header[5],body,raw.substring(body));
    }
    private static void check(BooleanSupplier cancelled){
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
    }
    private static List<Token> tokens(String text){
        BreakIterator iterator=BreakIterator.getWordInstance(Locale.ROOT);
        iterator.setText(text);ArrayList<Token> out=new ArrayList<>();
        for(int start=iterator.first(),end=iterator.next();end!=BreakIterator.DONE;start=end,end=iterator.next())
            out.add(new Token(start,end,text.substring(start,end)));
        return out;
    }
    private static boolean same(List<Token> a,int i,List<Token> b,int j){
        return a.get(i).text.equals(b.get(j).text);
    }
    private static void smallAlign(List<Token> a,List<Token> b,Window window,List<Pair> matches,BooleanSupplier cancelled){
        int n=window.a1-window.a0,m=window.b1-window.b0;
        int[][] score=new int[n+1][m+1];
        for(int i=n-1;i>=0;i--){
            check(cancelled);
            for(int j=m-1;j>=0;j--)
                score[i][j]=same(a,window.a0+i,b,window.b0+j)?1+score[i+1][j+1]:Math.max(score[i+1][j],score[i][j+1]);
        }
        int i=0,j=0;
        while(i<n&&j<m){
            if(same(a,window.a0+i,b,window.b0+j)){
                matches.add(new Pair(window.a0+i,window.b0+j));i++;j++;
            }else if(score[i+1][j]>=score[i][j+1])i++;
            else j++;
        }
    }
    /** Unique equal tokens give exact ordered anchors. Non-unique tokens
     * are handled inside surrounding windows, not guessed as identities. */
    private static List<Pair> anchors(List<Token> a,List<Token> b,Window w){
        Map<String,Integer> uniqueA=new HashMap<>(),uniqueB=new HashMap<>();
        for(int i=w.a0;i<w.a1;i++)if(!a.get(i).text.isBlank())uniqueA.merge(a.get(i).text,i,(old,x)->-1);
        for(int j=w.b0;j<w.b1;j++)if(!b.get(j).text.isBlank())uniqueB.merge(b.get(j).text,j,(old,x)->-1);
        ArrayList<Pair> candidates=new ArrayList<>();
        for(int i=w.a0;i<w.a1;i++){
            String value=a.get(i).text;
            Integer x=uniqueA.get(value),y=uniqueB.get(value);
            if(x!=null&&x==i&&y!=null&&y>=0)candidates.add(new Pair(i,y));
        }
        if(candidates.isEmpty())return candidates;
        int[] tails=new int[candidates.size()],previous=new int[candidates.size()];
        int length=0;
        for(int k=0;k<candidates.size();k++){
            int position=candidates.get(k).b,lo=0,hi=length;
            while(lo<hi){int mid=(lo+hi)>>>1;if(candidates.get(tails[mid]).b<position)lo=mid+1;else hi=mid;}
            previous[k]=lo>0?tails[lo-1]:-1;tails[lo]=k;if(lo==length)length++;
        }
        ArrayList<Pair> result=new ArrayList<>();
        for(int k=tails[length-1];k>=0;k=previous[k])result.add(candidates.get(k));
        Collections.reverse(result);return result;
    }
    static Comparison compare(Capture earlier,Capture later,BooleanSupplier cancelled){
        if(earlier.id.equals(later.id)||earlier.time.isAfter(later.time))throw new IllegalArgumentException("Select earlier then later capture");
        check(cancelled);
        List<Token> a=tokens(earlier.text),b=tokens(later.text);
        ArrayList<Pair> matches=new ArrayList<>();ArrayDeque<Window> pending=new ArrayDeque<>();
        pending.add(new Window(0,a.size(),0,b.size()));boolean grouped=false;
        while(!pending.isEmpty()){
            check(cancelled);
            Window next=pending.removeLast();
            int a0=next.a0,a1=next.a1,b0=next.b0,b1=next.b1;
            while(a0<a1&&b0<b1&&same(a,a0,b,b0))matches.add(new Pair(a0++,b0++));
            while(a0<a1&&b0<b1&&same(a,a1-1,b,b1-1))matches.add(new Pair(--a1,--b1));
            if(a0>=a1||b0>=b1)continue;
            Window inner=new Window(a0,a1,b0,b1);
            if((long)(a1-a0+1)*(b1-b0+1)<=ALIGNMENT_CELLS){
                smallAlign(a,b,inner,matches,cancelled);continue;
            }
            List<Pair> anchors=anchors(a,b,inner);
            if(anchors.isEmpty()){
                // Preserve both complete unmatched regions. A highly
                // repetitive large region need not be subdivided into a
                // speculative minimum edit sequence to expose its changes.
                grouped=true;continue;
            }
            int x=a0,y=b0;
            for(Pair anchor:anchors){
                if(x<anchor.a&&y<anchor.b)pending.add(new Window(x,anchor.a,y,anchor.b));
                matches.add(anchor);x=anchor.a+1;y=anchor.b+1;
            }
            if(x<a1&&y<b1)pending.add(new Window(x,a1,y,b1));
        }
        check(cancelled);
        matches.sort(Comparator.comparingInt(Pair::a));
        ArrayList<Change> changes=new ArrayList<>();
        int before=0,after=0;
        for(Pair p:matches){
            Token old=a.get(p.a),fresh=b.get(p.b);
            if(old.start<before||fresh.start<after||!old.text.equals(fresh.text))
                throw new IllegalStateException("Non-monotonic source alignment");
            append(changes,earlier,later,before,old.start,after,fresh.start);
            before=old.end;after=fresh.end;
        }
        append(changes,earlier,later,before,earlier.text.length(),after,later.text.length());
        return new Comparison(earlier,later,List.copyOf(changes),grouped);
    }
    private static void append(List<Change> out,Capture old,Capture fresh,int a0,int a1,int b0,int b1){
        String before=old.text.substring(a0,a1),after=fresh.text.substring(b0,b1);
        if(!before.equals(after))out.add(new Change(old.bodyStart+a0,old.bodyStart+a1,before,
            fresh.bodyStart+b0,fresh.bodyStart+b1,after));
    }
}
