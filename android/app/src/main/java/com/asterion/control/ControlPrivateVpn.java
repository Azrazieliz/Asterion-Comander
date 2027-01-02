package com.asterion.control;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.VpnService;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.LinkProperties;
import android.net.RouteInfo;
import android.net.InetAddresses;
import android.os.Handler;
import android.os.Looper;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import org.json.JSONObject;
import com.wireguard.android.backend.GoBackend;
import com.wireguard.android.backend.Tunnel;
import com.wireguard.android.backend.Statistics;
import com.wireguard.config.Config;
import com.wireguard.config.InetNetwork;
import com.wireguard.config.Peer;
import java.io.ByteArrayInputStream;
import java.net.InetAddress;
import java.net.HttpURLConnection;
import java.net.URI;
import java.net.URL;
import java.util.ArrayList;
import java.util.List;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.function.Consumer;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * Optional owner-controlled WireGuard private tunnel. No always-on activation,
 * external relay, shared key, traffic interception or silent VPN replacement.
 *
 * Uses the official WireGuard userspace backend. Android's VpnService consent
 * is mandatory; the existing native secure Control connection remains primary.
 * Config contains secrets and is encrypted in Android Keystore at rest.
 */
final class ControlPrivateVpn {
  private static final String PREF="owner_private_vpn_v1";
  private static final String KEY_ALIAS="asterion_control_wg_config_v1";
  private static final String LOCKDOWN_PROFILE="owner_lockdown_profile_v1";
  private static final String MANAGED_PENDING="managed_region_pending_v1";
  private static final String MANAGED_EXPIRY="managed_region_expiry_v1";
  private static final String MANAGED_SOURCE="managed_regional_v1";
  private static final java.util.concurrent.ExecutorService WORKER=Executors.newSingleThreadExecutor();
  // Proof retries must never delay an owner-requested disconnect.
  private static final java.util.concurrent.ScheduledExecutorService PROOF_WORKER=Executors.newSingleThreadScheduledExecutor();
  private static final Handler MAIN=new Handler(Looper.getMainLooper());
  private static volatile GoBackend backend;
  private static volatile boolean runtimeProfileUncertain;
  private static final java.util.concurrent.atomic.AtomicBoolean TRANSITION=new java.util.concurrent.atomic.AtomicBoolean(false);
  // Keep the authenticated Nexus receipt synchronized with real route
  // transitions, not only Android's default-network callback or five-second
  // renewal timer. A WireGuard handle may survive a peer/underlay change.
  private static boolean beginNexusObservedTransition(){
    if(!TRANSITION.compareAndSet(false,true))return false;
    ControlNexusRoutePublisher.changed();return true;
  }
  private static void endNexusObservedTransition(){
    TRANSITION.set(false);ControlNexusRoutePublisher.changed();
  }
  private static volatile String connectionState="off";
  private static final java.util.concurrent.atomic.AtomicLong TUNNEL_GENERATION=new java.util.concurrent.atomic.AtomicLong();
  // The VPN Network handle can survive a Wi-Fi/Ethernet/cellular handover.
  // Never reuse a relay receipt observed before that physical route changed.
  private static final java.util.concurrent.atomic.AtomicLong UNDERLAY_GENERATION=new java.util.concurrent.atomic.AtomicLong();
  private static final java.util.concurrent.atomic.AtomicBoolean UNDERLAY_PROBE_PENDING=new java.util.concurrent.atomic.AtomicBoolean();
  private static volatile String lastErrorCode="";
  private static final Object LAN_LOCK=new Object();
  private static volatile LanException activeLan;
  private static final long COEXISTENCE_MAX_AGE_MS=240000L;
  private static final class CoexistenceProof{
    final LanException lan;final NativeRoute nativeRoute;final long generation,observedElapsed,observedUnix;
    CoexistenceProof(LanException lan,long generation){this(lan,null,generation);}
    CoexistenceProof(LanException lan,NativeRoute nativeRoute,long generation){
      this.lan=lan;this.nativeRoute=nativeRoute;this.generation=generation;
      observedElapsed=android.os.SystemClock.elapsedRealtime();observedUnix=System.currentTimeMillis();
    }
  }
  private static volatile CoexistenceProof coexistenceProof;
  private static final class LanException {
    final Network network;
    final InetAddress host;
    final String origin, pairingIdentity;
    volatile boolean invalidated;
    LanException(Network network,InetAddress host,String origin,String pairingIdentity){
      this.network=network;this.host=host;this.origin=origin;this.pairingIdentity=pairingIdentity;
    }
  }
  private static final Tunnel TUNNEL=new Tunnel(){
    @Override public String getName(){return "AsterionPrivate";}
    @Override public void onStateChange(State state){
      synchronized(LAN_LOCK){
        TUNNEL_GENERATION.incrementAndGet();
        coexistenceProof=null;
        connectionState=state==State.UP?"tunnel_up":"off";
        if(state!=State.UP){activeLan=null;runtimeProfileUncertain=false;}
      }
      ControlNexusRoutePublisher.changed();
    }
  };
  private ControlPrivateVpn(){}
  private static SharedPreferences pref(Context c){
    return c.getSharedPreferences(PREF,Context.MODE_PRIVATE);
  }
  private static void requireLocal(Activity a){
    if(a!=MainActivity.foregroundActivity()||a.isFinishing())
      throw new SecurityException("Foreground owner approval required");
  }
  private static SecretKey key() throws Exception {
    KeyStore store=KeyStore.getInstance("AndroidKeyStore");
    store.load(null);
    if(store.containsAlias(KEY_ALIAS))
      return (SecretKey)store.getKey(KEY_ALIAS,null);
    KeyGenerator generator=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,
      "AndroidKeyStore");
    generator.init(new KeyGenParameterSpec.Builder(KEY_ALIAS,
      KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setRandomizedEncryptionRequired(true).build());
    return generator.generateKey();
  }
  private static String encrypt(String clear)throws Exception{
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.ENCRYPT_MODE,key());
    String iv=Base64.encodeToString(cipher.getIV(),Base64.NO_WRAP);
    String ciphertext=Base64.encodeToString(cipher.doFinal(
      clear.getBytes(StandardCharsets.UTF_8)),Base64.NO_WRAP);
    return iv+":"+ciphertext;
  }
  private static final String UPLOAD_OBSERVER_KEY="vpn_upload_observer_v1";
  private static final byte[] UPLOAD_OBSERVER_AAD="Asterion Control upload observer v1".getBytes(StandardCharsets.UTF_8);
  static synchronized void configureUploadObserver(Activity owner,String url,String observerKey,String dnsZone,String expectedResolvers)throws Exception{
    requireLocal(owner);
    VpnUploadObservation.Config value=new VpnUploadObservation.Config(url,observerKey,"",dnsZone,expectedResolvers);
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.ENCRYPT_MODE,key());cipher.updateAAD(UPLOAD_OBSERVER_AAD);
    JSONObject contents=new JSONObject().put("url",value.uri.toString()).put("key",value.key).put("dns_zone",value.dnsZone).put("expected_resolvers",String.join(",",value.expectedResolvers));
    String sealed=Base64.encodeToString(cipher.getIV(),Base64.NO_WRAP)+":"+
        Base64.encodeToString(cipher.doFinal(contents.toString().getBytes(StandardCharsets.UTF_8)),Base64.NO_WRAP);
    if(!pref(owner).edit().putString(UPLOAD_OBSERVER_KEY,sealed).commit())
      throw new IllegalStateException("Could not save the upload observer");
  }
  static synchronized void removeUploadObserver(Activity owner)throws Exception{
    requireLocal(owner);
    if(!pref(owner).edit().remove(UPLOAD_OBSERVER_KEY).commit())
      throw new IllegalStateException("Could not remove the upload observer");
  }
  static boolean hasUploadObserver(Context context){
    return !pref(context).getString(UPLOAD_OBSERVER_KEY,"").isEmpty();
  }
  static synchronized VpnUploadObservation.Config uploadObserver(Context context)throws Exception{
    String sealed=pref(context).getString(UPLOAD_OBSERVER_KEY,"");
    String[] envelope=sealed.split(":",-1);
    if(envelope.length!=2||envelope[0].isEmpty()||envelope[1].length()>2048)
      throw new IllegalStateException("Configure the upload observer first");
    byte[] iv=Base64.decode(envelope[0],Base64.DEFAULT);
    if(iv.length!=12)throw new IllegalStateException("Invalid observer configuration");
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.DECRYPT_MODE,key(),new GCMParameterSpec(128,iv));cipher.updateAAD(UPLOAD_OBSERVER_AAD);
    JSONObject contents=new JSONObject(new String(cipher.doFinal(Base64.decode(envelope[1],Base64.DEFAULT)),StandardCharsets.UTF_8));
    return new VpnUploadObservation.Config(contents.getString("url"),contents.getString("key"),uploadObserverRevision(sealed),contents.optString("dns_zone",""),contents.optString("expected_resolvers",""));
  }
  private static String uploadObserverRevision(String sealed)throws Exception{
    if(sealed.isEmpty())return "";
    byte[] identity=java.security.MessageDigest.getInstance("SHA-256").digest(sealed.getBytes(StandardCharsets.UTF_8));
    return Base64.encodeToString(identity,Base64.NO_WRAP|Base64.URL_SAFE);
  }
  static boolean uploadObserverCurrent(Context context,String revision){
    try{return !revision.isEmpty()&&revision.equals(uploadObserverRevision(pref(context).getString(UPLOAD_OBSERVER_KEY,"")));}
    catch(Exception unavailable){return false;}
  }

  private static final String EXIT_SAMPLE_KEY="last_verified_exit_sample_v1";
  private static final byte[] EXIT_SAMPLE_AAD="Asterion Control verified VPN exit sample v1".getBytes(StandardCharsets.UTF_8);

  static synchronized JSONObject previousExitSample(Context c)throws Exception{
    String[] envelope=pref(c).getString(EXIT_SAMPLE_KEY,"").split(":",-1);
    if(envelope.length!=2||envelope[0].isEmpty()||envelope[1].length()>4096)return null;
    byte[] iv=Base64.decode(envelope[0],Base64.DEFAULT);
    if(iv.length!=12)return null;
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.DECRYPT_MODE,key(),new GCMParameterSpec(128,iv));
    cipher.updateAAD(EXIT_SAMPLE_AAD);
    return new JSONObject(new String(cipher.doFinal(Base64.decode(envelope[1],Base64.DEFAULT)),
        StandardCharsets.UTF_8));
  }

  static synchronized boolean recordExitSample(Context c,String observedProfile,long generation,long underlay,
       JSONObject sample)throws Exception{
    if(!currentExitSampleAuthority(c,observedProfile,generation,underlay))return false;
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.ENCRYPT_MODE,key());
    cipher.updateAAD(EXIT_SAMPLE_AAD);
    String sealed=Base64.encodeToString(cipher.getIV(),Base64.NO_WRAP)+":"+
        Base64.encodeToString(cipher.doFinal(sample.toString().getBytes(StandardCharsets.UTF_8)),Base64.NO_WRAP);
    if(!currentExitSampleAuthority(c,observedProfile,generation,underlay))return false;
    SharedPreferences settings=pref(c);
    if(!settings.edit().putString(EXIT_SAMPLE_KEY,sealed).commit())return false;
    if(currentExitSampleAuthority(c,observedProfile,generation,underlay))return true;
    if(sealed.equals(settings.getString(EXIT_SAMPLE_KEY,"")))settings.edit().remove(EXIT_SAMPLE_KEY).commit();
    return false;
  }

  static boolean currentExitSampleAuthority(Context c,String profile,long generation,long underlay)throws Exception{
    return !TRANSITION.get()&&tunnelUp()&&generation==TUNNEL_GENERATION.get()&&underlay==underlayGeneration()&&
        VpnEvidencePolicy.sameExitProfile(profile,exitProfileIdentity(c));
  }
  private static String decrypt(Context c)throws Exception{
    return decryptConfiguration(pref(c).getString("encrypted_configuration",""));
  }
  private static String decryptConfiguration(String encoded)throws Exception{
    String[] fields=encoded.split(":",-1);
    if(fields.length!=2||fields[0].isEmpty()||fields[1].isEmpty())
      throw new IllegalStateException("No usable encrypted WireGuard config");
    byte[] nonce=Base64.decode(fields[0],Base64.DEFAULT);
    if(nonce.length!=12)throw new IllegalStateException("Invalid encrypted VPN nonce");
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.DECRYPT_MODE,key(),new GCMParameterSpec(128,nonce));
    byte[] bytes=cipher.doFinal(Base64.decode(fields[1],Base64.DEFAULT));
    return new String(bytes,StandardCharsets.UTF_8);
  }
  private static Config parseAndValidate(String text,boolean allowFullTunnel)throws Exception{
    if(text==null||text.length()<80||text.length()>16000)
      throw new IllegalArgumentException("Configuration length invalid");
    Config config=Config.parse(new ByteArrayInputStream(
      text.getBytes(StandardCharsets.UTF_8)));
    if(config.getPeers().isEmpty()||config.getPeers().size()>8)
      throw new IllegalArgumentException("Expected one to eight WireGuard peers");
    List<VpnRouteScope.Prefix> routes=new ArrayList<>();
    for(Peer peer:config.getPeers()){
      if(!peer.getEndpoint().isPresent())throw new IllegalArgumentException("Peer endpoint required");
      for(InetNetwork allowed:peer.getAllowedIps()){
        byte[] address=allowed.getAddress().getAddress();
        int mask=allowed.getMask();
        // Split mode is for specific private-device routes, never an indirect
        // default route (two /1s, or a broad public subnet).
        if(!allowFullTunnel&&!VpnRouteScope.privateSubnet(address,mask))
          throw new IllegalArgumentException("Public or broad routes require full-tunnel consent");
        routes.add(new VpnRouteScope.Prefix(address,mask));
      }
    }
    if(routes.isEmpty())throw new IllegalArgumentException("No permitted tunnel routes");
    if(allowFullTunnel){
      if(!VpnRouteScope.completeDualStack(routes))
        throw new IllegalArgumentException("Full tunnel requires complete IPv4 and IPv6 routes; gaps are not allowed");
      if(config.getInterface().getDnsServers().isEmpty())throw new IllegalArgumentException("Full tunnel DNS required");
      if(!config.getInterface().getExcludedApplications().isEmpty()||!config.getInterface().getIncludedApplications().isEmpty())
        throw new IllegalArgumentException("Full phone tunnel cannot exclude applications");
    }
    return config;
  }
  static boolean directlyAttached(ConnectivityManager cm,Network network,InetAddress host){
    if(cm==null||network==null||host==null)return false;
    NetworkCapabilities caps=cm.getNetworkCapabilities(network);
    LinkProperties link=cm.getLinkProperties(network);
    if(caps==null||link==null||caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)||
       !(caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)||caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)))
      return false;
    for(RouteInfo route:link.getRoutes()){
      if((android.os.Build.VERSION.SDK_INT<33||route.getType()==RouteInfo.RTN_UNICAST)&&!route.hasGateway()&&!route.isDefaultRoute()&&
         route.matches(host))return true;
    }
    return false;
  }
  /** Prefer the active attached LAN; otherwise a single directly attached
   * physical LAN may be challenged. Never choose between ambiguous networks,
   * use cellular as a private host route, or infer pairing from reachability. */
  private static Network selectPhysicalLan(ConnectivityManager cm,InetAddress host){
    if(cm==null||host==null)return null;
    Network current=cm.getActiveNetwork();
    NetworkCapabilities caps=current==null?null:cm.getNetworkCapabilities(current);
    if(caps!=null&&caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN))return null;
    java.util.ArrayList<Network> attached=new java.util.ArrayList<>();
    for(Network n:cm.getAllNetworks())if(directlyAttached(cm,n,host))attached.add(n);
    return VpnEvidencePolicy.selectInitialLan(current,attached);
  }
  private static String existingPhoneToken(Context c){
    // Token retrieval for status and proof must not generate a credential.
    return c.getSharedPreferences("agent",Context.MODE_PRIVATE).getString("token","");
  }
  private static String pairingIdentity(Context c,String windowsToken)throws Exception{
    return VpnEvidencePolicy.pairingIdentity(windowsToken,existingPhoneToken(c));
  }
  /** No arbitrary address lookup and no broadcast/subnet or app-wide bypass.
   * Only a presently reachable, existing authorized private Windows origin. */
  private static LanException pairedLan(Context c)throws Exception{
    SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
    String origin=saved.getString("url","").replaceAll("/+$","");
    String bearer=saved.getString("token","");
    if(bearer.length()<32||origin.isEmpty())throw new java.io.IOException("paired_lan_not_configured");
    URI uri=URI.create(origin);
    String host=uri.getHost();
    if(host==null||uri.getRawUserInfo()!=null||uri.getRawQuery()!=null||uri.getRawFragment()!=null||
       (uri.getRawPath()!=null&&!uri.getRawPath().isEmpty())||
       !("http".equals(uri.getScheme())||"https".equals(uri.getScheme()))||
       uri.getPort()<1||uri.getPort()>65535)return null;
    if(host.startsWith("[")&&host.endsWith("]"))host=host.substring(1,host.length()-1);
    if(!host.matches("[0-9a-fA-F:.]+")||host.contains("%"))return null;
    InetAddress ip=InetAddresses.parseNumericAddress(host);
    if(!VpnRouteScope.pairedPrivateHost(ip.getAddress()))return null;
    ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
    Network network=selectPhysicalLan(cm,ip);
    if(network==null)throw new java.io.IOException("paired_lan_no_attached_route");
    String phoneToken=existingPhoneToken(c);
    String identity=VpnEvidencePolicy.pairingIdentity(bearer,phoneToken);
    if(identity.isEmpty())throw new java.io.IOException("paired_lan_phone_grant_missing");
    // Use the existing two-secret LAN renewal proof to authenticate Windows
    // before ever sending its reusable bearer to a host on this network.
    // The hello challenge is read-only: do not confirm a callback move here.
    String source;
    try(java.net.DatagramSocket probe=new java.net.DatagramSocket()){
      network.bindSocket(probe);
      probe.connect(ip,uri.getPort());
      if(!VpnRouteScope.pairedPrivateHost(probe.getLocalAddress().getAddress()))return null;
      source=LanRenewalProof.hex(probe.getLocalAddress().getAddress());
    }
    LanRenewalProof proof=new LanRenewalProof(bearer,phoneToken);
    String nonce=java.util.UUID.randomUUID().toString().replace("-","");
    JSONObject hello=new JSONObject().put("grant",proof.grant).put("nonce",nonce)
      .put("proof",proof.sign("hello",source,nonce,""));
    HttpURLConnection conn=null;
    try{
      conn=(HttpURLConnection)network.openConnection(new URL(origin+"/api/v1/pair/renew-address"),java.net.Proxy.NO_PROXY);
      conn.setInstanceFollowRedirects(false);conn.setConnectTimeout(2500);conn.setReadTimeout(3000);
      conn.setRequestMethod("POST");conn.setDoOutput(true);
      conn.setRequestProperty("Content-Type","application/json");
      byte[] payload=hello.toString().getBytes(StandardCharsets.UTF_8);
      conn.setFixedLengthStreamingMode(payload.length);
      try(java.io.OutputStream out=conn.getOutputStream()){out.write(payload);}
      int status=conn.getResponseCode();
      if(status!=200)throw new java.io.IOException(status==403?"paired_lan_proof_rejected":status==409?"paired_lan_worker_registration_missing":status==429?"paired_lan_rate_limited":"paired_lan_worker_http_"+status);
      try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(1025);
        if(raw.length>1024)return null;
        JSONObject evidence=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        String challenge=evidence.getString("challenge");
        if(!challenge.matches("[a-f0-9]{32}")||
           !proof.matches(evidence.getString("proof"),"challenge",source,nonce,challenge))throw new java.io.IOException("paired_lan_worker_identity_unverified");
      }
    }finally{if(conn!=null)conn.disconnect();}
    if(!directlyAttached(cm,network,ip)||!network.equals(selectPhysicalLan(cm,ip))||
       !origin.equals(saved.getString("url","").replaceAll("/+$",""))||
       !identity.equals(pairingIdentity(c,saved.getString("token",""))))return null;
    return new LanException(network,ip,origin,identity);
  }
  private static Config withPairedLan(Config original,LanException lan,boolean full)throws Exception{
    byte[] host=lan.host.getAddress();
    for(InetAddress dns:original.getInterface().getDnsServers())
      if(dns.equals(lan.host))throw new IllegalArgumentException("Paired peer conflicts with tunnel DNS");
    for(InetNetwork local:original.getInterface().getAddresses())
      if(local.getAddress().equals(lan.host))throw new IllegalArgumentException("Paired peer conflicts with tunnel address");
    Config.Builder config=new Config.Builder().setInterface(original.getInterface());
    List<VpnRouteScope.Prefix> all=new ArrayList<>();
    for(Peer old:original.getPeers()){
      Peer.Builder peer=new Peer.Builder().setPublicKey(old.getPublicKey());
      if(old.getEndpoint().isPresent())peer.setEndpoint(old.getEndpoint().get());
      if(old.getPersistentKeepalive().isPresent())peer.setPersistentKeepalive(old.getPersistentKeepalive().get());
      if(old.getPreSharedKey().isPresent())peer.setPreSharedKey(old.getPreSharedKey().get());
      int retained=0;
      for(InetNetwork allowed:old.getAllowedIps()){
        VpnRouteScope.Prefix prefix=new VpnRouteScope.Prefix(allowed.getAddress().getAddress(),allowed.getMask());
        for(VpnRouteScope.Prefix route:VpnRouteScope.minusHost(prefix,host)){
          all.add(route);retained++;
          peer.addAllowedIp(InetNetwork.parse(InetAddress.getByAddress(route.address).getHostAddress()+"/"+route.bits));
        }
      }
      if(retained==0)throw new IllegalArgumentException("Profile routes only the paired host; no usable tunnel route remains");
      config.addPeer(peer.build());
    }
    if(!VpnEvidencePolicy.excludesPairedHost(all,host,full))
      throw new IllegalStateException("Requested route coverage could not be preserved");
    return config.build();
  }
  static byte[] pairedLanException(){
    LanException lan=activeLan;
    return lan==null?null:lan.host.getAddress();
  }
  static boolean pairedLanStillValid(Context c){
    LanException lan=activeLan;
    if(lan==null)return true;
    if(lan.invalidated)return false;
    try{
      SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
      boolean current=VpnEvidencePolicy.retainsPairedLan(lan.origin,
          saved.getString("url","").replaceAll("/+$",""),
          lan.pairingIdentity,pairingIdentity(c,saved.getString("token","")),
          directlyAttached(c.getSystemService(ConnectivityManager.class),lan.network,lan.host));
      if(!current)lan.invalidated=true;
      return current&&activeLan==lan&&!lan.invalidated;
    }catch(Exception unavailable){lan.invalidated=true;return false;}
  }
  /** The existing, two-secret renewal protocol may reauthenticate only
   * the single already approved paired host, without adding routes or
   * opening a bearer-authenticated request on an unverified network. */
  static final class RenewalRoute {
    final Network network;
    final InetAddress host;
    final String origin,identity;
    final long generation;
    final boolean requiresReauthentication;
    private final LanException original;
    RenewalRoute(Network network,InetAddress host,String origin,String identity,long generation,LanException original){
      this.network=network;this.host=host;this.origin=origin;this.identity=identity;
      this.generation=generation;this.original=original;
      this.requiresReauthentication=original!=null&&original.invalidated;
    }
  }
  static RenewalRoute pairedRenewalRoute(Context c,String origin,InetAddress host)throws Exception{
    synchronized(LAN_LOCK){
    if(TRANSITION.get()||!VpnRouteScope.pairedPrivateHost(host.getAddress()))return null;
    ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
    if(cm==null)return null;
    SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
    String current=saved.getString("url","").replaceAll("/+$","");
    String identity=pairingIdentity(c,saved.getString("token",""));
    if(identity.isEmpty()||!origin.equals(current))return null;
    LanException lan=activeLan;
    Network candidate;
    if(lan==null){
      if(tunnelUp())return null; // No direct host exception was admitted.
      candidate=selectPhysicalLan(cm,host);
      if(candidate==null)return null;
    }else{
      if(!lan.host.equals(host)||!VpnEvidencePolicy.retainsPairedLan(lan.origin,origin,
          lan.pairingIdentity,identity,true))return null;
      candidate=lan.network;
      if(!directlyAttached(cm,candidate,host)){
        // The VPN route itself still exempts only this host. A Wi-Fi
        // reassociation may replace the OS Network handle. Do not select
        // another peer, infer its identity from its IP, or change the VPN.
        lan.invalidated=true;
        java.util.ArrayList<Network> attached=new java.util.ArrayList<>();
        for(Network n:cm.getAllNetworks())if(directlyAttached(cm,n,host))attached.add(n);
        candidate=VpnEvidencePolicy.uniqueReplacementLan(attached);
        if(candidate==null)return null;
      }
    }
    return new RenewalRoute(candidate,host,origin,identity,TUNNEL_GENERATION.get(),lan);
    }
  }
  static void observedPhysicalLanLoss(Network network){
    synchronized(LAN_LOCK){
      LanException lan=activeLan;
      if(lan!=null&&lan.network.equals(network)){
        lan.invalidated=true;
        // A physical LAN loss must retire its proof, not an independently
        // authenticated VPN-bound WSS operation receipt.
        if(coexistenceProof!=null&&coexistenceProof.nativeRoute==null)coexistenceProof=null;
      }
    }
  }
  static boolean renewalRouteCurrent(Context c,RenewalRoute route){
    synchronized(LAN_LOCK){
    if(route==null||!VpnEvidencePolicy.sameRenewalEpoch(route.generation,TUNNEL_GENERATION.get(),
       activeLan==route.original,TRANSITION.get()))return false;
    try{
      SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
      ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
      return VpnEvidencePolicy.retainsPairedLan(route.origin,saved.getString("url","").replaceAll("/+$",""),
          route.identity,pairingIdentity(c,saved.getString("token","")),
          directlyAttached(cm,route.network,route.host))&&
          (route.original!=null||route.network.equals(selectPhysicalLan(cm,route.host)));
    }catch(Exception unavailable){return false;}
    }
  }
  /** Called only after verification of the signed accepted receipt. A
   * fresh proof is required even if a former Network handle reappears. */
  static boolean acceptPairedRenewal(Context c,RenewalRoute route){
    synchronized(LAN_LOCK){
      if(!renewalRouteCurrent(c,route))return false;
      if(route.original!=null&&(route.original.invalidated||!route.original.network.equals(route.network))){
        activeLan=new LanException(route.network,route.host,route.origin,route.identity);
        coexistenceProof=null;
      }
      return true;
    }
  }
  /** Bind only app-owned requests to their verified paired private network.
   * A changed LAN never silently receives saved Windows credentials. Public
   * Browser, VPN verification and other destinations use normal VPN routing. */
  static HttpURLConnection openPairedPc(Context c,URL url)throws Exception{
    LanException lan=activeLan;
    if(lan==null){
      if(requiresNativeWindowsRoute())throw new java.io.IOException("Use the authenticated native Windows route");
      HttpURLConnection connection=(HttpURLConnection)url.openConnection(java.net.Proxy.NO_PROXY);
      connection.setInstanceFollowRedirects(false);return connection;
    }
    URI origin=URI.create(lan.origin);
    if(!pairedLanStillValid(c)||!origin.getScheme().equalsIgnoreCase(url.getProtocol())||
       !origin.getHost().equalsIgnoreCase(url.getHost())||origin.getPort()!=url.getPort())
      throw new java.io.IOException("Original paired LAN no longer available");
    // Respect the actual installed VPN routes and Android lockdown policy.
    // Do not request bypass privileges or bind the entire process.
    HttpURLConnection connection=(HttpURLConnection)url.openConnection(java.net.Proxy.NO_PROXY);
    connection.setInstanceFollowRedirects(false);return connection;
  }
  /** Exact native desktop lease over the already approved private LAN. It
   * uses only Android's default OS socket route, never protect(), a physical
   * bind or a new VPN exception. The two-secret challenge authenticates the
   * worker before its saved bearer or owner input ever crosses this route. */
  static final class DesktopLanRoute {
    final String origin,identity,scheme;
    final InetAddress host;
    final int port;
    final Network defaultNetwork;
    private final LanException exception;
    private final long generation,underlay;
    private volatile boolean verified,retired;
    private DesktopLanRoute(String origin,String identity,String scheme,InetAddress host,int port,
                            Network defaultNetwork,LanException exception,long generation,long underlay){
      this.origin=origin;this.identity=identity;this.scheme=scheme;this.host=host;this.port=port;
      this.defaultNetwork=defaultNetwork;this.exception=exception;this.generation=generation;this.underlay=underlay;
    }
    String authority(){String address=host.getHostAddress();return (address.contains(":")?"["+address+"]":address)+":"+port;}
  }
  private static DesktopLanRoute desktopLanCandidate(Context c,String origin,String windows,String phone){
    try{
      if(TRANSITION.get()||ControlTorRouteService.ownerProtectionRequested(c)||ControlTorRouteService.status().tunnel())return null;
      SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
      if(!origin.equals(saved.getString("url","").replaceAll("/+$",""))||!windows.equals(saved.getString("token",""))||
        !phone.equals(existingPhoneToken(c))||windows.length()<32||phone.length()<32)return null;
      URI uri=URI.create(origin);String host=uri.getHost();
      if(host==null||uri.getRawUserInfo()!=null||uri.getRawQuery()!=null||uri.getRawFragment()!=null||
        (uri.getRawPath()!=null&&!uri.getRawPath().isEmpty())||!("http".equals(uri.getScheme())||"https".equals(uri.getScheme()))||
        uri.getPort()<1||uri.getPort()>65535)return null;
      if(host.startsWith("[")&&host.endsWith("]"))host=host.substring(1,host.length()-1);
      if(!host.matches("[0-9a-fA-F:.]+")||host.contains("%"))return null;
      InetAddress ip=InetAddresses.parseNumericAddress(host);
      if(!VpnRouteScope.pairedPrivateHost(ip.getAddress()))return null;
      ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
      Network network=cm==null?null:cm.getActiveNetwork();
      NetworkCapabilities caps=network==null?null:cm.getNetworkCapabilities(network);
      if(caps==null)return null;
      String identity=VpnEvidencePolicy.pairingIdentity(windows,phone);
      if(identity.isEmpty())return null;
      LanException existing=activeLan;
      boolean vpn=caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
      if(vpn){
        // Only the *existing* same-host WireGuard exception is eligible.
        // The socket remains on Android default routing and lockdown.
        if(existing==null||!tunnelUp()||caps.getOwnerUid()!=android.os.Process.myUid()||
          !existing.host.equals(ip)||!existing.origin.equals(origin)||!existing.pairingIdentity.equals(identity)||
          !pairedLanStillValid(c))return null;
      }else if(existing!=null||!nativePhysicalFailoverAllowed()||
          !directlyAttached(cm,network,ip))return null;
      DesktopLanRoute route=new DesktopLanRoute(origin,identity,uri.getScheme(),ip,uri.getPort(),network,existing,
          TUNNEL_GENERATION.get(),UNDERLAY_GENERATION.get());
      return desktopLanCurrentUnchecked(c,route,windows,phone)?route:null;
    }catch(Exception|LinkageError unavailable){return null;}
  }
  static boolean desktopLanPossible(Context c,String origin,String windows,String phone){
    return desktopLanCandidate(c,origin,windows,phone)!=null;
  }
  private static boolean desktopLanCurrentUnchecked(Context c,DesktopLanRoute route,String windows,String phone){
    if(route==null||route.retired)return false;
    try{
      if(TRANSITION.get()||route.generation!=TUNNEL_GENERATION.get()||route.underlay!=UNDERLAY_GENERATION.get()||
          route.exception!=activeLan||ControlTorRouteService.ownerProtectionRequested(c)||ControlTorRouteService.status().tunnel())return false;
      SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
      if(!route.origin.equals(saved.getString("url","").replaceAll("/+$",""))||
          !windows.equals(saved.getString("token",""))||!phone.equals(existingPhoneToken(c))||
          !route.identity.equals(VpnEvidencePolicy.pairingIdentity(windows,phone)))return false;
      ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
      if(cm==null||!route.defaultNetwork.equals(cm.getActiveNetwork()))return false;
      NetworkCapabilities caps=cm.getNetworkCapabilities(route.defaultNetwork);
      if(caps==null)return false;
      if(route.exception!=null)return caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)&&
        caps.getOwnerUid()==android.os.Process.myUid()&&tunnelUp()&&pairedLanStillValid(c)&&activeLan==route.exception;
      return !caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)&&nativePhysicalFailoverAllowed()&&
        directlyAttached(cm,route.defaultNetwork,route.host);
    }catch(Exception|LinkageError unavailable){return false;}
  }
  static boolean desktopLanCurrent(Context c,DesktopLanRoute route,String windows,String phone){
    if(route==null||!route.verified)return false;
    boolean current=desktopLanCurrentUnchecked(c,route,windows,phone);
    if(!current)route.retired=true; // Never revive a live view after a route/pair change.
    return current;
  }
  static DesktopLanRoute reviewDesktopLan(Context c,String origin,String windows,String phone,java.util.function.BooleanSupplier permit)throws Exception{
    if(!permit.getAsBoolean())return null;
    DesktopLanRoute route=desktopLanCandidate(c,origin,windows,phone);
    if(route==null)return null;
    // Probe the OS-selected local address without transmitting a bearer.
    String source;
    try(java.net.DatagramSocket probe=new java.net.DatagramSocket()){
      probe.connect(route.host,route.port);
      if(!VpnRouteScope.pairedPrivateHost(probe.getLocalAddress().getAddress()))return null;
      source=LanRenewalProof.hex(probe.getLocalAddress().getAddress());
    }
    if(!permit.getAsBoolean()||!desktopLanCurrentUnchecked(c,route,windows,phone))return null;
    LanRenewalProof proof=new LanRenewalProof(windows,phone);
    String nonce=java.util.UUID.randomUUID().toString().replace("-","");
    JSONObject hello=new JSONObject().put("grant",proof.grant).put("nonce",nonce)
      .put("proof",proof.sign("hello",source,nonce,""));
    // The existing hello verifies identity, never confirms a callback move.
    HttpURLConnection conn=openPairedPc(c,new URL(origin+"/api/v1/pair/renew-address"));
    try{
      conn.setInstanceFollowRedirects(false);conn.setConnectTimeout(2500);conn.setReadTimeout(3000);
      conn.setRequestMethod("POST");conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");
      byte[] payload=hello.toString().getBytes(StandardCharsets.UTF_8);conn.setFixedLengthStreamingMode(payload.length);
      if(!permit.getAsBoolean()||!desktopLanCurrentUnchecked(c,route,windows,phone))return null;
      try(java.io.OutputStream out=conn.getOutputStream()){out.write(payload);}
      if(conn.getResponseCode()!=200)return null;
      try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(1025);if(raw.length>1024)return null;
        JSONObject evidence=new JSONObject(new String(raw,StandardCharsets.UTF_8));String challenge=evidence.getString("challenge");
        if(!challenge.matches("[a-f0-9]{32}")||
          !proof.matches(evidence.getString("proof"),"challenge",source,nonce,challenge))return null;
      }
    }finally{conn.disconnect();}
    if(!permit.getAsBoolean()||!desktopLanCurrentUnchecked(c,route,windows,phone))return null;
    route.verified=true;return route;
  }
  static JSONObject desktopLanInventory(Context c,DesktopLanRoute route,String windows,String phone,java.util.function.BooleanSupplier permit)throws Exception{
    if(!permit.getAsBoolean()||!desktopLanCurrent(c,route,windows,phone))throw new java.io.IOException("Original authenticated desktop LAN changed");
    HttpURLConnection conn=openPairedPc(c,new URL(route.origin+"/api/v1/monitors"));
    try{
      conn.setConnectTimeout(3500);conn.setReadTimeout(5000);conn.setRequestMethod("GET");
      conn.setInstanceFollowRedirects(false);conn.setRequestProperty("Authorization","Bearer "+windows);
      if(!permit.getAsBoolean()||!desktopLanCurrent(c,route,windows,phone)||conn.getResponseCode()!=200)
        throw new java.io.IOException("Original Windows monitor inventory unavailable");
      JSONObject body;try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(65537);if(raw.length>65536)throw new java.io.IOException("Monitor inventory too large");
        body=new JSONObject(new String(raw,StandardCharsets.UTF_8));
      }
      if(!permit.getAsBoolean()||!desktopLanCurrent(c,route,windows,phone))throw new java.io.IOException("Original authenticated desktop LAN changed");
      return new JSONObject().put("status",200).put("body",body);
    }finally{conn.disconnect();}
  }
  static java.net.Socket openDesktopLanSocket(Context c,DesktopLanRoute route,String windows,String phone,java.util.function.BooleanSupplier permit,
                                              java.util.function.Consumer<java.net.Socket> opened)throws Exception{
    if(!permit.getAsBoolean()||!desktopLanCurrent(c,route,windows,phone))throw new java.io.IOException("Original authenticated desktop LAN changed");
    java.net.Socket socket=new java.net.Socket(java.net.Proxy.NO_PROXY);boolean admitted=false;
    try{
      opened.accept(socket); // Exact view can close this connection even during dial.
      if(!permit.getAsBoolean())throw new java.io.IOException("Original authenticated desktop LAN changed");
      // Default OS route only; do not bind physical network or bypass VPN.
      socket.setTcpNoDelay(true);socket.setSoTimeout(6000);
      socket.connect(new java.net.InetSocketAddress(route.host,route.port),4000);
      if(!route.host.equals(socket.getInetAddress())||!VpnRouteScope.pairedPrivateHost(socket.getLocalAddress().getAddress())||
          !permit.getAsBoolean()||!desktopLanCurrent(c,route,windows,phone))throw new java.io.IOException("Original private desktop route changed");
      if("https".equals(route.scheme)){
        javax.net.ssl.SSLSocket secure=(javax.net.ssl.SSLSocket)((javax.net.ssl.SSLSocketFactory)javax.net.ssl.SSLSocketFactory.getDefault())
          .createSocket(socket,route.host.getHostAddress(),route.port,true);
        socket=secure;opened.accept(socket);javax.net.ssl.SSLParameters parameters=secure.getSSLParameters();
        parameters.setEndpointIdentificationAlgorithm("HTTPS");secure.setSSLParameters(parameters);secure.startHandshake();
      }
      if(!permit.getAsBoolean()||!desktopLanCurrent(c,route,windows,phone))throw new java.io.IOException("Original authenticated desktop LAN changed");
      admitted=true;return socket;
    }finally{if(!admitted)try{socket.close();}catch(java.io.IOException ignored){}}
  }
  private static boolean tunnelUp() throws Exception{
    return backend!=null&&backend.getState(TUNNEL)==Tunnel.State.UP;
  }
  static boolean configured(Context context){
    return !pref(context).getString("encrypted_configuration","").isEmpty();
  }
  static synchronized String reserveProviderEnrollment(Activity owner)throws Exception{
    requireLocal(owner);
    if(configured(owner)||TRANSITION.get()||tunnelUp())
      throw new IllegalStateException("Existing VPN configuration or operation");
    String attempt=java.util.UUID.randomUUID().toString();
    if(!pref(owner).edit().putString("provider_attempt",attempt)
        .putString("provider_enrollment_state","registering").commit())
      throw new IllegalStateException("Could not persist enrollment reservation");
    return attempt;
  }
  static synchronized void completeProviderEnrollment(Context context,String attempt,String text)throws Exception{
    if(!VpnEvidencePolicy.mayCommitEnrollment(attempt,pref(context).getString("provider_attempt",""),
          configured(context),TRANSITION.get(),tunnelUp()))
      throw new IllegalStateException("Enrollment superseded by newer VPN state");
    // Authorization was recorded in the foreground before registration began.
    // Saving the profile is not activating a VPN or approving Android consent.
    storeConfiguration(context,text,true,"configured");
    ControlEventJournal.write(context,"vpn_config_imported","owner_ui",
        "completed","provider_profile_full_tunnel",0);
  }
  static synchronized void failProviderEnrollment(Context context,String attempt){
    if(attempt.equals(pref(context).getString("provider_attempt",""))){
      pref(context).edit().remove("provider_attempt")
          .putString("provider_enrollment_state","failed_or_unknown").commit();
    }
  }
  private static void storeConfiguration(Context context,String text,boolean full,String enrollment)throws Exception{
    parseAndValidate(text,full);
    // Keep the existing Keystore and single encrypted configuration.
    String encrypted=encrypt(text);
    if(!pref(context).edit().putString("encrypted_configuration",encrypted)
        .putBoolean("allow_full_tunnel",full).remove("provider_attempt").remove("requested_exit_country").remove(LOCKDOWN_PROFILE).remove(MANAGED_EXPIRY).remove(MANAGED_PENDING)
        .putString("provider_enrollment_state",enrollment).commit())
      throw new IllegalStateException("Could not save encrypted config");
  }
  static synchronized String[] savedExitNames(Context c)throws Exception{
    JSONObject profiles=new JSONObject(pref(c).getString("saved_exits","{}"));
    java.util.List<String> names=new java.util.ArrayList<>();
    profiles.keys().forEachRemaining(names::add);
    java.util.Collections.sort(names,String.CASE_INSENSITIVE_ORDER);
    return names.toArray(new String[0]);
  }
  private static String exitProfileIdentity(String encrypted,boolean full)throws Exception{
    if(encrypted.isEmpty())return "";
    byte[] digest=java.security.MessageDigest.getInstance("SHA-256")
        .digest(((full?"full\n":"private\n")+encrypted).getBytes(StandardCharsets.UTF_8));
    return Base64.encodeToString(digest,Base64.NO_WRAP|Base64.URL_SAFE);
  }
  static String exitProfileIdentity(Context c)throws Exception{
    if(runtimeProfileUncertain)return "";
    SharedPreferences settings=pref(c);
    return exitProfileIdentity(settings.getString("encrypted_configuration",""),
                               settings.getBoolean("allow_full_tunnel",false));
  }
  static synchronized String requestedExitCountry(Context c){
    SharedPreferences settings=pref(c);
    String code=settings.getString("requested_exit_country","");
    return settings.getBoolean("allow_full_tunnel",false)&&VpnEvidencePolicy.validExitCountry(code)?code:"";
  }
  static synchronized void setRequestedExitCountry(Activity owner,String profile,String country)throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||tunnelUp())throw new IllegalStateException("Disconnect before changing the country target");
    SharedPreferences settings=pref(owner);
    if(!settings.getBoolean("allow_full_tunnel",false)||
        !VpnEvidencePolicy.sameExitProfile(profile,exitProfileIdentity(owner)))
      throw new IllegalStateException("The selected provider profile changed");
    if(!country.isEmpty()&&!VpnEvidencePolicy.validExitCountry(country))
      throw new IllegalArgumentException("Invalid country target");
    if(!settings.edit().putString("requested_exit_country",country).commit())
      throw new java.io.IOException("Could not save the requested country");
  }
  static synchronized String savedExitTarget(Context c,String name)throws Exception{
    JSONObject row=new JSONObject(pref(c).getString("saved_exits","{}")).optJSONObject(name);
    String code=row==null?"":row.optString("target_country","");
    return row!=null&&row.optBoolean("full")&&VpnEvidencePolicy.validExitCountry(code)?code:"";
  }
  // Store only the corroborated country and timestamp, never a public IP
  // or any key. Measuring a direct connection cannot label a tunnel.
  static synchronized boolean recordExitObservation(Context c,String observedProfile,long tunnelGeneration,
      long observedUnderlay,String country,long observedMillis,String familyEvidence)throws Exception{
    boolean dualFamily="IPv4 and IPv6".equals(familyEvidence);
    if(!VpnEvidencePolicy.sameExitProfile(observedProfile,exitProfileIdentity(c))||
       (!country.isEmpty()&&!VpnEvidencePolicy.validExitCountry(country))||
       (dualFamily&&country.isEmpty())||observedMillis<=0||TRANSITION.get()||!tunnelUp()||
       tunnelGeneration!=TUNNEL_GENERATION.get()||observedUnderlay!=underlayGeneration())return false;
    SharedPreferences settings=pref(c);
    JSONObject stored=new JSONObject(settings.getString("saved_exit_observations_v1","{}"));
    JSONObject profiles=new JSONObject(settings.getString("saved_exits","{}"));
    JSONObject keep=new JSONObject();
    java.util.Iterator<String> names=profiles.keys();
    while(names.hasNext()){
      JSONObject row=profiles.getJSONObject(names.next());
      String id=exitProfileIdentity(row.getString("profile"),row.getBoolean("full"));
      JSONObject known=stored.optJSONObject(id);
      if(known!=null)keep.put(id,known);
    }
    keep.put(observedProfile,new JSONObject().put("country",country).put("observed_ms",observedMillis)
      .put("dual_family",dualFamily).put("family_conflict","conflict".equals(familyEvidence)));
    return settings.edit().putString("saved_exit_observations_v1",keep.toString()).commit();
  }
  static synchronized JSONObject savedExitObservation(Context c,String name)throws Exception{
    SharedPreferences settings=pref(c);
    JSONObject row=new JSONObject(settings.getString("saved_exits","{}")).optJSONObject(name);
    if(row==null)return null;
    String id=exitProfileIdentity(row.getString("profile"),row.getBoolean("full"));
    JSONObject stored=new JSONObject(settings.getString("saved_exit_observations_v1","{}")).optJSONObject(id);
    return stored!=null&&stored.optLong("observed_ms")>0?new JSONObject()
        .put("country",stored.optString("country")).put("observed_ms",stored.getLong("observed_ms"))
        .put("dual_family",stored.optBoolean("dual_family")).put("family_conflict",stored.optBoolean("family_conflict")):null;
  }
  record RegionalExit(String name,String profile,String country,long observedMillis){}
  static synchronized List<RegionalExit> regionCandidates(Context c)throws Exception{
    SharedPreferences settings=pref(c);
    JSONObject profiles=new JSONObject(settings.getString("saved_exits","{}"));
    JSONObject observations=new JSONObject(settings.getString("saved_exit_observations_v1","{}"));
    long now=System.currentTimeMillis();
    java.util.Map<String,RegionalExit> recent=new java.util.TreeMap<>();
    for(String name:savedExitNames(c)){
      JSONObject row=profiles.getJSONObject(name);
      // Opt-in saved full-phone provider profiles only. WARP is not a country selector.
      if(!row.optBoolean("full")||!"manual_profile".equals(row.optString("source")))continue;
      String id=exitProfileIdentity(row.getString("profile"),true);
      JSONObject observation=observations.optJSONObject(id);
      if(observation==null||observation.optBoolean("family_conflict"))continue;
      String country=observation.optString("country","");
      long when=observation.optLong("observed_ms",-1);
      // A verified location may qualify an older, unlabeled profile. Do not
      // silently retarget a saved location when its measured country differs.
      String target=row.optString("target_country","");
      if(!VpnEvidencePolicy.eligibleRegionalExit(target.isEmpty()?country:target,country,
          observation.optBoolean("dual_family"),when,now))continue;
      RegionalExit preceding=recent.get(country);
      if(preceding==null||when>preceding.observedMillis())
        recent.put(country,new RegionalExit(name,id,country,when));
    }
    return List.copyOf(recent.values());
  }
  record DefaultRegionalConnection(String profile,String country){}
  private static boolean currentManualFull(SharedPreferences settings){
    return settings.getBoolean("allow_full_tunnel",false)&&
      "manual_profile".equals(settings.getString("provider_enrollment_state",""))&&
      !settings.getString("encrypted_configuration","").isEmpty();
  }
  private static boolean usableManagedLease(SharedPreferences prefs,long minimumRemaining){
    if(!MANAGED_SOURCE.equals(prefs.getString("provider_enrollment_state","")))return false;
    long now=System.currentTimeMillis(),expiry=prefs.getLong(MANAGED_EXPIRY,0L);
    return expiry>now&&expiry-now>=minimumRemaining&&expiry-now<=24L*60*60*1000;
  }
  static synchronized DefaultRegionalConnection importedProviderConnection(Context c)throws Exception{
    if(TRANSITION.get()||tunnelUp())return null;
    ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
    Network net=cm==null?null:cm.getActiveNetwork();
    NetworkCapabilities route=net==null?null:cm.getNetworkCapabilities(net);
    if(route==null||route.hasTransport(NetworkCapabilities.TRANSPORT_VPN))return null;
    SharedPreferences settings=pref(c);
    // This permission applies only to a locally imported full profile with
    // an explicitly declared target, never a fetched managed lease.
    String target=requestedExitCountry(c);
    if(!currentManualFull(settings)||target.isEmpty())return null;
    String profile=exitProfileIdentity(c);
    JSONObject seen=new JSONObject(settings.getString("saved_exit_observations_v1","{}")).optJSONObject(profile);
    if(profile.isEmpty()||seen!=null&&(seen.optBoolean("family_conflict")||
        seen.optBoolean("dual_family")&&!target.equals(seen.optString("country",""))))return null;
    return new DefaultRegionalConnection(profile,target);
  }
  static synchronized String importProviderDocument(Activity owner,String text,String declaredCountry)throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||tunnelUp())throw new IllegalStateException("Disconnect before importing");
    if(!VpnEvidencePolicy.validExitCountry(declaredCountry))throw new IllegalArgumentException("Invalid country");
    parseAndValidate(text,true); // No repair, DNS rewrite or IPv6 bypass for vendor files.
    String encrypted=encrypt(text);
    SharedPreferences settings=pref(owner);
    JSONObject profiles=new JSONObject(settings.getString("saved_exits","{}"));
    if(profiles.length()>=32)throw new IllegalStateException("No free saved profile slot");
    String label="Provider "+declaredCountry;
    for(int i=2;profiles.has(label);i++)label="Provider "+declaredCountry+" "+i;
    profiles.put(label,new JSONObject().put("profile",encrypted).put("full",true)
        .put("target_country",declaredCountry).put("source","manual_profile"));
    if(!settings.edit().putString("saved_exits",profiles.toString())
        .putString("encrypted_configuration",encrypted).putBoolean("allow_full_tunnel",true)
        .putString("provider_enrollment_state","manual_profile").putString("requested_exit_country",declaredCountry)
        .remove("provider_attempt").remove(LOCKDOWN_PROFILE).remove(MANAGED_EXPIRY).commit())
      throw new java.io.IOException("Could not save encrypted provider profile");
    ControlEventJournal.write(owner,"vpn_config_imported","owner_ui","completed","full_tunnel",0);
    return label;
  }
  static synchronized String[] providerDocumentNames(Context c)throws Exception{
    JSONObject profiles=new JSONObject(pref(c).getString("saved_exits","{}"));
    java.util.List<String> names=new ArrayList<>();
    for(String name:savedExitNames(c)){
      JSONObject row=profiles.getJSONObject(name);
      if("manual_profile".equals(row.optString("source"))&&row.optBoolean("full")&&
          VpnEvidencePolicy.validExitCountry(row.optString("target_country")))names.add(name);
    }
    return names.toArray(new String[0]);
  }
  static synchronized void selectProviderDocument(Activity owner,String label)throws Exception{
    if(!java.util.Arrays.asList(providerDocumentNames(owner)).contains(label))
      throw new java.io.IOException("Saved provider profile no longer available");
    selectExit(owner,label);
  }
  static synchronized boolean hasSavedRegionalDefault(Context c)throws Exception{
    return currentManualFull(pref(c))||usableManagedLease(pref(c),120000L)||!regionCandidates(c).isEmpty();
  }
  // Read only: a status check must never create a credential or enable
  // remote access. The identity binds both halves of the original pairing.
  static String regionalPairing(Context context)throws Exception{
    if(!context.getSharedPreferences("agent",Context.MODE_PRIVATE)
        .getBoolean(AgentService.PREF_REMOTE_ENABLED,false))return "";
    return currentPairingIdentity(context);
  }
  static synchronized ManagedRegionalProvisioner.Pending reserveManagedDefault(Activity owner,String expectedPairing)throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||tunnelUp()||!ManagedRegionalProvisioner.available())
      throw new ManagedRegionalProvisioner.Rejected("The computer connection is unavailable.");
    SharedPreferences settings=pref(owner);
    String prior=exitProfileIdentity(owner),paired=regionalPairing(owner);
    if(paired.isEmpty()||!paired.equals(expectedPairing))
      throw new ManagedRegionalProvisioner.Rejected("Your computer connection changed. Try again.");
    String sealed=settings.getString(MANAGED_PENDING,"");
    if(!sealed.isEmpty()){
      JSONObject previous=new JSONObject(decryptConfiguration(sealed));
      // Local wall time cannot establish whether the broker issued or
      // retired a peer. Retry the same request for this pairing and profile
      // until an exact retirement receipt or successful publication.
      if(prior.equals(previous.optString("prior"))&&paired.equals(previous.optString("pairing")))
        return new ManagedRegionalProvisioner.Pending(previous.getString("id"),previous.getString("public"),
            previous.getString("private"),prior,paired);
    }
    com.wireguard.crypto.KeyPair keys=new com.wireguard.crypto.KeyPair();
    ManagedRegionalProvisioner.Pending pending=new ManagedRegionalProvisioner.Pending(
      java.util.UUID.randomUUID().toString().replace("-",""),keys.getPublicKey().toBase64(),
      keys.getPrivateKey().toBase64(),prior,paired);
    JSONObject record=new JSONObject().put("id",pending.id()).put("public",pending.publicKey())
      .put("private",pending.privateKey()).put("prior",prior).put("pairing",paired).put("created",System.currentTimeMillis());
    if(!settings.edit().putString(MANAGED_PENDING,encrypt(record.toString())).commit())
      throw new java.io.IOException("Could not preserve the regional enrollment attempt.");
    return pending;
  }
  static String regionalEnrollmentBearer(Context context,String expectedPairing)throws Exception{
    String bearer=context.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token","");
    if(expectedPairing.isEmpty()||!expectedPairing.equals(pairingIdentity(context,bearer))||
        !expectedPairing.equals(regionalPairing(context)))
      throw new ManagedRegionalProvisioner.Rejected("Your computer connection changed. Try again.");
    return bearer;
  }
  static synchronized void forgetEndedRegionalAttempt(Activity owner,ManagedRegionalProvisioner.Pending pending)throws Exception{
    requireLocal(owner);
    SharedPreferences settings=pref(owner);
    String sealed=settings.getString(MANAGED_PENDING,"");
    if(sealed.isEmpty()||!pending.pairing().equals(currentPairingIdentity(owner)))return;
    JSONObject saved=new JSONObject(decryptConfiguration(sealed));
    if(pending.id().equals(saved.getString("id"))&&pending.publicKey().equals(saved.getString("public"))&&
        pending.pairing().equals(saved.getString("pairing"))&&!settings.edit().remove(MANAGED_PENDING).commit())
      throw new java.io.IOException("Could not clear the retired regional enrollment.");
  }
  static synchronized DefaultRegionalConnection acceptManagedDefault(Activity owner,ManagedRegionalProvisioner.Pending pending,
      ManagedRegionalProvisioner.Lease lease,String directCountry,long directEpoch)throws Exception{
    requireLocal(owner);
    ConnectivityManager cm=owner.getSystemService(ConnectivityManager.class);
    Network androidNet=cm==null?null:cm.getActiveNetwork();
    NetworkCapabilities route=androidNet==null?null:cm.getNetworkCapabilities(androidNet);
    if(TRANSITION.get()||tunnelUp()||route==null||route.hasTransport(NetworkCapabilities.TRANSPORT_VPN)||
        !pending.priorProfile().equals(exitProfileIdentity(owner))||
        !pending.pairing().equals(regionalPairing(owner))||
        !ControlVpnVerification.sameDirectCountryBaseline(owner,directCountry,directEpoch)||
        !VpnEvidencePolicy.validExitCountry(lease.country())||directCountry.equals(lease.country())||
        lease.expiry()-System.currentTimeMillis()<120000L)
      throw new ManagedRegionalProvisioner.Rejected("The direct connection changed before the lease could be used.");
    SharedPreferences settings=pref(owner);
    JSONObject saved=new JSONObject(decryptConfiguration(settings.getString(MANAGED_PENDING,"")));
    if(!pending.id().equals(saved.getString("id"))||!pending.publicKey().equals(saved.getString("public")))
      throw new java.io.IOException("The lease reservation changed.");
    parseAndValidate(lease.configuration(),true);
    String encrypted=encrypt(lease.configuration());
    SharedPreferences.Editor publish=settings.edit().putString("encrypted_configuration",encrypted)
      .putString("provider_enrollment_state",MANAGED_SOURCE).putBoolean("allow_full_tunnel",true)
      .putString("requested_exit_country",lease.country()).putLong(MANAGED_EXPIRY,lease.expiry())
      .remove(MANAGED_PENDING).remove(LOCKDOWN_PROFILE).remove("provider_attempt");
    String prior=settings.getString("encrypted_configuration","");
    if(!prior.isEmpty()&&!MANAGED_SOURCE.equals(settings.getString("provider_enrollment_state","")))
      publish.putString("previous_owner_configuration",prior)
        .putString("previous_owner_configuration_source",settings.getString("provider_enrollment_state",""))
        .putBoolean("previous_owner_configuration_full",settings.getBoolean("allow_full_tunnel",false))
        .putString("previous_owner_configuration_target",settings.getString("requested_exit_country",""));
    if(!publish.commit())throw new java.io.IOException("Could not securely save the regional lease.");
    return new DefaultRegionalConnection(exitProfileIdentity(encrypted,true),lease.country());
  }
  static synchronized DefaultRegionalConnection prepareRegionalDefault(Activity owner,String directCountry)throws Exception{
    requireLocal(owner);
    if(!VpnEvidencePolicy.validExitCountry(directCountry)||TRANSITION.get()||tunnelUp())return null;
    SharedPreferences settings=pref(owner);
    String target=requestedExitCountry(owner);
    DefaultRegionalConnection imported=importedProviderConnection(owner);
    if(imported!=null&&!directCountry.equals(imported.country()))return imported;
    RegionalExit best=null;
    for(RegionalExit candidate:regionCandidates(owner)){
      if(VpnEvidencePolicy.betterDefaultRegion(directCountry,target,candidate.country(),candidate.observedMillis(),
          best==null?"":best.country(),best==null?-1:best.observedMillis()))best=candidate;
    }
    if(best!=null){
      selectRegionalExit(owner,best);
      return new DefaultRegionalConnection(best.profile(),best.country());
    }
    boolean managed=usableManagedLease(settings,120000L);
    if(managed&&(!VpnEvidencePolicy.validExitCountry(target)||directCountry.equals(target)))return null;
    if(!managed&&(!currentManualFull(settings)||VpnEvidencePolicy.validExitCountry(target)))return null;
    String profile=exitProfileIdentity(owner);
    JSONObject seen=new JSONObject(settings.getString("saved_exit_observations_v1","{}")).optJSONObject(profile);
    if(seen!=null&&(seen.optBoolean("family_conflict")||directCountry.equals(seen.optString("country"))))return null;
    // The existing owner-loaded connection may be checked once even
    // without historical results. Never try a same-country target.
    if(directCountry.equals(target))target="";
    if(!target.equals(requestedExitCountry(owner)))setRequestedExitCountry(owner,profile,target);
    return new DefaultRegionalConnection(profile,target);
  }
  static synchronized RegionalExit defaultProtectedAlternative(Context c)throws Exception{
    String current=exitProfileIdentity(c);
    String directCountry=ControlVpnVerification.retainedDirectCountry(c);
    if(current.isEmpty()||!VpnEvidencePolicy.validExitCountry(directCountry))return null;
    JSONObject currentEvidence=new JSONObject(pref(c).getString("saved_exit_observations_v1","{}")).optJSONObject(current);
    if(currentEvidence==null||currentEvidence.optBoolean("family_conflict"))return null;
    String country=currentEvidence.optString("country","");
    if(!VpnEvidencePolicy.eligibleRegionalExit(country,country,currentEvidence.optBoolean("dual_family"),
        currentEvidence.optLong("observed_ms",-1),System.currentTimeMillis()))return null;
    RegionalExit best=null;
    for(RegionalExit candidate:regionCandidates(c)){
      if(!candidate.profile().equals(current)&&!candidate.country().equals(country)&&!candidate.country().equals(directCountry)&&
         (best==null||candidate.observedMillis()>best.observedMillis()))best=candidate;
    }
    return best;
  }
  static synchronized void selectRegionalExit(Activity owner,RegionalExit expected)throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||tunnelUp())throw new IllegalStateException("Disconnect before switching exits");
    ConnectivityManager cm=owner.getSystemService(ConnectivityManager.class);
    Network current=cm==null?null:cm.getActiveNetwork();
    NetworkCapabilities caps=current==null?null:cm.getNetworkCapabilities(current);
    if(caps==null||caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN))
      throw new IllegalStateException("A direct Android connection is required before switching exits");
    if(!regionCandidates(owner).contains(expected))throw new IllegalStateException("The saved regional evidence changed");
    SharedPreferences settings=pref(owner);
    JSONObject row=new JSONObject(settings.getString("saved_exits","{}")).getJSONObject(expected.name());
    if(!settings.edit().putString("encrypted_configuration",row.getString("profile"))
       .putBoolean("allow_full_tunnel",true).remove("provider_attempt").remove(LOCKDOWN_PROFILE)
       .putString("requested_exit_country",expected.country())
       .putString("provider_enrollment_state",row.getString("source")).commit())
      throw new java.io.IOException("Could not select this regional exit");
  }
  private static boolean androidBlocksOutsideVpn(GoBackend instance){
    try{return instance!=null&&instance.isAlwaysOn()&&instance.isLockdownEnabled();}
    catch(Exception|LinkageError unavailable){return false;}
  }
  static synchronized boolean rememberForAndroidLockdown(Activity owner)throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||!pref(owner).getBoolean("allow_full_tunnel",false)||!tunnelUp()||
        !ControlVpnVerification.installedFullRoute(owner))return false;
    String profile=exitProfileIdentity(owner);
    return !profile.isEmpty()&&pref(owner).edit().putString(LOCKDOWN_PROFILE,profile).commit();
  }

  static void registerAndroidAlwaysOn(Context context){
    Context app=context.getApplicationContext();
    GoBackend.setAlwaysOnCallback(()->{
      if(!beginNexusObservedTransition())return;
      WORKER.execute(()->{
        try{
          if(tunnelUp()||VpnService.prepare(app)!=null)return;
          SharedPreferences settings=pref(app);
          String profile=exitProfileIdentity(app);
          if(profile.isEmpty()||!profile.equals(settings.getString(LOCKDOWN_PROFILE,""))||
             !settings.getBoolean("allow_full_tunnel",false)||
             (MANAGED_SOURCE.equals(settings.getString("provider_enrollment_state",""))&&!usableManagedLease(settings,60000L)))return;
          GoBackend instance=backend;
          if(instance==null){instance=new GoBackend(app);backend=instance;}
          if(!androidBlocksOutsideVpn(instance))return;
          Config exact=parseAndValidate(decrypt(app),true);
          if(instance.setState(TUNNEL,Tunnel.State.UP,exact)!=Tunnel.State.UP)
            throw new IllegalStateException("always_on_start_failed");
          long until=android.os.SystemClock.elapsedRealtime()+8000L;
          while(!ControlVpnVerification.installedFullRoute(app)&&android.os.SystemClock.elapsedRealtime()<until)
            Thread.sleep(250L);
          if(!ControlVpnVerification.installedFullRoute(app)){
            // Android blocks direct traffic, but this is not an admitted full route.
            if(androidBlocksOutsideVpn(instance))instance.setState(TUNNEL,Tunnel.State.DOWN,null);
            else runtimeProfileUncertain=true;
            throw new IllegalStateException("always_on_route_unverified");
          }
          String identity=currentPairingIdentity(app);
          if(!identity.isEmpty())scheduleNativeRefresh(app,TUNNEL_GENERATION.get(),identity,2L);
          lastErrorCode="";
        }catch(Exception|LinkageError unavailable){
          lastErrorCode="always_on_restore_unverified";
        }finally{
          endNexusObservedTransition();AgentService.refreshPairedAddress();PhoneDirectMcp.networkChanged();
        }
      });
    });
  }

  static boolean canSwitchProtected(Context c){
    try{
      return !TRANSITION.get()&&!runtimeProfileUncertain&&pref(c).getBoolean("allow_full_tunnel",false)&&tunnelUp()&&activeLan==null&&
        androidBlocksOutsideVpn(backend)&&status(c).optBoolean("control_coexistence_roundtrip_verified");
    }catch(Exception unavailable){return false;}
  }

  static void switchProtected(Activity owner,RegionalExit choice,Consumer<String> report){
    requireLocal(owner);
    Context c=owner.getApplicationContext();
    if(!canSwitchProtected(c)||!beginNexusObservedTransition()){
      report.accept("No switch started. Android’s block-without-VPN setting and a verified Windows relay are required.");return;
    }
    WORKER.execute(()->{
      GoBackend instance=backend;
      Config original=null;
      boolean attempted=false,completed=false;
      String refreshIdentity="";
      long refreshGeneration=-1;
      String message;
      try{
        String profile=exitProfileIdentity(c),identity=currentPairingIdentity(c);
        String directCountry=ControlVpnVerification.retainedDirectCountry(c);
        long oldGeneration=TUNNEL_GENERATION.get();
        if(profile.isEmpty()||identity.isEmpty()||directCountry.isEmpty()||directCountry.equals(choice.country())||profile.equals(choice.profile())||
            !regionCandidates(c).contains(choice)||!androidBlocksOutsideVpn(instance)||activeLan!=null||
            probeNativeReturn(c,true,identity)==null||!ControlVpnVerification.installedFullRoute(c))
          throw new IllegalStateException("switch_admission_changed");
        SharedPreferences settings=pref(c);
        JSONObject row=new JSONObject(settings.getString("saved_exits","{}")).getJSONObject(choice.name());
        String encrypted=row.getString("profile");
        if(!choice.profile().equals(exitProfileIdentity(encrypted,true)))
          throw new IllegalStateException("switch_target_changed");
        original=parseAndValidate(decrypt(c),true);
        Config next=parseAndValidate(decryptConfiguration(encrypted),true);
        ControlVpnVerification.RotationSample before=ControlVpnVerification.rotationSample(c,oldGeneration);
        if(!androidBlocksOutsideVpn(instance)||!profile.equals(exitProfileIdentity(c))||
            TUNNEL_GENERATION.get()!=oldGeneration||!identity.equals(currentPairingIdentity(c))||
            before.country().equals(choice.country())||!directCountry.equals(ControlVpnVerification.retainedDirectCountry(c))||
            !regionCandidates(c).contains(choice))
          throw new IllegalStateException("switch_authority_changed");
        attempted=true;connectionState="switching_region";
        if(instance.setState(TUNNEL,Tunnel.State.UP,next)!=Tunnel.State.UP)
          throw new IllegalStateException("switch_start_unverified");
        runtimeProfileUncertain=true;
        long nextGeneration=TUNNEL_GENERATION.get();
        if(nextGeneration==oldGeneration||!androidBlocksOutsideVpn(instance))throw new IllegalStateException("switch_route_unverified");
        NativeRoute fresh=awaitNativeReturn(c,true,identity,45000L);
        if(fresh==null||!ControlVpnVerification.installedFullRoute(c))
          throw new IllegalStateException("switch_control_route_unverified");
        ControlVpnVerification.RotationSample after=ControlVpnVerification.rotationSample(c,nextGeneration);
        synchronized(LAN_LOCK){
          if(!androidBlocksOutsideVpn(instance)||TUNNEL_GENERATION.get()!=nextGeneration||!nativeRouteCurrent(c,fresh)||
              !directCountry.equals(ControlVpnVerification.retainedDirectCountry(c))||directCountry.equals(after.country())||
              before.country().equals(after.country())||!VpnEvidencePolicy.verifiedRegionalSwitch(choice.country(),before.country(),after.country(),
                before.physical(),after.physical(),before.underlay(),after.underlay(),
                before.ipv4(),before.ipv6(),after.ipv4(),after.ipv6()))
            throw new IllegalStateException("switch_country_or_windows_unverified");
          SharedPreferences.Editor publish=settings.edit().putString("encrypted_configuration",encrypted)
              .putBoolean("allow_full_tunnel",true).putString("requested_exit_country",choice.country())
              .putString("provider_enrollment_state",row.getString("source"));
          if(profile.equals(settings.getString(LOCKDOWN_PROFILE,"")))publish.putString(LOCKDOWN_PROFILE,choice.profile());
          if(!publish.commit())
            throw new java.io.IOException("switch_configuration_not_saved");
          runtimeProfileUncertain=false;coexistenceProof=new CoexistenceProof(null,fresh,nextGeneration);
          connectionState="tunnel_up";lastErrorCode="";completed=true;
        }
        refreshIdentity=identity;refreshGeneration=nextGeneration;
        message="Switched to "+new java.util.Locale("",choice.country()).getDisplayCountry()+
            ". IPv4 and IPv6 changed and the Windows relay responded.";
      }catch(Exception|LinkageError unavailable){
        if(!attempted)message="No switch started. The previous connection was left in place.";
        else{
          message="Switch outcome unverified. Control did not disconnect to a direct route.";
          runtimeProfileUncertain=true;coexistenceProof=null;lastErrorCode="protected_switch_unverified";
          // Do not tear down a live tunnel if Android stopped blocking direct
          // traffic. In that case the active profile stays explicitly unknown.
          if(original!=null&&androidBlocksOutsideVpn(instance)){
            try{
              if(instance.setState(TUNNEL,Tunnel.State.UP,original)==Tunnel.State.UP&&androidBlocksOutsideVpn(instance)&&
                  ControlVpnVerification.installedFullRoute(c)){
                runtimeProfileUncertain=false;connectionState="tunnel_up";
                String identity=currentPairingIdentity(c);long restored=TUNNEL_GENERATION.get();
                NativeRoute release=awaitNativeReturn(c,true,identity,15000L);
                if(nativeRouteCurrent(c,release)){
                  coexistenceProof=new CoexistenceProof(null,release,restored);
                  scheduleNativeRefresh(c,restored,identity,5L);
                }
                message="The requested exit was not verified. The previous WireGuard profile was restored.";
              }
            }catch(Exception|LinkageError recovery){runtimeProfileUncertain=true;}
          }
        }
      }finally{
        endNexusObservedTransition();AgentService.refreshPairedAddress();PhoneDirectMcp.networkChanged();
      }
      if(completed&&refreshGeneration>=0){
        try{scheduleNativeRefresh(c,refreshGeneration,refreshIdentity,5L);}
        catch(java.util.concurrent.RejectedExecutionException ignored){}
      }
      ControlEventJournal.write(c,"vpn_region_switch","owner_ui",completed?"completed":"unverified",
        completed?"dual_family_and_relay_verified":"no_new_verified_exit",0);
      final String result=message;
      MAIN.post(()->report.accept(result));
    });
  }

  static synchronized void rememberExit(Activity owner,String label)throws Exception{
    requireLocal(owner);
    String name=label.strip();
    if(name.isEmpty()||name.length()>64||name.chars().anyMatch(Character::isISOControl))
      throw new IllegalArgumentException("Enter a name between 1 and 64 characters");
    SharedPreferences settings=pref(owner);
    String encrypted=settings.getString("encrypted_configuration","");
    if(encrypted.isEmpty())throw new IllegalStateException("Configure a tunnel first");
    JSONObject saved=new JSONObject(settings.getString("saved_exits","{}"));
    if(saved.has(name))throw new IllegalArgumentException("This exit name is already in use");
    if(saved.length()>=32)throw new IllegalArgumentException("The saved exit list is full");
    saved.put(name,new JSONObject().put("profile",encrypted)
      .put("full",settings.getBoolean("allow_full_tunnel",false))
      .put("target_country",requestedExitCountry(owner))
      .put("source",settings.getString("provider_enrollment_state","manual_profile")));
    if(!settings.edit().putString("saved_exits",saved.toString()).commit())
      throw new java.io.IOException("Could not save this exit");
  }
  static synchronized void selectExit(Activity owner,String name)throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||tunnelUp())throw new IllegalStateException("Disconnect before switching exits");
    SharedPreferences settings=pref(owner);
    JSONObject row=new JSONObject(settings.getString("saved_exits","{}")).getJSONObject(name);
    if(!settings.edit().putString("encrypted_configuration",row.getString("profile"))
       .putBoolean("allow_full_tunnel",row.getBoolean("full")).remove("provider_attempt").remove(LOCKDOWN_PROFILE)
       .putString("requested_exit_country",savedExitTarget(owner,name))
       .putString("provider_enrollment_state",row.getString("source")).commit())
      throw new java.io.IOException("Could not select this exit");
  }
  static synchronized void importLocally(Activity owner,String text,boolean allowFullTunnel)
      throws Exception{
    requireLocal(owner);
    if(TRANSITION.get()||tunnelUp())
      throw new IllegalStateException("Disconnect the existing tunnel before replacing its configuration");
    storeConfiguration(owner,text,allowFullTunnel,"manual_profile");
    ControlEventJournal.write(owner,"vpn_config_imported","owner_ui",
      "completed",allowFullTunnel?"full_tunnel":"private_routes_only",0);
  }
  static Intent consentIntent(Activity owner){
    requireLocal(owner);
    return VpnService.prepare(owner); // Returns non-null for real Android OS dialog.
  }
  private static boolean proveControlAfterActivation(Context c,LanException lan)throws Exception{
    if(lan==null||activeLan!=lan||!pairedLanStillValid(c))return false;
    SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
    String bearer=saved.getString("token",""),phone=existingPhoneToken(c);
    LanRenewalProof proof=new LanRenewalProof(bearer,phone);
    String source;
    try(java.net.DatagramSocket socket=new java.net.DatagramSocket()){
      lan.network.bindSocket(socket);
      socket.connect(lan.host,URI.create(lan.origin).getPort());
      if(!VpnRouteScope.pairedPrivateHost(socket.getLocalAddress().getAddress()))return false;
      source=LanRenewalProof.hex(socket.getLocalAddress().getAddress());
    }
    String nonce=java.util.UUID.randomUUID().toString().replace("-","");
    JSONObject hello=new JSONObject().put("grant",proof.grant).put("nonce",nonce)
      .put("proof",proof.sign("hello",source,nonce,""));
    URL endpoint=new URL(lan.origin+"/api/v1/pair/renew-address");
    HttpURLConnection conn=openPairedPc(c,endpoint);
    String challenge;
    try{
      conn.setConnectTimeout(2500);conn.setReadTimeout(3000);conn.setRequestMethod("POST");conn.setDoOutput(true);
      conn.setRequestProperty("Content-Type","application/json");
      byte[] body=hello.toString().getBytes(StandardCharsets.UTF_8);conn.setFixedLengthStreamingMode(body.length);
      try(java.io.OutputStream out=conn.getOutputStream()){out.write(body);}
      if(conn.getResponseCode()!=200)return false;
      try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(1025);if(raw.length>1024)return false;
        JSONObject receipt=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        challenge=receipt.getString("challenge");
        if(!challenge.matches("[a-f0-9]{32}")||!proof.matches(receipt.getString("proof"),"challenge",source,nonce,challenge))return false;
      }
    }finally{conn.disconnect();}
    if(!pairedLanStillValid(c)||!lan.pairingIdentity.equals(pairingIdentity(c,bearer)))return false;
    // Confirm the observed source address through the same proof. This also
    // renews the Windows callback after an IP change without changing pairing.
    hello.put("challenge",challenge).put("proof",proof.sign("confirm",source,nonce,challenge));
    conn=openPairedPc(c,endpoint);
    try{
      conn.setConnectTimeout(2500);conn.setReadTimeout(3000);conn.setRequestMethod("POST");conn.setDoOutput(true);
      conn.setRequestProperty("Content-Type","application/json");
      byte[] body=hello.toString().getBytes(StandardCharsets.UTF_8);conn.setFixedLengthStreamingMode(body.length);
      try(java.io.OutputStream out=conn.getOutputStream()){out.write(body);}
      if(conn.getResponseCode()!=200)return false;
      try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(1025);if(raw.length>1024)return false;
        JSONObject receipt=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        if(!proof.matches(receipt.getString("proof"),"accepted",source,nonce,challenge))return false;
      }
    }finally{conn.disconnect();}
    return verifyPairedReturn(c,lan);
  }
  /** Called only after the signed two-secret challenge has authenticated
   * the exact paired host. Verify its real return path over normal routes. */
  private static boolean verifyPairedReturn(Context c,LanException lan)throws Exception{
    if(lan==null||activeLan!=lan||!pairedLanStillValid(c)||!AgentService.running||!AgentService.listenerReady)return false;
    SharedPreferences saved=c.getSharedPreferences("control",Context.MODE_PRIVATE);
    String bearer=saved.getString("token","");
    if(!lan.pairingIdentity.equals(pairingIdentity(c,bearer)))return false;
    HttpURLConnection conn=openPairedPc(c,new URL(lan.origin+"/api/v1/phone"));
    try{
      conn.setConnectTimeout(2800);conn.setReadTimeout(4500);conn.setRequestProperty("Authorization","Bearer "+bearer);
      if(conn.getResponseCode()!=200)return false;
      try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(16385);if(raw.length>16384)return false;
        JSONObject receipt=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        JSONObject info=receipt.optJSONObject("info");
        return VpnEvidencePolicy.freshReturnReceipt(receipt.optBoolean("paired"),receipt.optBoolean("reachable"),
          receipt.optString("transport",""),info!=null&&info.optBoolean("ok"))&&pairedLanStillValid(c)&&activeLan==lan;
      }
    }finally{conn.disconnect();}
  }
  /** A signed renewal is not by itself proof that Windows can call back.
   * Refresh the proof after ordinary renewal and a changed physical LAN.
   * Never replace the authorized host or send public traffic outside VPN. */
  static boolean verifyRenewalReturn(Context c,RenewalRoute route){
    if(route==null)return false;
    if(route.original==null)return activeLan==null&&!TRANSITION.get();
    final LanException lan;
    synchronized(LAN_LOCK){
      lan=activeLan;
      if(!renewalProofCurrent(c,route,lan))return false;
    }
    boolean verified=false;
    try{verified=verifyPairedReturn(c,lan);}catch(Exception unavailable){}
    synchronized(LAN_LOCK){
      if(!renewalProofCurrent(c,route,lan))return false;
      if(verified)coexistenceProof=new CoexistenceProof(lan,route.generation);
      else if(coexistenceProof==null||coexistenceProof.nativeRoute==null||
          !nativeRouteCurrent(c,coexistenceProof.nativeRoute))coexistenceProof=null;
      return verified;
    }
  }
  private static boolean renewalProofCurrent(Context c,RenewalRoute route,LanException lan){
    return lan!=null&&activeLan==lan&&route.generation==TUNNEL_GENERATION.get()&&
      !TRANSITION.get()&&lan.network.equals(route.network)&&lan.host.equals(route.host)&&
      lan.origin.equals(route.origin)&&lan.pairingIdentity.equals(route.identity)&&pairedLanStillValid(c);
  }
  /** A real reverse Windows operation must trigger a new Android health RPC
   * on the same registered native session. No heartbeat or LAN fallback can
   * establish this proof. Only the exact active Android Network is admitted. */
  private static final class NativeRoute{
    final Network network;final String mode,identity;final WindowsReverseRpc.Session session;final long underlayGeneration;
    NativeRoute(Network network,String mode,String identity,WindowsReverseRpc.Session session,long underlayGeneration){
      this.network=network;this.mode=mode;this.identity=identity;this.session=session;this.underlayGeneration=underlayGeneration;
    }
  }
  private static String currentPairingIdentity(Context c)throws Exception{
    return pairingIdentity(c,c.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token",""));
  }
  private static boolean nativeRouteCurrent(Context c,NativeRoute route){
    if(route==null)return false;
    try{
      return route.session.current()&&PhoneDirectMcp.boundToNetwork(c,route.network,"self_hosted_"+route.mode)&&
          route.identity.equals(currentPairingIdentity(c))&&
          VpnEvidencePolicy.sameUnderlay(route.underlayGeneration,underlayGeneration());
    }catch(Exception unavailable){return false;}
  }
  private static NativeRoute probeNativeReturn(Context c,boolean vpn,String identity){
    try{
      if(identity.isEmpty()||!identity.equals(currentPairingIdentity(c)))return null;
      long underlay=UNDERLAY_GENERATION.get();
      ConnectivityManager cm=c.getSystemService(ConnectivityManager.class);
      Network network=cm==null?null:cm.getActiveNetwork();
      NetworkCapabilities caps=network==null?null:cm.getNetworkCapabilities(network);
      if(caps==null||caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)!=vpn)return null;
      String mode=vpn?"vpn":caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)?"wifi":
          caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)?"ethernet":
          caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)?"cellular":"";
      WindowsReverseRpc.Session session=WindowsReverseRpc.currentSession();
      if(session==null||mode.isEmpty())return null;
      NativeRoute route=new NativeRoute(network,mode,identity,session,underlay);
      if(!nativeRouteCurrent(c,route))return null;
      String bearer=c.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token","");
      JSONObject receipt=WindowsReverseRpc.requestWindows(c,"GET","/api/v1/phone",bearer,null);
      JSONObject body=receipt.getJSONObject("body"),info=body.optJSONObject("info");
      if(info==null)return null;
      JSONObject remote=info.optJSONObject("remote_transport");
      JSONObject direct=remote==null?null:remote.optJSONObject("direct_mcp");
      if(direct==null)return null;
      boolean admitted=VpnEvidencePolicy.nativeReturnReceipt(receipt.getInt("status"),body.optBoolean("paired"),
          body.optBoolean("reachable"),info.optBoolean("ok"),body.optString("transport",""),mode,
          remote.optString("network",""),direct.optString("route",""),remote.optBoolean("connected"),
          direct.optBoolean("connected"),c.getPackageName().equals(info.optString("control_package",""))&&
          android.os.Build.MODEL.equals(info.optString("device","")));
      return admitted&&nativeRouteCurrent(c,route)?route:null;
    }catch(Exception unavailable){return null;}
  }
  private static NativeRoute awaitNativeReturn(Context c,boolean vpn,String identity,long budgetMs)throws InterruptedException{
    long deadline=android.os.SystemClock.elapsedRealtime()+budgetMs;
    do{
      PhoneDirectMcp.networkChanged();
      NativeRoute proof=probeNativeReturn(c,vpn,identity);
      if(proof!=null)return proof;
      if(android.os.SystemClock.elapsedRealtime()>=deadline)break;
      Thread.sleep(700L);
    }while(true);
    return null;
  }
  private static boolean refreshEpoch(Context c,long generation,String identity){
    try{return generation==TUNNEL_GENERATION.get()&&tunnelUp()&&
        !identity.isEmpty()&&identity.equals(currentPairingIdentity(c));}
    catch(Exception unavailable){return false;}
  }
  private static boolean refreshNativeProof(Context c,long generation,String identity){
    if(TRANSITION.get()||!refreshEpoch(c,generation,identity))return false;
    PhoneDirectMcp.networkChanged();
    // Even a tunnel admitted through LAN can recover through authenticated WSS.
    NativeRoute proof=probeNativeReturn(c,true,identity);
    synchronized(LAN_LOCK){
      if(TRANSITION.get()||!refreshEpoch(c,generation,identity))return false;
      if(nativeRouteCurrent(c,proof)){
        coexistenceProof=new CoexistenceProof(activeLan,proof,generation);return true;
      }
      CoexistenceProof previous=coexistenceProof;
      long age=previous==null?-1L:android.os.SystemClock.elapsedRealtime()-previous.observedElapsed;
      boolean preserve=previous!=null&&previous.nativeRoute==null&&previous.lan!=null&&
          VpnEvidencePolicy.currentCoexistenceProof(true,false,previous.generation,generation,
              activeLan==previous.lan,pairedLanStillValid(c),age,COEXISTENCE_MAX_AGE_MS);
      if(!preserve)coexistenceProof=null;
      return preserve;
    }
  }
  private static void scheduleNativeRefresh(Context c,long generation,String identity,long delay){
    PROOF_WORKER.schedule(()->{
      if(!refreshEpoch(c,generation,identity))return;
      boolean valid=refreshNativeProof(c,generation,identity);
      scheduleNativeRefresh(c,generation,identity,TRANSITION.get()?2L:valid?20L:5L);
    },delay,java.util.concurrent.TimeUnit.SECONDS);
  }
  // Connectivity callbacks are observations only: no route exclusions,
  // credential changes, VPN restarts or public traffic are performed here.
  static long underlayGeneration(){return UNDERLAY_GENERATION.get();}
  static void observedPhysicalRouteChange(Context owner){
    UNDERLAY_GENERATION.incrementAndGet();
    ControlNexusRoutePublisher.changed();
    if(backend!=null)queueUnderlayProbe(owner.getApplicationContext());
  }
  private static void queueUnderlayProbe(Context c){
    if(!UNDERLAY_PROBE_PENDING.compareAndSet(false,true))return;
    PROOF_WORKER.schedule(()->{
      long observed=UNDERLAY_GENERATION.get();
      try{
        if(!TRANSITION.get()&&tunnelUp())
          refreshNativeProof(c,TUNNEL_GENERATION.get(),currentPairingIdentity(c));
      }catch(Exception unavailable){
        // No physical-route receipt is inferred from this failed probe.
      }finally{
        UNDERLAY_PROBE_PENDING.set(false);
        if(UNDERLAY_GENERATION.get()!=observed)queueUnderlayProbe(c);
      }
    },350L,java.util.concurrent.TimeUnit.MILLISECONDS);
  }
  /** A VPN established without a LAN exception must not send saved HTTP
   * credentials to an unverified private address through the tunnel. */
  /** Alternative physical links may not bypass an active, starting,
   * stopping or unobservable Asterion VPN. */
  static boolean nativePhysicalFailoverAllowed(){
    if(TRANSITION.get())return false;
    try{return !tunnelUp();}catch(Exception|LinkageError unavailable){return false;}
  }
  static boolean requiresNativeWindowsRoute(){
    try{return tunnelUp()&&(activeLan==null||activeLan.invalidated);}
    catch(Exception unavailable){return activeLan==null&&TRANSITION.get();}
  }
  static void connect(Activity owner,boolean keepPairedLan,Consumer<String> report){
    connect(owner,keepPairedLan,"",report);
  }
  static void connect(Activity owner,boolean keepPairedLan,String expectedProfile,Consumer<String> report){
    connect(owner,keepPairedLan,expectedProfile,ignored->{},report);
  }
  static void connect(Activity owner,boolean keepPairedLan,String expectedProfile,Consumer<Long> admitted,Consumer<String> report){
    requireLocal(owner);
    final Context context=owner.getApplicationContext();
    // Control's owner-facing VPN must not intentionally sever Control.
    if(!keepPairedLan){report.accept("VPN requires the preserved Windows connection");return;}
    if(VpnService.prepare(owner)!=null){
      report.accept("Android VPN approval required");return;
    }
    if(!beginNexusObservedTransition()){report.accept("VPN operation already in progress");return;}
    try{
      android.net.ConnectivityManager cm=owner.getSystemService(android.net.ConnectivityManager.class);
      android.net.Network n=cm==null?null:cm.getActiveNetwork();
      android.net.NetworkCapabilities caps=n==null?null:cm.getNetworkCapabilities(n);
      if(tunnelUp()){
        endNexusObservedTransition();report.accept("Asterion VPN is already active. Disconnect before changing routes.");return;
      }
      if(caps!=null&&caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN)){
        endNexusObservedTransition();report.accept("Disconnect the existing Android VPN before connecting Asterion");return;
      }
    }catch(Exception e){endNexusObservedTransition();report.accept("Could not verify existing VPN state");return;}
    connectionState="starting";lastErrorCode="";coexistenceProof=null;
    WORKER.submit(()->{
      long started=android.os.SystemClock.elapsedRealtime();
      boolean attemptedActivation=false,acceptedActivation=false;
      long admittedGeneration=-1;
      String successMessage="";
      try{
        boolean full=pref(context).getBoolean("allow_full_tunnel",false);
        if(MANAGED_SOURCE.equals(pref(context).getString("provider_enrollment_state",""))&&
            !usableManagedLease(pref(context),60000L))throw new IllegalStateException("regional_lease_expired");
        if(!expectedProfile.isEmpty()&&(!full||!expectedProfile.equals(exitProfileIdentity(context))))
          throw new IllegalStateException("vpn_exit_selection_changed");
        Config config=parseAndValidate(decrypt(context),full);
        LanException lan=null;
        String identity=currentPairingIdentity(context);
        NativeRoute nativeBefore=probeNativeReturn(context,false,identity);
        if(nativeBefore==null){
          String failure="paired_lan_unverified";
          try{lan=pairedLan(context);}
          catch(java.net.SocketTimeoutException unavailable){failure="paired_lan_timeout";}
          catch(java.net.ConnectException unavailable){failure="paired_lan_connection_refused";}
          catch(Exception unavailable){String code=unavailable.getMessage();if(code!=null&&code.matches("paired_lan_[a-z0-9_]{1,60}"))failure=code;}
          if(lan==null){
            nativeBefore=awaitNativeReturn(context,false,identity,25000L);
            if(nativeBefore==null){
              connectionState="off";lastErrorCode="authenticated_control_route_unverified";
              ControlEventJournal.write(context,"vpn_tunnel","wireguard","blocked",failure,0);
              ControlEventJournal.write(context,"vpn_tunnel","wireguard","blocked",lastErrorCode,0);
              MAIN.post(()->report.accept("VPN not started — neither the authenticated Windows relay nor the paired LAN returned a verified operation."));
              return;
            }
          }
        }
        // Prefer normal VPN routing over an excluded host whenever the
        // existing bidirectional authenticated WSS is actually operational.
        if(lan!=null)config=withPairedLan(config,lan,full);
        else if(!nativeRouteCurrent(context,nativeBefore))throw new IllegalStateException("Native route changed before activation");
        GoBackend instance=backend;
        if(instance==null){
          instance=new GoBackend(context);
          backend=instance;
        }
        attemptedActivation=true;
        Tunnel.State after=instance.setState(TUNNEL,Tunnel.State.UP,config);
        if(after!=Tunnel.State.UP)
          throw new IllegalStateException("VPN engine did not reach UP");
        synchronized(LAN_LOCK){activeLan=lan;}
        boolean verified=false;
        NativeRoute nativeAfter=null;
        connectionState="verifying_control";
        if(lan==null){
          nativeAfter=awaitNativeReturn(context,true,identity,45000L);
          verified=nativeAfter!=null;
        }else{
          // The exact paired LAN can authorize initial activation, yet its
          // return proof may fail while the authenticated WSS route is
          // reconnecting through the VPN. Either real post-activation proof
          // is acceptable, but only while the declared host exception stays valid.
          long deadline=android.os.SystemClock.elapsedRealtime()+45000L;
          long nextLanProbe=0;
          int attempts=0;
          ConnectivityManager cm=context.getSystemService(ConnectivityManager.class);
          while(android.os.SystemClock.elapsedRealtime()<deadline){
            if(!pairedLanStillValid(context)||activeLan!=lan)break;
            Network current=cm==null?null:cm.getActiveNetwork();
            NetworkCapabilities caps=current==null?null:cm.getNetworkCapabilities(current);
            if(caps!=null&&caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)){
              PhoneDirectMcp.networkChanged();
              nativeAfter=probeNativeReturn(context,true,identity);
              if(nativeAfter!=null){verified=true;break;}
              long now=android.os.SystemClock.elapsedRealtime();
              if(attempts<3&&now>=nextLanProbe){
                attempts++;
                try{verified=proveControlAfterActivation(context,lan);}catch(Exception unavailable){}
                if(verified)break;
                nextLanProbe=android.os.SystemClock.elapsedRealtime()+800L;
              }
            }
            Thread.sleep(700L);
          }
        }
        if(!verified){
            lastErrorCode=lan==null?"native_wss_post_activation_unverified":"paired_lan_post_activation_unverified";
            try{
              if(instance.setState(TUNNEL,Tunnel.State.DOWN,null)!=Tunnel.State.DOWN||instance.getState(TUNNEL)!=Tunnel.State.DOWN)
                throw new IllegalStateException("Tunnel rollback not confirmed");
              synchronized(LAN_LOCK){activeLan=null;connectionState="off";}
              attemptedActivation=false;
            }catch(Exception rollback){lastErrorCode="vpn_rollback_unverified";connectionState="error";}
            ControlEventJournal.write(context,"vpn_tunnel","wireguard","failed",lastErrorCode,android.os.SystemClock.elapsedRealtime()-started);
            MAIN.post(()->{AgentService.refreshPairedAddress();PhoneDirectMcp.networkChanged();report.accept("VPN coexistence check failed. "+("vpn_rollback_unverified".equals(lastErrorCode)?"Disconnect could not be confirmed.":"VPN stopped to restore the Control link."));});
            return;
        }
        if(full){
          connectionState="verifying_installed_routes";
          long until=android.os.SystemClock.elapsedRealtime()+8000L;
          while(!ControlVpnVerification.installedFullRoute(context)&&android.os.SystemClock.elapsedRealtime()<until)
            Thread.sleep(250L);
          if(!ControlVpnVerification.installedFullRoute(context))
            throw new java.io.IOException("installed_full_tunnel_routes_unverified");
        }
        final long generation;
        synchronized(LAN_LOCK){
          if(activeLan!=lan||instance.getState(TUNNEL)!=Tunnel.State.UP||!identity.equals(currentPairingIdentity(context))||
              (lan!=null&&!pairedLanStillValid(context))||
              (nativeAfter!=null?!nativeRouteCurrent(context,nativeAfter):lan==null))
            throw new IllegalStateException("Control route changed after verification");
          generation=TUNNEL_GENERATION.get();
          coexistenceProof=new CoexistenceProof(lan,nativeAfter,generation);
          connectionState="tunnel_up";lastErrorCode="";
        }
        acceptedActivation=true;
        scheduleNativeRefresh(context,generation,identity,5L);
        boolean usedNativeReturn=nativeAfter!=null;
        ControlEventJournal.write(context,"vpn_tunnel","wireguard",
          "connected",usedNativeReturn?"native_wss_control_roundtrip_verified":"paired_control_roundtrip_verified",android.os.SystemClock.elapsedRealtime()-started);
        admittedGeneration=generation;
        successMessage="VPN started. Windows link verified via "+(usedNativeReturn?"authenticated relay.":"paired LAN.");
      }catch(Exception|LinkageError e){
        String error="installed_full_tunnel_routes_unverified".equals(e.getMessage())?
            "installed_full_tunnel_routes_unverified":e.getClass().getSimpleName();
        if(attemptedActivation&&!acceptedActivation){
          try{
            GoBackend instance=backend;
            if(instance==null||instance.setState(TUNNEL,Tunnel.State.DOWN,null)!=Tunnel.State.DOWN||
                instance.getState(TUNNEL)!=Tunnel.State.DOWN)throw new IllegalStateException("Rollback not verified");
            synchronized(LAN_LOCK){activeLan=null;connectionState="off";}
          }catch(Exception|LinkageError rollback){error="vpn_rollback_unverified";connectionState="error";}
        }else connectionState="error";
        lastErrorCode=error;coexistenceProof=null;
        ControlEventJournal.write(context,"vpn_tunnel","wireguard",
          "failed",lastErrorCode,android.os.SystemClock.elapsedRealtime()-started);
        final String failure=error;
        MAIN.post(()->report.accept("installed_full_tunnel_routes_unverified".equals(failure)?
            "VPN rolled back: Android did not confirm both public route families and the configured DNS routes.":
            "vpn_rollback_unverified".equals(failure)?
            "Could not confirm the VPN stopped. Check Android VPN settings.":
            "Could not start the VPN. Check your connection and try again."));
      }finally{
        endNexusObservedTransition();
        AgentService.refreshPairedAddress();PhoneDirectMcp.networkChanged();
        if(admittedGeneration>=0){
          final long exactGeneration=admittedGeneration;
          final String confirmed=successMessage;
          MAIN.post(()->{admitted.accept(exactGeneration);report.accept(confirmed);});
        }
      }
    });
  }

  static void rejectUnverifiedDefault(Context context,String expectedProfile,long generation,Consumer<String> result){
    Context c=context.getApplicationContext();
    if(expectedProfile.isEmpty()||generation<0||!beginNexusObservedTransition()){
      MAIN.post(()->result.accept("No automatic disconnect was confirmed."));return;
    }
    WORKER.execute(()->{
      String message;
      try{
        if(generation!=TUNNEL_GENERATION.get()||!expectedProfile.equals(exitProfileIdentity(c))||!tunnelUp()){
          message="The connection changed. The new connection was left alone.";
        }else{
          GoBackend instance=backend;
          boolean blocked=androidBlocksOutsideVpn(instance);
          SharedPreferences settings=pref(c);
          if(expectedProfile.equals(settings.getString(LOCKDOWN_PROFILE,""))&&
              !settings.edit().remove(LOCKDOWN_PROFILE).commit())
            throw new java.io.IOException("Could not clear the rejected automatic connection");
          if(instance.setState(TUNNEL,Tunnel.State.DOWN,null)!=Tunnel.State.DOWN)
            throw new IllegalStateException("Rejected connection did not reach DOWN");
          message=blocked?"The unverified connection was stopped. Android still blocks internet without a VPN.":
              "The unverified connection was stopped. Android can use your normal connection again.";
        }
      }catch(Exception|LinkageError unavailable){
        lastErrorCode="default_exit_disconnect_unverified";
        message="Could not confirm the unverified connection stopped.";
      }finally{
        endNexusObservedTransition();AgentService.refreshPairedAddress();PhoneDirectMcp.networkChanged();
      }
      final String outcome=message;
      MAIN.post(()->result.accept(outcome));
    });
  }
  static void disconnect(Activity owner,Consumer<String> report){
    requireLocal(owner);
    Context context=owner.getApplicationContext();
    if(!beginNexusObservedTransition()){report.accept("VPN operation already in progress");return;}
    WORKER.submit(()->{
      try{
        if(!pref(context).edit().remove(LOCKDOWN_PROFILE).commit())
          throw new java.io.IOException("Could not clear the protected restart approval");
        GoBackend instance=backend;
        if(instance!=null){
          Tunnel.State after=instance.setState(TUNNEL,Tunnel.State.DOWN,null);
          if(after!=Tunnel.State.DOWN||instance.getState(TUNNEL)!=Tunnel.State.DOWN)
            throw new IllegalStateException("Tunnel did not reach DOWN");
        }
        synchronized(LAN_LOCK){activeLan=null;connectionState="off";}
        ControlEventJournal.write(context,"vpn_tunnel","wireguard",
          "disconnected","owner_requested",0);
        MAIN.post(()->report.accept("Asterion VPN disconnected"));
      }catch(Exception e){
        lastErrorCode=e.getClass().getSimpleName();
        MAIN.post(()->report.accept("Could not confirm the VPN stopped. Check Android VPN settings."));
      }finally{endNexusObservedTransition();}
    });
  }
  private static String providerEnrollmentState(Context context){
    String state=pref(context).getString("provider_enrollment_state","not_started");
    if("registering".equals(state)&&!ControlFreeVpnProvisioner.busy())
      return "outcome_unknown";
    return state;
  }
  // Detect stale UI controls without starting a measurement, reading peer
  // statistics or touching the network. A fresh menu still reads real status.
  static boolean menuChanged(JSONObject opened){
    return opened.optLong("tunnel_generation",-1L)!=TUNNEL_GENERATION.get()||
        opened.optBoolean("transition_in_progress")!=TRANSITION.get();
  }
  static JSONObject status(Context c)throws Exception{
    boolean up=false;
    boolean peerVerified=false;
    long lastHandshake=0L,receiveBytes=0L,transmitBytes=0L;
    String evidenceError="";
    try{
      GoBackend instance=backend;
      up=instance!=null&&instance.getState(TUNNEL)==Tunnel.State.UP;
      if(up){
        // Real WireGuard peer state, not an app toggle or fabricated VPN badge.
        Statistics stats=instance.getStatistics(TUNNEL);
        receiveBytes=stats.totalRx();transmitBytes=stats.totalTx();
        for(com.wireguard.crypto.Key peer:stats.peers()){
          Statistics.PeerStats detail=stats.peer(peer);
          if(detail!=null&&detail.latestHandshakeEpochMillis()>lastHandshake)
            lastHandshake=detail.latestHandshakeEpochMillis();
        }
        long age=System.currentTimeMillis()-lastHandshake;
        peerVerified=lastHandshake>0&&age>=0L&&age<=180000L&&receiveBytes>0L;
      }
    }catch(Exception problem){
      evidenceError=problem.getClass().getSimpleName();
    }
    boolean systemVpnRoute=false;
    try{
      android.net.ConnectivityManager cm=(android.net.ConnectivityManager)c.getSystemService(Context.CONNECTIVITY_SERVICE);
      android.net.Network network=cm==null?null:cm.getActiveNetwork();
      android.net.NetworkCapabilities caps=network==null?null:cm.getNetworkCapabilities(network);
      systemVpnRoute=caps!=null&&caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN)&&caps.hasCapability(android.net.NetworkCapabilities.NET_CAPABILITY_VALIDATED);
    }catch(Exception ignored){}
    long generation=TUNNEL_GENERATION.get();
    CoexistenceProof observed=coexistenceProof;
    long proofAge=observed==null?-1L:android.os.SystemClock.elapsedRealtime()-observed.observedElapsed;
    boolean currentProof=observed!=null&&VpnEvidencePolicy.currentCoexistenceProof(up,TRANSITION.get(),
      observed.generation,generation,activeLan==observed.lan,
      observed.nativeRoute!=null?nativeRouteCurrent(c,observed.nativeRoute):
        observed.lan!=null&&pairedLanStillValid(c),proofAge,COEXISTENCE_MAX_AGE_MS)&&
      coexistenceProof==observed&&TUNNEL_GENERATION.get()==generation;
    return new JSONObject().put("ok",true)
      .put("tunnel_generation",generation)
      .put("android_validated_vpn_route",systemVpnRoute)
      .put("paired_private_host_exception",up&&activeLan!=null)
      .put("paired_lan_exception_current",up&&activeLan!=null&&pairedLanStillValid(c))
      .put("control_coexistence_roundtrip_verified",currentProof)
      .put("control_coexistence_transport",currentProof?(observed.nativeRoute!=null?"native_wss":"private_lan"):"")
      .put("control_coexistence_observed_ms",currentProof?observed.observedUnix:0L)
      .put("control_coexistence_age_ms",currentProof?proofAge:-1L)
      .put("public_traffic_bypass_allowed",false)
      .put("provider_enrollment_state",providerEnrollmentState(c))
      .put("verified_active_tunnel",up&&peerVerified&&systemVpnRoute)
      .put("transition_in_progress",TRANSITION.get())
      .put("backend","wireguard_go")
      .put("active",up)
      .put("active_profile_verified",up&&!runtimeProfileUncertain)
      .put("android_blocks_traffic_without_vpn",up&&androidBlocksOutsideVpn(backend))
      .put("state",TRANSITION.get()?connectionState:up?(runtimeProfileUncertain?"profile_unverified":"tunnel_up"):connectionState)
      .put("configuration_present",!pref(c).getString("encrypted_configuration","").isEmpty())
      .put("configuration_encrypted_at_rest",true)
      .put("full_tunnel_owner_approved",pref(c).getBoolean("allow_full_tunnel",false))
      .put("peer_reachability_verified",peerVerified)
      .put("last_real_peer_handshake_ms",lastHandshake)
      .put("real_bytes_received",receiveBytes)
      .put("real_bytes_sent",transmitBytes)
      .put("peer_statistics_error_code",evidenceError)
      .put("android_system_consent_required",true)
      .put("error_code",lastErrorCode);
  }
}
