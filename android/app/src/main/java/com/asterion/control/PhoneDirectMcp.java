package com.asterion.control;

import android.content.Context;
import android.os.SystemClock;
import org.json.JSONObject;

/**
 * Compatibility facade for the original native worker's connection telemetry.
 * The former external WebSocket client is retired. No outbound socket, MCP
 * session, third-party address, credential exchange, or network fallback.
 */
final class PhoneDirectMcp {
  private static final long FRESH_MS=65_000L;
  private static volatile boolean running=false;
  private static volatile long lastAuthenticatedElapsed=-1L,lastSuccess=0L;
  private PhoneDirectMcp(){}
  static synchronized void start(AgentService owner){
    if(!running){running=true;lastAuthenticatedElapsed=-1L;lastSuccess=0L;}
  }
  static synchronized void stop(){
    running=false;lastAuthenticatedElapsed=-1L;lastSuccess=0L;
  }
  static void networkChanged(){
    // A real subsequent native request, not network availability, proves
    // reachability. Invalidating a past observation cannot cause replay.
    lastAuthenticatedElapsed=-1L;
  }
  static void authenticatedRequest(Context owner){
    if(running){
      lastAuthenticatedElapsed=SystemClock.elapsedRealtime();
      lastSuccess=System.currentTimeMillis();
    }
  }
  static JSONObject status()throws Exception{
    long observed=lastAuthenticatedElapsed;
    long age=observed<0?-1:SystemClock.elapsedRealtime()-observed;
    boolean verified=running&&age>=0&&age<=FRESH_MS;
    return new JSONObject().put("transport","paired_private_direct")
      .put("connected",verified).put("socket_open",false)
      .put("phase",verified?"connected":running?"awaiting_native_request":"stopped")
      .put("wire_last_authenticated_frame_ms",lastSuccess)
      .put("last_success_ms",lastSuccess).put("heartbeat_recent",verified)
      .put("last_error","").put("last_error_detail","")
      .put("last_stage","native_worker").put("requires_github",false)
      .put("phone_outbound_tls",false).put("third_party_required",false)
      .put("requires_private_route",true);
  }
}
