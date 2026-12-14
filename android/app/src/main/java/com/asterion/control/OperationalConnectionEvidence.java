package com.asterion.control;
import java.util.EnumMap;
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
    final State state; final long elapsed; final String source; final long freshness;
    Observation(State state,long elapsed,String source,long freshness){this.state=state;this.elapsed=elapsed;this.source=source;this.freshness=freshness;}
  }
  private final EnumMap<Capability,Observation> rows=new EnumMap<>(Capability.class);
  private String scope="";
  synchronized void scope(String next){if(!scope.equals(next)){scope=next;rows.clear();}}
  synchronized boolean observe(String admitted,Capability cap,State state,long elapsed,long freshness,String source){
    if(!scope.equals(admitted)||elapsed<0||freshness<=0)return false;
    Observation prior=rows.get(cap);
    if(prior!=null&&elapsed<prior.elapsed)return false;
    rows.put(cap,new Observation(state,elapsed,source,freshness));return true;
  }
  synchronized State state(Capability cap,long now){
    Observation item=rows.get(cap);
    if(item==null)return State.UNKNOWN;
    if(now<item.elapsed||now-item.elapsed>item.freshness)return State.STALE;
    return item.state;
  }
  synchronized String summary(Capability cap,long now){
    Observation item=rows.get(cap);State state=state(cap,now);
    String label=state==State.AVAILABLE?"Observed":state==State.UNAVAILABLE?"Unavailable":state==State.STALE?"Stale":"Unknown";
    return cap.label+": "+label+(item==null?"":" · "+item.source+(now>=item.elapsed?" · "+((now-item.elapsed)/1000)+"s ago":""));
  }
  synchronized String details(long now){
    StringBuilder out=new StringBuilder();for(Capability cap:Capability.values()){if(out.length()>0)out.append('\n');out.append(summary(cap,now));}return out.toString();
  }
}
