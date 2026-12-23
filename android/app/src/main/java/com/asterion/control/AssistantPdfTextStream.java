package com.asterion.control;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;

/** Exact contiguous PDF text transport. The extracted bytes travel through
 * an anonymous file descriptor, not a Binder string. A byte budget belongs
 * to the existing encrypted source store, not to the number of pages. */
final class AssistantPdfTextStream {
    static final int MAX_TEXT_BYTES=ProjectSourceText.LEGACY_PDF_RANGE_BYTES-1024;
    private AssistantPdfTextStream(){}
    private static String hex(byte[] digest){
        StringBuilder out=new StringBuilder(64);
        for(byte b:digest)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    record Receipt(int first,int last,int empty,int bytes,String sha256){}
    static final class Writer{
        private final OutputStream output;
        private final MessageDigest digest;
        private final int first;
        private final String markerToken;
        private int last,empty,bytes;
        private boolean finished;
        Writer(OutputStream output,int first,String markerToken)throws Exception{
            if(output==null||first<1||!validToken(markerToken))throw new IllegalArgumentException("invalid_pdf_range_or_size");
            this.output=output;this.first=first;this.markerToken=markerToken;last=first-1;digest=MessageDigest.getInstance("SHA-256");
        }
        void page(int number,String text)throws Exception{
            if(finished||number<first||number!=(long)last+1||text==null)
                throw new IllegalStateException("invalid_pdf_extraction_receipt");
            boolean blank=text.isBlank();
            java.nio.ByteBuffer encoded=StandardCharsets.UTF_8.newEncoder()
                .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT).onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                .encode(java.nio.CharBuffer.wrap("\n[PDF page "+number+" @"+markerToken+"]\n"+(blank?"[No extractable text on this page]\n":text)));
            byte[] data=new byte[encoded.remaining()];encoded.get(data);
            if(data.length>MAX_TEXT_BYTES-bytes)throw new IllegalArgumentException("pdf_text_budget");
            output.write(data);digest.update(data);bytes+=data.length;last=number;
            if(blank)empty++;
        }
        Receipt finish(int expectedLast)throws Exception{
            if(finished||last!=expectedLast||last<first)throw new IllegalStateException("invalid_pdf_extraction_receipt");
            finished=true;
            if(empty==(long)last-first+1)throw new IllegalArgumentException("no_extractable_text");
            output.flush();
            return new Receipt(first,last,empty,bytes,hex(digest.digest()));
        }
    }
    private static boolean validToken(String token){return token!=null&&token.matches("[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}");}
    /** A service receipt may not silently omit, duplicate or reorder pages.
     * The per-import token is generated after the original is read, so text
     * inside that document cannot masquerade as an extraction page boundary. */
    static void validatePages(byte[] rendered,String token,int first,int last)throws Exception{
        if(!validToken(token)||first<1||last<first)throw new IllegalStateException("invalid_pdf_extraction_receipt");
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
            .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(rendered)).toString();
        var pattern=java.util.regex.Pattern.compile("(?m)^\\[PDF page ([0-9]{1,10}) @"+java.util.regex.Pattern.quote(token)+"\\]$");
        var markers=pattern.matcher(text);long next=first;
        while(markers.find()){
            if(Long.parseLong(markers.group(1))!=next||next>last)throw new SecurityException("invalid_pdf_extraction_receipt");
            next++;
        }
        if(next!=(long)last+1)throw new SecurityException("invalid_pdf_extraction_receipt");
    }
    static byte[] readVerified(InputStream input,int bytes,String expected)throws Exception{
        if(input==null||bytes<1||bytes>MAX_TEXT_BYTES||expected==null||!expected.matches("[0-9a-f]{64}"))
            throw new IllegalStateException("invalid_pdf_extraction_receipt");
        MessageDigest digest=MessageDigest.getInstance("SHA-256");
        ByteArrayOutputStream output=new ByteArrayOutputStream(bytes);
        byte[] buffer=new byte[65536];int total=0;
        for(int n;(n=input.read(buffer))!=-1;){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException();
            if(n<=0)throw new IllegalStateException("invalid_pdf_extraction_receipt");
            if(n>bytes-total)throw new IllegalStateException("invalid_pdf_extraction_receipt");
            digest.update(buffer,0,n);output.write(buffer,0,n);total+=n;
        }
        if(total!=bytes||!expected.equals(hex(digest.digest())))throw new SecurityException("invalid_pdf_extraction_receipt");
        return output.toByteArray();
    }
}
