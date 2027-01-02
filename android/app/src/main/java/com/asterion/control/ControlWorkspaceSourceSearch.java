package com.asterion.control;

import java.util.ArrayList;
import java.util.List;

/** Exact literal search over authenticated original text extents, not a
 * semantic ranker or generated memory. Cursor is an in-process read position.
 * Each candidate start is examined once, including chunk boundaries. */
final class ControlWorkspaceSourceSearch {
    static final int CHUNK=16*1024,SCAN=256*1024,PAGE=16,SOURCE_VISITS=64,CONTEXT=160;
    record Position(int source,int offset){}
    record Hit(int source,int start,int end,int excerptStart,int excerptEnd,String excerpt){}
    record Page(List<Hit> hits,Position next,int scanned){}
    interface Sources {
        int count();
        int length(int source)throws Exception;
        String read(int source,int start,int end)throws Exception;
    }
    static Page page(Sources originals,String literal,Position begin)throws Exception{
        if(literal==null||literal.isEmpty()||literal.length()>4096||begin.source<0||begin.source>originals.count()||begin.offset<0||
            (begin.source==originals.count()&&begin.offset!=0))throw new IllegalArgumentException("Invalid exact workspace search");
        ArrayList<Hit> hits=new ArrayList<>();int source=begin.source,offset=begin.offset,scanned=0,visits=0;
        while(source<originals.count()&&scanned<SCAN&&hits.size()<PAGE&&visits<SOURCE_VISITS){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("Workspace search cancelled");
            int length=originals.length(source);
            if(offset>length)throw new SecurityException("Original source search extent changed");
            int starts=Math.max(0,length-literal.length()+1);
            if(offset>=starts){source++;offset=0;visits++;continue;}
            int count=Math.min(Math.min(CHUNK,SCAN-scanned),starts-offset);
            int end=offset+count;
            // Expand only the read extent, not the set of starts examined.
            String block=originals.read(source,offset,end+literal.length()-1);
            if(block.length()!=count+literal.length()-1)throw new SecurityException("Original source search extent changed");
            int at=0;
            while((at=block.indexOf(literal,at))>=0&&at<count){
                int first=offset+at,last=first+literal.length();
                int left=Math.max(0,first-CONTEXT),right=Math.min(length,last+CONTEXT);
                // Keep excerpt endpoints on UTF-16 code point boundaries.
                if(left>0){String pair=originals.read(source,left-1,left+1);if(Character.isSurrogatePair(pair.charAt(0),pair.charAt(1)))left--;}
                if(right<length){String pair=originals.read(source,right-1,right+1);if(Character.isSurrogatePair(pair.charAt(0),pair.charAt(1)))right++;}
                String excerpt=originals.read(source,left,right);
                if(!literal.equals(excerpt.substring(first-left,last-left)))throw new SecurityException("Original source occurrence changed");
                hits.add(new Hit(source,first,last,left,right,excerpt));
                at++;
                if(hits.size()==PAGE){scanned+=at;return new Page(List.copyOf(hits),new Position(source,offset+at),scanned);}
            }
            scanned+=count;offset=end;
        }
        // Normalize the cursor when the current source has been exhausted.
        while(source<originals.count()&&visits<SOURCE_VISITS){
            if(offset<Math.max(0,originals.length(source)-literal.length()+1))break;
            source++;offset=0;visits++;
        }
        return new Page(List.copyOf(hits),source==originals.count()?null:new Position(source,offset),scanned);
    }
}
