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
  private static final ExecutorService WORKER=Executors.newSingleThreadExecutor();
  private static final Handler MAIN=new Handler(Looper.getMainLooper());
  private static volatile GoBackend backend;
  private static final java.util.concurrent.atomic.AtomicBoolean TRANSITION=new java.util.concurrent.atomic.AtomicBoolean(false);
  private static volatile String connectionState="off";
  private static final java.util.concurrent.atomic.AtomicLong TUNNEL_GENERATION=new java.util.concurrent.atomic.AtomicLong();
  private static volatile String lastErrorCode="";
  private static final Object LAN_LOCK=new Object();
  private static volatile LanException activeLan;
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
        connectionState=state==State.UP?"tunnel_up":"off";
        if(state!=State.UP)activeLan=null;
      }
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
  private static String decrypt(Context c)throws Exception{
    String encoded=pref(c).getString("encrypted_configuration","");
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
    int routes=0;
    boolean v4Default=false,v6Default=false;
    for(Peer peer:config.getPeers()){
      if(!peer.getEndpoint().isPresent())throw new IllegalArgumentException("Peer endpoint required");
      for(InetNetwork allowed:peer.getAllowedIps()){
        routes++;
        java.net.InetAddress network=allowed.getAddress();
        int mask=allowed.getMask();
        if(mask==0){
          if(network instanceof java.net.Inet6Address)v6Default=true;else v4Default=true;
        }
        // Split mode is for specific private-device routes, never an indirect
        // default route (two /1s, or a broad public subnet).
        if(!allowFullTunnel&&!VpnRouteScope.privateSubnet(network.getAddress(),mask))
          throw new IllegalArgumentException("Public or broad routes require full-tunnel consent");
      }
    }
    if(routes==0)throw new IllegalArgumentException("No permitted tunnel routes");
    if(allowFullTunnel){
      if(!v4Default||!v6Default)throw new IllegalArgumentException("Full tunnel requires IPv4 and IPv6 default routes");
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
    if(bearer.length()<32||origin.isEmpty())return null;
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
    Network network=cm==null?null:cm.getActiveNetwork();
    if(!directlyAttached(cm,network,ip))return null;
    String phoneToken=existingPhoneToken(c);
    String identity=VpnEvidencePolicy.pairingIdentity(bearer,phoneToken);
    if(identity.isEmpty())return null;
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
      if(conn.getResponseCode()!=200)return null;
      try(java.io.InputStream in=conn.getInputStream()){
        byte[] raw=in.readNBytes(1025);
        if(raw.length>1024)return null;
        JSONObject evidence=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        String challenge=evidence.getString("challenge");
        if(!challenge.matches("[a-f0-9]{32}")||
           !proof.matches(evidence.getString("proof"),"challenge",source,nonce,challenge))return null;
      }
    }finally{if(conn!=null)conn.disconnect();}
    if(!directlyAttached(cm,network,ip)||!network.equals(cm.getActiveNetwork())||
       !origin.equals(saved.getString("url","").replaceAll("/+$",""))||
       !identity.equals(pairingIdentity(c,saved.getString("token",""))))return null;
    return new LanException(network,ip,origin,identity);
  }
  private static Config withPairedLan(Config original,LanException lan)throws Exception{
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
      for(InetNetwork allowed:old.getAllowedIps()){
        VpnRouteScope.Prefix prefix=new VpnRouteScope.Prefix(allowed.getAddress().getAddress(),allowed.getMask());
        for(VpnRouteScope.Prefix route:VpnRouteScope.minusHost(prefix,host)){
          all.add(route);
          peer.addAllowedIp(InetNetwork.parse(InetAddress.getByAddress(route.address).getHostAddress()+"/"+route.bits));
        }
      }
      config.addPeer(peer.build());
    }
    if(!VpnRouteScope.coversExcept(all,4,host.length==4?host:null)||
       !VpnRouteScope.coversExcept(all,16,host.length==16?host:null))
      throw new IllegalStateException("Public route coverage could not be preserved");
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
      candidate=cm.getActiveNetwork();
      if(!directlyAttached(cm,candidate,host))return null;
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
      if(lan!=null&&lan.network.equals(network))lan.invalidated=true;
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
          (route.original!=null||route.network.equals(cm.getActiveNetwork()));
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
        .putBoolean("allow_full_tunnel",full).remove("provider_attempt")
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
       .putBoolean("allow_full_tunnel",row.getBoolean("full")).remove("provider_attempt")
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
  static void connect(Activity owner,boolean keepPairedLan,Consumer<String> report){
    requireLocal(owner);
    final Context context=owner.getApplicationContext();
    if(VpnService.prepare(owner)!=null){
      report.accept("Android VPN approval required");return;
    }
    if(!TRANSITION.compareAndSet(false,true)){report.accept("VPN operation already in progress");return;}
    try{
      android.net.ConnectivityManager cm=owner.getSystemService(android.net.ConnectivityManager.class);
      android.net.Network n=cm==null?null:cm.getActiveNetwork();
      android.net.NetworkCapabilities caps=n==null?null:cm.getNetworkCapabilities(n);
      if(tunnelUp()){
        TRANSITION.set(false);report.accept("Asterion VPN is already active. Disconnect before changing routes.");return;
      }
      if(caps!=null&&caps.hasTransport(android.net.NetworkCapabilities.TRANSPORT_VPN)){
        TRANSITION.set(false);report.accept("Disconnect the existing Android VPN before connecting Asterion");return;
      }
    }catch(Exception e){TRANSITION.set(false);report.accept("Could not verify existing VPN state");return;}
    connectionState="starting";
    WORKER.submit(()->{
      long started=android.os.SystemClock.elapsedRealtime();
      try{
        boolean full=pref(context).getBoolean("allow_full_tunnel",false);
        Config config=parseAndValidate(decrypt(context),full);
        LanException lan=null;
        if(full&&keepPairedLan){
          try{lan=pairedLan(context);}catch(Exception unavailable){lan=null;}
          if(lan==null){
            // The chosen action explicitly promises preservation of the
            // existing paired link. Do not silently activate a strict VPN
            // which can cut it off. Strict mode is a separate owner choice.
            connectionState="off";lastErrorCode="paired_lan_unverified";
            ControlEventJournal.write(context,"vpn_tunnel","wireguard","blocked",lastErrorCode,0);
            MAIN.post(()->report.accept("Windows pairing could not be verified on this LAN. VPN was not started. Restore the link or explicitly choose Strict tunnel."));
            return;
          }
          config=withPairedLan(config,lan);
        }
        GoBackend instance=backend;
        if(instance==null){
          instance=new GoBackend(context);
          backend=instance;
        }
        Tunnel.State after=instance.setState(TUNNEL,Tunnel.State.UP,config);
        if(after!=Tunnel.State.UP)
          throw new IllegalStateException("VPN engine did not reach UP");
        synchronized(LAN_LOCK){activeLan=lan;}
        boolean lanCurrent=lan!=null&&pairedLanStillValid(context);
        connectionState="tunnel_up";lastErrorCode=lan!=null&&!lanCurrent?"paired_lan_changed_during_activation":"";
        final boolean preserved=lanCurrent;
        final boolean changed=lan!=null&&!lanCurrent;
        ControlEventJournal.write(context,"vpn_tunnel","wireguard",
          "connected","backend_up",android.os.SystemClock.elapsedRealtime()-started);
        MAIN.post(()->report.accept(preserved?
            "Tunnel up with one paired private Windows host route. Verify actual reachability and public IP.":
            changed?"Tunnel up, but the original paired LAN changed during activation. Reconnect before using Windows LAN.":
            "Tunnel up. No paired LAN exception applied. Verify actual reachability and public IP."));
      }catch(Exception|LinkageError e){
        connectionState="error";lastErrorCode=e.getClass().getSimpleName();
        ControlEventJournal.write(context,"vpn_tunnel","wireguard",
          "failed",lastErrorCode,android.os.SystemClock.elapsedRealtime()-started);
        MAIN.post(()->report.accept("VPN failed: "+lastErrorCode));
      }finally{TRANSITION.set(false);}
    });
  }
  static void disconnect(Activity owner,Consumer<String> report){
    requireLocal(owner);
    Context context=owner.getApplicationContext();
    if(!TRANSITION.compareAndSet(false,true)){report.accept("VPN operation already in progress");return;}
    WORKER.submit(()->{
      try{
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
        MAIN.post(()->report.accept("VPN disconnect was not verified: "+lastErrorCode));
      }finally{TRANSITION.set(false);}
    });
  }
  private static String providerEnrollmentState(Context context){
    String state=pref(context).getString("provider_enrollment_state","not_started");
    if("registering".equals(state)&&!ControlFreeVpnProvisioner.busy())
      return "outcome_unknown";
    return state;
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
    return new JSONObject().put("ok",true)
      .put("tunnel_generation",TUNNEL_GENERATION.get())
      .put("android_validated_vpn_route",systemVpnRoute)
      .put("paired_private_host_exception",up&&activeLan!=null)
      .put("paired_lan_exception_current",up&&activeLan!=null&&pairedLanStillValid(c))
      .put("public_traffic_bypass_allowed",false)
      .put("provider_enrollment_state",providerEnrollmentState(c))
      .put("verified_active_tunnel",up&&peerVerified&&systemVpnRoute)
      .put("transition_in_progress",TRANSITION.get())
      .put("backend","wireguard_go")
      .put("active",up)
      .put("state",up?"tunnel_up":connectionState)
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
