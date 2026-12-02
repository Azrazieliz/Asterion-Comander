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
import java.util.Collection;
import java.util.List;
import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLSocketFactory;
import javax.net.ssl.TrustManager;
import javax.net.ssl.X509TrustManager;

/** Only cellular uses this owner-provisioned, signer-protected public endpoint.
 * The existing private Wi-Fi listener and pairing are not changed.
 * No DNS provider, external relay, credentials or trust-on-first-use.
 */
final class CellularEndpoint {
  private static final String ASSET="control-cellular-endpoint.json";
  final String host;
  final int port;
  final SSLSocketFactory factory;
  private CellularEndpoint(String host,int port,SSLSocketFactory factory){
    this.host=host;this.port=port;this.factory=factory;
  }
  static boolean isCellular(ConnectivityManager manager,Network network){
    NetworkCapabilities c=manager==null||network==null?null:manager.getNetworkCapabilities(network);
    return c!=null&&c.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)
      &&!c.hasTransport(NetworkCapabilities.TRANSPORT_WIFI);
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
    if(cfg.getInt("version")!=1)throw new IOException("Unsupported cellular endpoint configuration");
    String host=cfg.getString("ipv6");
    if(host.length()>45||!host.matches("[0-9a-fA-F:]+")||!host.contains(":"))
      throw new IOException("Invalid owner IPv6 endpoint");
    InetAddress ip=InetAddress.getByName(host);
    if(!(ip instanceof Inet6Address)||(ip.getAddress()[0]&0xe0)!=0x20)
      throw new IOException("Cellular endpoint must be a global IPv6 address");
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
      if(name.size()>=2&&Integer.valueOf(7).equals(name.get(0))&&name.get(1) instanceof String){
        String address=(String)name.get(1);
        if(address.matches("[0-9a-fA-F:]+")&&ip.equals(InetAddress.getByName(address)))match=true;
      }
    }
    if(!match)throw new CertificateException("Cellular certificate IP mismatch");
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
    return new CellularEndpoint(host,port,tls.getSocketFactory());
  }
}
