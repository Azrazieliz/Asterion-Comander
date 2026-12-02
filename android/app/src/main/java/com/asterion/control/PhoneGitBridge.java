package com.asterion.control;

import android.content.Context;
import org.json.JSONObject;
import java.io.File;

/** Historical settings compatibility only. No external phone command transport.
 * Stored encrypted credentials and queued records remain untouched; no reactivation.
 */
final class PhoneGitBridge {
  private PhoneGitBridge(){}
  static boolean enabled(Context ctx){return false;}
  static JSONObject status(Context ctx)throws Exception{
    return new JSONObject().put("enabled",false).put("retired",true)
      .put("busy",false).put("last_poll_ms",0).put("last_success_ms",0)
      .put("completed",0).put("last_error","external_transport_retired")
      .put("token_present",new File(ctx.getNoBackupFilesDir(),"phone-github-token.enc").isFile())
      .put("transport",TransportConnectivity.report(ctx));
  }
  static JSONObject configure(Context ctx,String credential,boolean enabled)throws Exception{
    if(enabled)throw new IllegalStateException("External phone relay retired; use paired Windows worker");
    ctx.getSharedPreferences("asterion_phone_git_bridge",Context.MODE_PRIVATE)
      .edit().putBoolean("enabled",false).apply();
    return status(ctx);
  }
  static void poll(AgentService owner){/* permanently retired */}
}
