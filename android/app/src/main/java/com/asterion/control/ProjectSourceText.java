package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.charset.CodingErrorAction;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Locale;
import java.util.List;

/** Exact text sources, not OCR, Office extraction or a vector-model substitute. */
final class ProjectSourceText {
    // Java byte arrays/text indices have a representable maximum, not
    // an owner-facing fixed document-size quota. PDF's separate range
    // transport budget is not a limit on the general source store.
    static final int MAX_ARRAY_BYTES=Integer.MAX_VALUE-8;
    static final int LEGACY_PDF_RANGE_BYTES=2*1024*1024;
    private static final long SOURCE_RESERVE=64L<<10;
    static final class ResourceLimit extends IllegalStateException{
        ResourceLimit(String message){super(message);}
    }
    static long availableHeap(){
        Runtime runtime=Runtime.getRuntime();return Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
    }
    static void admitWholeSource(long bytes,long availableHeap){
        if(bytes<1||bytes>MAX_ARRAY_BYTES)throw new IllegalArgumentException("source_extent");
        // Actual text decoding, immutable passages, lexical index and
        // encryption work coexist with the original input on this device.
        long required=Math.addExact(Math.multiplyExact(bytes,6L),SOURCE_RESERVE);
        if(required>availableHeap)throw new ResourceLimit("source_memory_budget: requires "+required+" available bytes");
    }
    static void admitWholeSource(long bytes){admitWholeSource(bytes,availableHeap());}
    static void admitIndex(long bytes){
        if(bytes<1||bytes>MAX_ARRAY_BYTES)throw new IllegalArgumentException("source_index_extent");
        long required=Math.addExact(Math.multiplyExact(bytes,4L),SOURCE_RESERVE);
        if(required>availableHeap())throw new ResourceLimit("source_index_memory_budget: requires "+required+" available bytes");
    }
    static int readBudget(long availableHeap){
        return (int)Math.min(MAX_ARRAY_BYTES-1L,Math.max(0,(availableHeap-SOURCE_RESERVE)/10L));
    }
    static byte[] read(java.io.InputStream input)throws Exception{
        if(input==null)throw new java.io.IOException("no_source_stream");
        int budget=readBudget(availableHeap());
        if(budget<1)throw new ResourceLimit("source_memory_budget");
        byte[] raw=input.readNBytes(budget+1);
        if(raw.length>budget){java.util.Arrays.fill(raw,(byte)0);throw new ResourceLimit("source_memory_budget: original source exceeds currently admitted in-memory input");}
        return raw;
    }
    static boolean validMetadata(int chars,int bytes){return chars>=1&&bytes>=chars&&bytes<=MAX_ARRAY_BYTES;}
    static int maximumPassages(int chars){
        if(chars<1)return 0;
        // Exact passages can adjust by a surrogate pair at either boundary.
        // This is a conservative structural maximum, not a document quota.
        return (int)(1L+(chars-1L)/(CHUNK-OVERLAP-2L));
    }
    /** Estimated resident metadata for the indexed selection strategy.
     * If unavailable, the source owner can stream encrypted passages
     * directly without allocating an ordinal/parameter list. */
    static boolean scanMetadataFits(int chars,long availableHeap){
        return chars>0&&availableHeap>0&&Math.addExact(SOURCE_RESERVE,Math.multiplyExact((long)maximumPassages(chars),128L))<=availableHeap/4;
    }
    /** Storage chunks are character-exact, not sentence-exact. Never pass
     * artificial leading/trailing sentence fragments to native interpretation
     * as if they were complete source assertions. A long unbroken sentence
     * remains unavailable from this bounded passage; explicit full-source
     * review remains a separate path. */
    static int[] completeSentenceSpan(String text,boolean originalStart,boolean originalEnd){
        if(originalStart&&originalEnd)return text.isBlank()?null:new int[]{0,text.length()};
        java.text.BreakIterator sentences=java.text.BreakIterator.getSentenceInstance(Locale.ROOT);
        sentences.setText(text);
        int start=originalStart?0:sentences.following(0);
        int end=originalEnd?text.length():sentences.preceding(text.length());
        if(start==java.text.BreakIterator.DONE||end==java.text.BreakIterator.DONE||start>=end||text.substring(start,end).isBlank())return null;
        return new int[]{start,end};
    }
    private static final int CHUNK=8000,OVERLAP=256;
    final String name,text,digest;
    final int bytes;
    ProjectSourceText(String name,byte[] raw)throws Exception{
        if(raw==null||raw.length<1)throw new IllegalArgumentException("source_size");
        admitWholeSource(raw.length);
        if(name==null||name.isBlank()||name.length()>160||name.codePoints().anyMatch(Character::isISOControl))
            throw new IllegalArgumentException("source_name");
        this.name=name;bytes=raw.length;
        text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
        if(text.isBlank()||text.codePoints().anyMatch(x->Character.isISOControl(x)&&x!=9&&x!=10&&x!=13))
            throw new IllegalArgumentException("source_not_text");
        StringBuilder hash=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(raw))hash.append(String.format(Locale.ROOT,"%02x",b&255));
        digest=hash.toString();
    }
    static final class Passage {
        final int start,end;final String text;
        Passage(int start,int end,String text){this.start=start;this.end=end;this.text=text;}
    }
    private int boundary(int i){
        return i>0&&i<text.length()&&Character.isHighSurrogate(text.charAt(i-1))&&Character.isLowSurrogate(text.charAt(i))?i-1:i;
    }
    List<Passage> passages(){
        List<Passage> out=new ArrayList<>();
        for(int start=0;start<text.length();){
            int end=boundary((int)Math.min((long)text.length(),(long)start+CHUNK));
            out.add(new Passage(start,end,text.substring(start,end)));
            if(end==text.length())break;
            start=boundary(end-OVERLAP);
        }
        return out;
    }
}
