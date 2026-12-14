package com.asterion.control;
import java.util.EnumMap;
import java.util.Map;
import java.util.Collections;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
/** Route-scoped, bounded capability evidence. Rendering never renews observation time. */
final class OperationalConnectionEvidence {
  enum Capability {
    PAIRING("Saved pairing"), AGENT("Phone service"), LISTENER("Phone LAN listener"),
    CAPTURE_CONSENT("Capture consent"), LOCAL_FRAME("Local screen pixels"), INPUT_CONSENT("Input authorization"),
    NETWORK("Active network"), INTERNET_VALIDATED("OS internet validation"), WIFI("Wi-Fi route"), CELLULAR("Cellular route"), VPN("VPN route"),
    NATIVE_WSS("Authenticated phone WSS"), RELAY_PONG("Relay heartbeat"), WINDOWS_API("Windows authenticated API"),
    WINDOWS_TELEMETRY("Windows telemetry"), WINDOWS_PHONE("Windows-to-phone probe"), WINDOWS_LAN("Windows LAN API"),
    WINDOWS_REVERSE("Windows reverse RPC"), DASHBOARD("Windows dashboard"), DESKTOP_FRAME("Delivered desktop frame"),
    PHONE_FRAME("Delivered phone frame"), WINDOWS_EXECUTOR("Windows command executor"), BRIDGE_POLL("Private Bridge polling"), GIT_SYNC("Private Bridge Git sync"),
    GIT_DISPATCH("Private Bridge dispatch"), LOCAL_RECEIPT("Retained local Bridge receipt"), RECEIPT_PUBLICATION("Bridge receipt publication"), WATCHDOG("Independent supervisor"),
    TRANSFER_TO_PHONE("Transfer to phone"), TRANSFER_TO_WINDOWS("Transfer to Windows"),
    VERIFIED_INPUT("Verified remote input effect"), REPAIR("Recovery receipt");
    final String label; Capability(String label){this.label=label;}
  }
  enum State { AVAILABLE, UNAVAILABLE, UNKNOWN, STALE }
  static final class Observation {
    final State state; final long elapsed,wall; final String source; final long freshness;
    Observation(State state,long elapsed,String source,long freshness,long wall){
      this.state=state;this.elapsed=elapsed;this.source=source;this.freshness=freshness;this.wall=wall;
    }
  }
  static final class Historical {
    final State state; final long wall, freshness; final String source, route;
    Historical(State state,long wall,long freshness,String source,String route){
      this.state=state;this.wall=wall;this.freshness=freshness;this.source=source;this.route=route;
    }
  }
  static final class Snapshot {
    final String pairing; final long elapsed,wall;
    final Map<Capability,Historical> records;
    Snapshot(String pairing,long elapsed,long wall,Map<Capability,Historical> records){
      this.pairing=pairing;this.elapsed=elapsed;this.wall=wall;
      EnumMap<Capability,Historical> copy=new EnumMap<>(Capability.class);copy.putAll(records);
      this.records=Collections.unmodifiableMap(copy);
    }
  }
  private final EnumMap<Capability,Observation> rows=new EnumMap<>(Capability.class);
  private final EnumMap<Capability,Historical> history=new EnumMap<>(Capability.class);
  private String scope="",pairing="";
  static String opaque(String value){
    try{
      byte[] raw=MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
      StringBuilder out=new StringBuilder();for(byte b:raw)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
      return out.toString();
    }catch(Exception unavailable){return "";}
  }
  // Old scope API retains strict invalidation; the UI binds explicit pairing
  // and clock observations to retain historical evidence without live promotion.
  synchronized void scope(String next){if(!scope.equals(next)){scope=next;rows.clear();history.clear();}}
  synchronized void scope(String next,String paired,long elapsed,long wall){
    if(!pairing.equals(paired)){
      pairing=paired;history.clear();rows.clear();scope=next;return;
    }
    if(!scope.equals(next)){
      retain(elapsed,wall);
      scope=next;rows.clear();
    }
  }
  private void retain(long elapsed,long wall){
    String route=opaque(scope);
    if(route.isEmpty())return;
    for(Map.Entry<Capability,Observation> item:rows.entrySet()){
      Observation observation=item.getValue();
      long age=elapsed-observation.elapsed;
      if(age<0)continue;
      long origin=observation.wall;
      if(origin<=0){
        if(wall<=age)continue;
        origin=wall-age;
        // Legacy local callers can omit wall time. Freeze their first
        // conversion rather than recomputing it on every later rendering.
        item.setValue(new Observation(observation.state,observation.elapsed,observation.source,
          observation.freshness,origin));
      }
      history.put(item.getKey(),new Historical(observation.state,origin,observation.freshness,
        persistentSource(observation.source),route));
    }
  }
  // Persist controlled source labels only. The remote telemetry must not be
  // able to turn arbitrary text, endpoint names or credentials into a log.
  static String persistentSource(String source){
    if(source==null)return "unknown source";
    for(String known:new String[]{"unknown source","unrecognized observation source","local configuration","local service","local listener","projection state",
      "local projection","accessibility","Android network","Android validation","OS network inventory",
      "authenticated native relay","native pong","authenticated telemetry request","device-health",
      "native reverse RPC","paired LAN","Windows phone probe","paired dashboard DOM observation",
      "delivered viewer frame","exact Windows receipt","native command ledger readable; execution not implied",
      "native command ledger unavailable","exact Git worker heartbeat","last acknowledged Git sync",
      "Git worker dependency failure","last native dispatch response; not completion",
      "last durable local Bridge receipt","last acknowledged Git publication",
      "recorded Git worker identity no longer observed","independent scheduled supervisor tick",
      "last exact paired publication receipt; not a new transfer","last independently verified paired session effect"})
      if(known.equals(source))return known;
    return "unrecognized observation source";
  }
  synchronized Snapshot snapshot(long elapsed,long wall){
    retain(elapsed,wall);
    return new Snapshot(pairing,elapsed,wall,history);
  }
  synchronized boolean restore(Snapshot stored,String paired){
    if(stored==null||!stored.pairing.equals(paired)||!pairing.equals(paired))return false;
    for(Map.Entry<Capability,Historical> entry:stored.records.entrySet())
      if(!history.containsKey(entry.getKey())&&!rows.containsKey(entry.getKey()))history.put(entry.getKey(),entry.getValue());
    return true;
  }
  synchronized boolean observe(String admitted,Capability cap,State state,long elapsed,long freshness,String source){
    return observe(admitted,cap,state,elapsed,freshness,source,0);
  }
  synchronized boolean observe(String admitted,Capability cap,State state,long elapsed,long freshness,String source,long wall){
    if(!scope.equals(admitted)||cap==null||elapsed<0||wall<0||freshness<=0||freshness>600000||
        (state!=State.AVAILABLE&&state!=State.UNAVAILABLE)||source==null)return false;
    Observation prior=rows.get(cap);
    if(prior!=null&&elapsed<prior.elapsed)return false;
    // A repeated observation of the same event cannot renew its timestamp,
    // lifetime or verdict. This also suppresses contradictory equal-time rows.
    if(prior!=null&&elapsed==prior.elapsed)
      return prior.state==state&&prior.freshness==freshness&&prior.source.equals(persistentSource(source));
    rows.put(cap,new Observation(state,elapsed,persistentSource(source),freshness,wall));return true;
  }
  synchronized State state(Capability cap,long now){
    Observation item=rows.get(cap);
    if(item==null)return history.containsKey(cap)?State.STALE:State.UNKNOWN;
    if(now<item.elapsed||now-item.elapsed>item.freshness)return State.STALE;
    return item.state;
  }
  synchronized String summary(Capability cap,long now){
    Observation item=rows.get(cap);State state=state(cap,now);
    String label=state==State.AVAILABLE?"Observed":state==State.UNAVAILABLE?"Unavailable":state==State.STALE?"Stale":"Unknown";
    if(item==null&&history.containsKey(cap)){
      Historical retained=history.get(cap);
      return cap.label+": Stale · prior "+retained.state.name().toLowerCase(java.util.Locale.ROOT)+
        " · "+retained.source+" · "+new java.text.SimpleDateFormat("yyyy-MM-dd HH:mm",java.util.Locale.ROOT).format(new java.util.Date(retained.wall));
    }
    return cap.label+": "+label+(item==null?"":" · "+item.source+(now>=item.elapsed?" · "+((now-item.elapsed)/1000)+"s ago":""));
  }
  synchronized String details(long now){
    StringBuilder out=new StringBuilder();for(Capability cap:Capability.values()){if(out.length()>0)out.append('\n');out.append(summary(cap,now));}return out.toString();
  }
}
