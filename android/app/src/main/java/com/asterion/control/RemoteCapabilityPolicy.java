package com.asterion.control;

import java.util.Set;

/** One authorization classifier for the existing native HTTP and RPC surfaces.
 * Transport authentication and Android/partner consent remain independent. */
final class RemoteCapabilityPolicy {
  static final String STATUS="status", CONTENT="content", NORMAL_ONLY="normal_only", UNKNOWN="unknown";
  static final String INPUT="remote_input", LAUNCH="app_launch", PARTNER="app_bridge",
      TRANSFER="file_transfer", CYCLE="cycle_automation", DIAGNOSTICS="developer_diagnostics";
  private static final Set<String> STATUS_GET=Set.of("/health","/stream/status","/apps","/app-bridge/apps",
      "/network/status","/cycles/status","/continuation/status","/performance/status","/voice/status",
      "/voice/settings","/observation/status","/github-bridge/status","/diagnostics/events",
      "/diagnostics/vpn","/diagnostics/security","/diagnostics/permissions","/diagnostics/exit-history");
  private static final Set<String> CONTENT_GET=Set.of("/ui","/screen","/stream","/observation/events",
      "/observation/timeline","/observation/frame");
  private static boolean transferId(String path,String prefix){
    return path.startsWith(prefix)&&path.substring(prefix.length()).matches("[A-Za-z0-9_-]{8,100}");
  }
  static String http(String method,String path){
    if(method==null||path==null)return UNKNOWN;
    if("GET".equals(method)){
      if(STATUS_GET.contains(path)||transferId(path,"/transfer/status/"))return STATUS;
      if(CONTENT_GET.contains(path)||path.matches("/screen/detail/[0-9]{1,5}/[0-9]{1,5}/[0-9]{1,5}/[0-9]{1,5}")||
          path.matches("/observation/frame/frame-[0-9]{10,15}\\.jpg"))return CONTENT;
      if("/diagnostics/logcat".equals(path)||"/diagnostics/installed-package".equals(path))return DIAGNOSTICS;
      return UNKNOWN;
    }
    if("PUT".equals(method)&&transferId(path,"/transfer/chunk/"))return TRANSFER;
    if(!"POST".equals(method))return UNKNOWN;
    if("/diagnostics/events".equals(path))return STATUS; // bounded read, not a mutation
    if("/input".equals(path))return INPUT;
    if("/apps/launch".equals(path))return LAUNCH;
    if(Set.of("/app-bridge/operation","/app-bridge/capabilities","/app-bridge/invoke","/app-bridge/invoke-pinned","/intent/dispatch").contains(path))return PARTNER;
    if(Set.of("/transfer/start","/transfer/export/list","/transfer/export/chunk").contains(path)||
       transferId(path,"/transfer/finish/")||transferId(path,"/transfer/cancel/"))return TRANSFER;
    if(Set.of("/cycles/start","/cycles/pause","/cycles/resume","/cycles/stop","/cycles/tick",
       "/continuation/ack","/continuation/cancel","/continuation/queue","/continuation/dispatch",
       "/chat/direct","/chat/new").contains(path))return CYCLE;
    if(Set.of("/voice/settings","/voice/enable","/voice/stop","/voice/command","/voice/say","/voice/question",
       "/voice/ack","/performance/mode","/performance/optimize").contains(path))return NORMAL_ONLY;
    return UNKNOWN;
  }
  static String rpc(String name){
    if(name==null||!name.startsWith("control_phone_"))return UNKNOWN;
    switch(name.substring("control_phone_".length())){
      case "status":case "health":case "bridge_status":case "direct_status":case "network_status":
      case "diagnostic_events":case "exit_history":case "security_status":case "permission_matrix":
      case "vpn_status":case "performance_status":case "stream_status":case "apps":case "app_bridges":
      case "transfer_status":case "continuation_status":case "observation_status":case "cycle_status":
      case "voice_status":case "voice_settings":return STATUS;
      case "ui":case "screen":case "screen_detail":case "observation_events":case "observation_frame":
      case "observation_timeline":case "observation_get_frame":return CONTENT;
      case "own_logcat":case "installed_identity":return DIAGNOSTICS;
      case "input":return INPUT;
      case "app_launch":return LAUNCH;
      case "app_capabilities":case "intent_dispatch":case "app_invoke":case "app_invoke_pinned":case "app_operation":return PARTNER;
      case "transfer_start":case "transfer_chunk":case "transfer_finish":case "transfer_cancel":
      case "transfer_export_list":case "transfer_export_chunk":return TRANSFER;
      case "chat_direct":case "chat_new":case "continuation_queue":case "continuation_dispatch":
      case "continuation_ack":case "continuation_cancel":case "cycle_start":case "cycle_pause":
      case "cycle_resume":case "cycle_stop":case "cycle_confirm_new_chat":return CYCLE;
      case "performance_mode":case "performance_optimize":case "voice_enable":case "voice_stop":
      case "voice_configure":case "voice_question":case "voice_command":case "voice_say":case "voice_ack":
      // Preserve existing normal/developer-only inference authorization.
      // No model or inference implementation changes.
      case "ai_model_status":case "ai_submit":case "ai_job":case "ai_cancel":return NORMAL_ONLY;
      default:return UNKNOWN;
    }
  }
  static boolean allowed(String level,String capability,java.util.function.Predicate<String> custom){
    if(UNKNOWN.equals(capability))return false;
    if(DIAGNOSTICS.equals(capability))
      return "developer".equals(level)||("custom".equals(level)&&custom.test(capability));
    if("normal".equals(level)||"developer".equals(level))return true;
    if("lockdown".equals(level))return STATUS.equals(capability);
    if(!"custom".equals(level))return false;
    if(STATUS.equals(capability)||CONTENT.equals(capability))return true;
    if(NORMAL_ONLY.equals(capability))return false;
    return custom.test(capability);
  }
  static boolean developerValid(long startWall,long endWall,long startElapsed,long nowWall,long nowElapsed,
                                int boot,int currentBoot){
    return boot>=0&&boot==currentBoot&&startWall>0&&endWall>startWall&&
      endWall-startWall<=3600000L&&nowWall>=startWall&&nowWall<endWall&&
      startElapsed>=0&&nowElapsed>=startElapsed&&nowElapsed-startElapsed<endWall-startWall;
  }
}
