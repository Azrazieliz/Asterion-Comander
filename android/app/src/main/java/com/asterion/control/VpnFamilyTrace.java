package com.asterion.control;

import android.net.Network;
import android.os.SystemClock;
import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.FilterInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.Inet6Address;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.net.SocketTimeoutException;
import java.nio.charset.StandardCharsets;
import java.util.Locale;
import javax.net.ssl.SNIHostName;
import javax.net.ssl.SSLParameters;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.SSLSocketFactory;

/** One family-specific, credential-free Cloudflare trace on the exact selected Android network. */
final class VpnFamilyTrace {
    private static final String HOST="www.cloudflare.com";
    private static final int BODY_LIMIT=4096, HEADER_LIMIT=8192, WINDOW_MS=5500;
    private static final byte[] REQUEST=("GET /cdn-cgi/trace HTTP/1.1\r\nHost: "+HOST+
        "\r\nAccept: text/plain\r\nAccept-Encoding: identity\r\nConnection: close\r\n\r\n").getBytes(StandardCharsets.US_ASCII);
    private VpnFamilyTrace(){}
    static String hostname(){return HOST;}

    static String observe(Network network,InetAddress[] addresses,boolean ipv6,String expected){
        if(expected.isEmpty())return "";
        long deadline=SystemClock.elapsedRealtime()+WINDOW_MS;
        int tried=0;
        for(InetAddress address:addresses){
            if((address instanceof Inet6Address)!=ipv6||++tried>2)continue;
            try(Socket tcp=network.getSocketFactory().createSocket()){
                tcp.connect(new InetSocketAddress(address,443),Math.min(2500,remaining(deadline)));
                SSLSocketFactory factory=(SSLSocketFactory)SSLSocketFactory.getDefault();
                try(SSLSocket tls=(SSLSocket)factory.createSocket(tcp,HOST,443,true)){
                    SSLParameters parameters=tls.getSSLParameters();
                    parameters.setEndpointIdentificationAlgorithm("HTTPS");
                    parameters.setServerNames(java.util.List.of(new SNIHostName(HOST)));
                    tls.setSSLParameters(parameters);
                    tls.setSoTimeout(remaining(deadline));tls.startHandshake();
                    tls.getOutputStream().write(REQUEST);tls.getOutputStream().flush();
                    InputStream payload=new BufferedInputStream(new FilterInputStream(tls.getInputStream()){
                        @Override public int read()throws IOException{tls.setSoTimeout(remaining(deadline));return in.read();}
                        @Override public int read(byte[] b,int at,int len)throws IOException{
                            tls.setSoTimeout(remaining(deadline));return in.read(b,at,len);
                        }
                    });
                    String[] trace=VpnEvidencePolicy.traceObservation(readResponse(payload));
                    if(expected.equals(trace[0]))return trace[1];
                }
            }catch(IOException|RuntimeException unavailable){
                if(SystemClock.elapsedRealtime()>=deadline||Thread.currentThread().isInterrupted())break;
            }
        }
        return "";
    }

    private static int remaining(long deadline)throws SocketTimeoutException{
        long left=deadline-SystemClock.elapsedRealtime();
        if(left<=0||Thread.currentThread().isInterrupted())throw new SocketTimeoutException("Country observation expired");
        return (int)left;
    }
    private static String line(InputStream in,int max)throws IOException{
        ByteArrayOutputStream ascii=new ByteArrayOutputStream();
        while(ascii.size()<max){
            int next=in.read();
            if(next=='\r'){
                if(in.read()!='\n')throw new IOException("Malformed trace");
                return ascii.toString("US-ASCII");
            }
            if(next<0||next=='\n'||next>126||(next<32&&next!='\t'))throw new IOException("Malformed trace");
            ascii.write(next);
        }
        throw new IOException("Trace line exceeds limit");
    }
    static String readResponse(InputStream in)throws IOException{
        String status=line(in,256);
        if(!status.matches("HTTP/1\\.[01] 200(?: .*)?"))throw new IOException("Trace HTTP status is not 200");
        int headerBytes=status.length()+2,length=-1;
        boolean chunked=false,seenEncoding=false;
        for(;;){
            String header=line(in,1024);headerBytes+=header.length()+2;
            if(headerBytes>HEADER_LIMIT)throw new IOException("Trace headers exceed limit");
            if(header.isEmpty())break;
            int colon=header.indexOf(':');
            if(colon<1)throw new IOException("Malformed trace header");
            String key=header.substring(0,colon).toLowerCase(Locale.ROOT);
            String value=header.substring(colon+1).strip();
            if("content-length".equals(key)){
                if(length>=0||!value.matches("[0-9]{1,6}"))throw new IOException("Invalid trace length");
                length=Integer.parseInt(value);
                if(length>BODY_LIMIT)throw new IOException("Trace body exceeds limit");
            }else if("transfer-encoding".equals(key)){
                if(chunked||!"chunked".equalsIgnoreCase(value))throw new IOException("Unsupported trace transfer coding");
                chunked=true;
            }else if("content-encoding".equals(key)){
                if(seenEncoding||!"identity".equalsIgnoreCase(value))throw new IOException("Unsupported trace body encoding");
                seenEncoding=true;
            }
        }
        if(chunked&&length>=0)throw new IOException("Ambiguous trace extent");
        if(!chunked){
            byte[] body=in.readNBytes(length>=0?length:BODY_LIMIT+1);
            if(body.length>BODY_LIMIT||(length>=0&&body.length!=length))throw new IOException("Incomplete or oversized trace");
            return new String(body,StandardCharsets.UTF_8);
        }
        ByteArrayOutputStream body=new ByteArrayOutputStream();
        for(int parts=0;parts<96;parts++){
            String size=line(in,128).split(";",2)[0];
            if(!size.matches("[a-fA-F0-9]{1,4}"))throw new IOException("Invalid trace chunk");
            int count=Integer.parseInt(size,16);
            if(count==0){
                int trailers=0;
                for(;;){
                    String trailer=line(in,1024);trailers+=2+trailer.length();
                    if(trailers>HEADER_LIMIT)throw new IOException("Trace trailers exceed limit");
                    if(trailer.isEmpty())return body.toString("UTF-8");
                    if(trailer.indexOf(':')<1)throw new IOException("Malformed trace trailer");
                }
            }
            if(count>BODY_LIMIT-body.size())throw new IOException("Trace chunk exceeds limit");
            byte[] bytes=in.readNBytes(count);
            if(bytes.length!=count||in.read()!='\r'||in.read()!='\n')throw new IOException("Incomplete trace chunk");
            body.write(bytes,0,bytes.length);
        }
        throw new IOException("Too many trace chunks");
    }
}
