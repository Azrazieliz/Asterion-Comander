package com.asterion.control;

/** Exact bounded overlap reconciliation of already authenticated passages. */
final class ControlWorkspacePassageJoin {
    private ControlWorkspacePassageJoin(){}
    static void append(StringBuilder out,int lo,int hi,int start,int end,String part){
        if(lo<0||hi<lo||start<0||end<=start||part.length()!=end-start||out.length()>hi-lo)
            throw new SecurityException("Invalid exact passage extent");
        int a=Math.max(start,lo),b=Math.min(end,hi),covered=lo+out.length();
        if(a>=b||a>covered)throw new SecurityException("Missing original passage coverage");
        int overlap=Math.min(b,covered)-a;
        if(overlap>0&&!part.regionMatches(a-start,out.substring(a-lo,a-lo+overlap),0,overlap))
            throw new SecurityException("Original passage overlap changed");
        if(b>covered)out.append(part,covered-start,b-start);
    }
}
