package com.asterion.control;

import java.nio.ByteBuffer;
import java.util.ArrayList;
import java.util.Base64;
import java.util.List;

/**
 * Compact conservative lexical prefilter for exact encrypted source passages.
 * Entire index is AES-GCM encrypted in the existing memory database. Hash bits
 * are never stored in plaintext or exposed to the bridge. False positives are
 * possible; every candidate is decrypted and scored using the original ranker.
 * Identical Unicode normalization and window boundaries prevent false negatives.
 */
final class ProjectSourceIndex {
    static final int FILTER_BYTES=1024;
    private static final int MAGIC=0x41505331,ENTRY_BYTES=8+FILTER_BYTES;
    static final class Entry {
        final int start,end;final byte[] bits;
        Entry(int start,int end,byte[] bits){this.start=start;this.end=end;this.bits=bits;}
    }
    private final List<Entry> entries;
    private ProjectSourceIndex(List<Entry> entries){this.entries=List.copyOf(entries);}
    private static long hash(String term){
        long h=0xcbf29ce484222325L;
        for(int i=0;i<term.length();i++){h^=term.charAt(i);h*=0x100000001b3L;}
        h^=h>>>33;h*=0xff51afd7ed558ccdL;h^=h>>>33;
        h*=0xc4ceb9fe1a85ec53L;return h^(h>>>33);
    }
    private static int position(long h,int i){
        int base=(int)h,step=((int)(h>>>32))|1;
        return (base+i*step)&(FILTER_BYTES*8-1);
    }
    private static void insert(byte[] bits,String term){
        long h=hash(term);
        for(int i=0;i<4;i++){int p=position(h,i);bits[p>>>3]|=(byte)(1<<(p&7));}
    }
    /** Conservative union for same-project history, stored only in authenticated encrypted indexes.
     * Exact source terms are never retained in the prefilter; the original
     * message is reopened and ranked whenever any indexed term could match. */
    static void unionHistoryTerms(byte[] bits,String content){
        if(bits.length!=FILTER_BYTES)throw new IllegalArgumentException("source_index_filter_length");
        AssistantMemorySearch.indexedTerms(content,term->insert(bits,term));
    }
    static boolean contains(byte[] bits,String term){
        if(bits.length!=FILTER_BYTES)throw new IllegalArgumentException("source_index_filter_length");
        long h=hash(term);
        for(int i=0;i<4;i++){int p=position(h,i);if((bits[p>>>3]&(1<<(p&7)))==0)return false;}
        return true;
    }
    static ProjectSourceIndex build(List<ProjectSourceText.Passage> passages,int chars){
        try{return build(passages,chars,()->false);}
        catch(InterruptedException impossible){throw new AssertionError(impossible);}
    }
    static ProjectSourceIndex build(List<ProjectSourceText.Passage> passages,int chars,java.util.function.BooleanSupplier cancelled)throws InterruptedException{
        if(passages.isEmpty()||passages.size()>ProjectSourceText.maximumPassages(chars))throw new IllegalArgumentException("source_index_count");
        ProjectSourceText.admitIndex(8L+(long)passages.size()*ENTRY_BYTES);
        ArrayList<Entry> entries=new ArrayList<>();
        for(ProjectSourceText.Passage p:passages){
            if(cancelled.getAsBoolean())throw new InterruptedException("source_index_cancelled");
            if(p.text.length()!=p.end-p.start)throw new IllegalArgumentException("source_index_span");
            byte[] bits=new byte[FILTER_BYTES];
            AssistantMemorySearch.indexedTerms(p.text,term->insert(bits,term));
            entries.add(new Entry(p.start,p.end,bits));
        }
        if(cancelled.getAsBoolean())throw new InterruptedException("source_index_cancelled");
        validate(entries,chars);
        return new ProjectSourceIndex(entries);
    }
    private static void validate(List<Entry> entries,int chars){
        if(chars<1||entries.isEmpty()||entries.size()>ProjectSourceText.maximumPassages(chars))
            throw new IllegalArgumentException("source_index_size");
        int previousStart=-1,previousEnd=0;
        for(Entry entry:entries){
            if(entry.start<=previousStart||entry.start>previousEnd||entry.end<=previousEnd||
                entry.end>chars||entry.bits.length!=FILTER_BYTES)
                throw new IllegalArgumentException("source_index_span");
            previousStart=entry.start;previousEnd=entry.end;
        }
        if(previousEnd!=chars)throw new IllegalArgumentException("source_index_incomplete");
    }
    String encode(){
        long extent=8L+(long)entries.size()*ENTRY_BYTES;ProjectSourceText.admitIndex(extent);
        ByteBuffer out=ByteBuffer.allocate(Math.toIntExact(extent));
        out.putInt(MAGIC).putInt(entries.size());
        for(Entry e:entries)out.putInt(e.start).putInt(e.end).put(e.bits);
        return Base64.getEncoder().encodeToString(out.array());
    }
    static ProjectSourceIndex decode(String value,int chars){
        long maximum=8L+(long)ProjectSourceText.maximumPassages(chars)*ENTRY_BYTES;
        if(chars<1||value.length()>4L*((maximum+2)/3))throw new IllegalArgumentException("source_index_span_extent");
        ProjectSourceText.admitIndex(value.length());
        byte[] raw=Base64.getDecoder().decode(value);
        try{
            if(raw.length<8)throw new IllegalArgumentException("source_index_header");
            ByteBuffer in=ByteBuffer.wrap(raw);
            if(in.getInt()!=MAGIC)throw new IllegalArgumentException("source_index_version");
            int count=in.getInt();
            if(count<1||count>ProjectSourceText.maximumPassages(chars)||in.remaining()!=(long)count*ENTRY_BYTES)
                throw new IllegalArgumentException("source_index_count");
            ArrayList<Entry> entries=new ArrayList<>(count);
            for(int i=0;i<count;i++){
                int start=in.getInt(),end=in.getInt();byte[] bits=new byte[FILTER_BYTES];in.get(bits);
                entries.add(new Entry(start,end,bits));
            }
            validate(entries,chars);
            return new ProjectSourceIndex(entries);
        }finally{java.util.Arrays.fill(raw,(byte)0);}
    }
    /** Work around the platform SQLite bind-variable ceiling per query,
     * without capping the total number of exact selected passages. */
    record QueryBatch(String placeholders,String[] parameters,int next){}
    static QueryBatch queryBatch(List<String> selected,int start){
        if(selected==null||start<1||start>=selected.size())throw new IllegalArgumentException("source_query_cursor");
        int count=Math.min(900,selected.size()-start);
        String[] args=new String[count+1];args[0]=selected.get(0);
        for(int i=0;i<count;i++)args[i+1]=selected.get(start+i);
        return new QueryBatch(String.join(",",java.util.Collections.nCopies(count,"?")),args,start+count);
    }
    int size(){return entries.size();}
    boolean matches(int ordinal,int start,int end){
        return ordinal>=0&&ordinal<entries.size()&&entries.get(ordinal).start==start&&entries.get(ordinal).end==end;
    }
    boolean mightMatch(int ordinal,AssistantMemorySearch search){
        return search.mightMatch(entries.get(ordinal).bits);
    }
}
