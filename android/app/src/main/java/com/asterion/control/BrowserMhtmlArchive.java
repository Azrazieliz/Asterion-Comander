package com.asterion.control;

import java.io.ByteArrayOutputStream;
import java.io.BufferedInputStream;
import java.io.InputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.LinkOption;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.function.BooleanSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Verify the native WebView archive's document identity, complete MIME
 * envelope and actual captured bytes before an owner chooses its export. */
final class BrowserMhtmlArchive {
    private static final int HEADER_LIMIT=128*1024;
    private static final Pattern BOUNDARY=Pattern.compile("(?i)(?:^|;)\\s*boundary\\s*=\\s*(?:\"([^\"]+)\"|([^;\\s]+))");
    private BrowserMhtmlArchive(){}
    record Capture(File file,BrowserDownloadContract.DestinationEvidence evidence){}

    static Capture verify(File expected,String returned,String original,BooleanSupplier cancelled)throws IOException{
        if(returned==null||!expected.getCanonicalFile().equals(new File(returned).getCanonicalFile())||
            !Files.isRegularFile(expected.toPath(),LinkOption.NOFOLLOW_LINKS)||expected.length()==0)
            throw new IOException("Native archive file not confirmed");
        long length=expected.length();
        String boundary;
        try(InputStream source=new BufferedInputStream(new FileInputStream(expected))){
            Map<String,String> headers=readHeaders(source);
            String location=headers.get("snapshot-content-location");
            // Blink records the top-level document in this MIME header. A
            // fragment can be omitted from the snapshot's network-document URL.
            if(!BrowserNavigationPolicy.sameDocument(original,location)&&
                !(BrowserNavigationPolicy.fragmentOnlyNavigation(location,original)&&original.indexOf('#')>=0&&location.indexOf('#')<0))
                throw new IOException("Archive source did not match the reviewed page");
            String type=headers.get("content-type");
            if(type==null||!type.toLowerCase(Locale.ROOT).matches("(?s)^multipart/related\\s*;.*"))
                throw new IOException("Invalid MHTML container");
            Matcher match=BOUNDARY.matcher(type);
            if(!match.find())throw new IOException("Missing MIME boundary");
            boundary=match.group(1)!=null?match.group(1):match.group(2);
            if(boundary.isEmpty()||boundary.length()>70||!boundary.chars().allMatch(c->c>=32&&c<=126))
                throw new IOException("Invalid MIME boundary");
            // Blink emits a CRLF followed by the first real resource
            // boundary. A header+footer alone is not an offline page.
            String opening=readBoundaryLine(source);
            if(opening.isEmpty())opening=readBoundaryLine(source);
            if(!("--"+boundary).equals(opening))throw new IOException("Missing archived resource");
            Map<String,String> part=readHeaders(source);
            if(part.get("content-type")==null)throw new IOException("Missing archived resource type");
            String bodyPrefix=new String(source.readNBytes(boundary.length()+8),StandardCharsets.ISO_8859_1).stripLeading();
            if(bodyPrefix.isEmpty()||bodyPrefix.startsWith("--"+boundary))throw new IOException("Empty archived resource");
        }
        try(RandomAccessFile source=new RandomAccessFile(expected,"r")){
            int count=(int)Math.min(source.length(),4096);
            byte[] tail=new byte[count];source.seek(source.length()-count);source.readFully(tail);
            String end=new String(tail,StandardCharsets.ISO_8859_1).stripTrailing();
            if(!end.endsWith("\n--"+boundary+"--"))throw new IOException("Archive has no complete MIME terminator");
        }
        try(FileInputStream source=new FileInputStream(expected)){
            return new Capture(expected,BrowserDownloadContract.readDestination(source,length,cancelled));
        }
    }

    private static String readBoundaryLine(InputStream source)throws IOException{
        ByteArrayOutputStream bytes=new ByteArrayOutputStream();
        while(bytes.size()<128){
            int c=source.read();
            if(c<0)throw new IOException("Incomplete archive boundary");
            if(c=='\n')return new String(bytes.toByteArray(),StandardCharsets.US_ASCII).stripTrailing();
            bytes.write(c);
        }
        throw new IOException("Invalid archive boundary line");
    }

    private static Map<String,String> readHeaders(InputStream input)throws IOException{
        ByteArrayOutputStream bytes=new ByteArrayOutputStream(4096);
        int a=-1,b=-1,c=-1;
        while(bytes.size()<HEADER_LIMIT){
            int d=input.read();
            if(d<0)throw new IOException("Incomplete archive headers");
            bytes.write(d);
            if(a=='\r'&&b=='\n'&&c=='\r'&&d=='\n'||c=='\n'&&d=='\n'){
                Map<String,String> headers=new HashMap<>();
                String key=null;
                for(String line:new String(bytes.toByteArray(),StandardCharsets.UTF_8).split("\\r?\\n")){
                    if(line.isEmpty())break;
                    if(line.startsWith(" ")||line.startsWith("\t")){
                        if(key==null)throw new IOException("Invalid folded archive header");
                        headers.put(key,headers.get(key)+" "+line.strip());continue;
                    }
                    int colon=line.indexOf(':');
                    if(colon<=0)throw new IOException("Invalid archive header");
                    key=line.substring(0,colon).toLowerCase(Locale.ROOT);
                    if(headers.containsKey(key))throw new IOException("Duplicate archive header");
                    headers.put(key,line.substring(colon+1).strip());
                }
                return headers;
            }
            a=b;b=c;c=d;
        }
        throw new IOException("Archive headers exceeded validation allowance");
    }
}
