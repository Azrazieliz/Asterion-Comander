package com.asterion.control;

import java.nio.charset.StandardCharsets;

/** Minimal contiguous owner edit at complete Unicode code-point boundaries.
 * Native verifies original UTF-8 byte offsets and the exact expected span. */
final class AssistantTextPatch {
    static final int MAX_BYTES=256*1024;
    record Patch(int start,int end,String expected,String replacement){}
    private AssistantTextPatch(){}
    static byte[] utf8(String value){
        if(value==null||value.indexOf(0)>=0||!StandardCharsets.UTF_8.newEncoder().canEncode(value))
            throw new IllegalArgumentException("Invalid UTF-8 text");
        byte[] raw=value.getBytes(StandardCharsets.UTF_8);
        if(raw.length==0||raw.length>MAX_BYTES)throw new IllegalArgumentException("Text artifact byte extent");
        return raw;
    }
    static Patch between(String source,String edited){
        utf8(source);utf8(edited);
        if(source.equals(edited))throw new IllegalArgumentException("No text changes");
        int first=0;
        while(first<source.length()&&first<edited.length()){
            int a=source.codePointAt(first),b=edited.codePointAt(first);
            if(a!=b)break;first+=Character.charCount(a);
        }
        int a=source.length(),b=edited.length();
        while(a>first&&b>first){
            int x=source.codePointBefore(a),y=edited.codePointBefore(b);
            if(x!=y)break;
            int width=Character.charCount(x);
            if(a-width<first||b-width<first)break;
            a-=width;b-=width;
        }
        int start=source.substring(0,first).getBytes(StandardCharsets.UTF_8).length;
        String old=source.substring(first,a),replacement=edited.substring(first,b);
        return new Patch(start,start+old.getBytes(StandardCharsets.UTF_8).length,old,replacement);
    }
}
