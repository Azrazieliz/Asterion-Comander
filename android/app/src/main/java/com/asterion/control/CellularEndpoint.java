package com.asterion.control;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.util.Base64;
import org.json.JSONObject;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.IOException;
import java.net.Inet6Address;
import java.net.InetAddress;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.cert.CertificateException;
import java.security.cert.CertificateFactory;
import java.security.cert.X509Certificate;
import java.util.ArrayList;
import java.util.Collection;
import java.util.List;
import java.util.Locale;
import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLSocketFactory;
import javax.net.ssl.TrustManager;
import javax.net.ssl.X509TrustManager;

/** Cellular route and TLS identity supplied by the owner-signed application. */
final class CellularEndpoint {
  private static final String ASSET="control-cellular-endpoint.json";
  final String host;
  final int port;
  final SSLSocketFactory factory;
  final boolean literal,ipv4;
  private CellularEndpoint(String host,int port,SSLSocketFactory factory,boolean literal,boolean ipv4){
    this.host=host;this.port=port;this.factory=factory;this.literal=literal;this.ipv4=ipv4;
  }
  static boolean isCellular(ConnectivityManager manager,Network network){
    NetworkCapabilities c=manager==null||network==null?null:manager.getNetworkCapabilities(network);
    return c!=null&&c.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)
      &&!c.hasTransport(NetworkCapabilities.TRANSPORT_WIFI);
  }

  String authority(){
    return (literal?"["+host+"]":host)+":"+port;
  }

  List<InetAddress> addresses(Network network)throws IOException{
    List<InetAddress> addresses=new ArrayList<>();
    for(InetAddress address:network.getAllByName(host)){
      if((globalV6(address)||ipv4&&address instanceof java.net.Inet4Address&&
          !VpnEvidencePolicy.observedPublicAddress(address.getHostAddress(),false).isEmpty())&&
          !addresses.contains(address))addresses.add(address);
    }
    if(addresses.isEmpty())throw new IOException("Owner endpoint has no enabled public address");
    return addresses;
  }

  private static boolean globalV6(InetAddress address){
    byte[] bytes=address.getAddress();
    return address instanceof Inet6Address&&(bytes[0]&0xe0)==0x20
      &&!(bytes[0]==0x20&&bytes[1]==0x01&&bytes[2]==0x0d&&(bytes[3]&0xff)==0xb8);
  }

  private static String ownerName(String host)throws IOException{
    String name=host.toLowerCase(Locale.ROOT);
    String[] labels=name.split("\\.",-1);
    if(name.length()>253||labels.length<2||!labels[labels.length-1].matches("[a-z]+"))
      throw new IOException("Invalid owner DNS name");
    for(String label:labels){
      if(!label.matches("[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?"))
        throw new IOException("Invalid owner DNS name");
    }
    return name;
  }

  static CellularEndpoint load(Context owner)throws Exception{
    byte[] bytes;
    try(InputStream in=owner.getAssets().open(ASSET)){
      ByteArrayOutputStream out=new ByteArrayOutputStream();
      byte[] buf=new byte[2048];int count;
      while((count=in.read(buf))!=-1){
        if(out.size()+count>16384)throw new IOException("Cellular endpoint configuration too large");
        out.write(buf,0,count);
      }
      bytes=out.toByteArray();
    }catch(IOException e){throw new IOException("Self-hosted cellular endpoint not provisioned",e);}
    JSONObject cfg=new JSONObject(new String(bytes,StandardCharsets.UTF_8));
    int version=cfg.getInt("version");
    boolean literal=version==1;
    Object ipv4Value=cfg.opt("allow_ipv4");
    if(cfg.has("allow_ipv4")&&!(ipv4Value instanceof Boolean))
      throw new IOException("Invalid owner IPv4 permission");
    boolean ipv4=Boolean.TRUE.equals(ipv4Value);
    if(ipv4&&version!=2)throw new IOException("Owner IPv4 permission requires a DNS identity");
    String host;
    InetAddress ip=null;
    if(literal){
      host=cfg.getString("ipv6");
      if(host.length()>45||!host.matches("[0-9a-fA-F:]+")||!host.contains(":"))
        throw new IOException("Invalid owner IPv6 endpoint");
      ip=InetAddress.getByName(host);
      if(!globalV6(ip))throw new IOException("Cellular endpoint must be a global IPv6 address");
    }else if(version==2){
      host=ownerName(cfg.getString("hostname"));
    }else{
      throw new IOException("Unsupported cellular endpoint configuration");
    }
    int port=cfg.getInt("port");
    if(port!=8996)throw new IOException("Invalid cellular endpoint port");
    byte[] encoded=Base64.decode(cfg.getString("certificate_der_b64"),Base64.DEFAULT);
    if(encoded.length>8192)throw new IOException("Invalid cellular certificate size");
    X509Certificate pinned=(X509Certificate)CertificateFactory.getInstance("X.509")
      .generateCertificate(new ByteArrayInputStream(encoded));
    pinned.checkValidity();
    pinned.verify(pinned.getPublicKey());
    if(pinned.getBasicConstraints()!=-1)throw new CertificateException("Unexpected cellular CA certificate");
    boolean match=false;
    Collection<List<?>> names=pinned.getSubjectAlternativeNames();
    if(names!=null)for(List<?> name:names){
      if(name.size()<2||!(name.get(1) instanceof String))continue;
      String value=(String)name.get(1);
      if(literal&&Integer.valueOf(7).equals(name.get(0))&&value.matches("[0-9a-fA-F:]+")
        &&ip.equals(InetAddress.getByName(value)))match=true;
      if(!literal&&Integer.valueOf(2).equals(name.get(0))&&host.equalsIgnoreCase(value))match=true;
    }
    if(!match)throw new CertificateException("Cellular certificate endpoint mismatch");
    X509TrustManager trust=new X509TrustManager(){
      @Override public X509Certificate[] getAcceptedIssuers(){return new X509Certificate[]{pinned};}
      @Override public void checkClientTrusted(X509Certificate[] chain,String type)throws CertificateException{
        throw new CertificateException("Client trust is not supported");
      }
      @Override public void checkServerTrusted(X509Certificate[] chain,String type)throws CertificateException{
        if(chain==null||chain.length!=1||!MessageDigest.isEqual(pinned.getEncoded(),chain[0].getEncoded()))
          throw new CertificateException("Owner cellular certificate pin mismatch");
        chain[0].checkValidity();
      }
    };
    SSLContext tls=SSLContext.getInstance("TLS");
    tls.init(null,new TrustManager[]{trust},null);
    return new CellularEndpoint(host,port,tls.getSocketFactory(),literal,ipv4);
  }
}
