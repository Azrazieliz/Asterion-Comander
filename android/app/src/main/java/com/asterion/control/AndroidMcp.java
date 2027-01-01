package com.asterion.control;

import android.os.Build;
import android.util.Base64;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Arrays;

/**
 * Stateless MCP JSON-RPC endpoint implemented on the owner's Android phone.
 *
 * No embedded model or planner: only authorized deterministic native tools.
 * Transport authentication is enforced by AgentService before handle().
 * Public remote exposure is NOT allowed without an authenticated TLS ingress.
 */
final class AndroidMcp {
  private static final String VERSION="2025-11-25";
  private AndroidMcp(){}

  private static JSONObject prop(String kind)throws Exception{
    return new JSONObject().put("type",kind);
  }
  private static JSONObject tool(String name,String description,JSONObject props,String... required)throws Exception{
    return new JSONObject().put("name",name).put("description",description)
      .put("inputSchema",new JSONObject().put("type","object")
        .put("properties",props==null?new JSONObject():props)
        .put("required",new JSONArray(Arrays.asList(required))));
  }
  private static JSONObject args(String... kv)throws Exception{
    JSONObject j=new JSONObject();
    for(int i=0;i<kv.length;i+=2)j.put(kv[i],prop(kv[i+1]));
    return j;
  }
  static JSONObject tools()throws Exception{
    JSONArray tools=new JSONArray();
    tools.put(tool("control_phone_status","Android native Control service, version and permissions",null));
    tools.put(tool("control_phone_bridge_status","Legacy alias for phone direct TLS state",null));
    tools.put(tool("control_phone_direct_status","Inspect phone initiated direct TLS MCP",null));
    tools.put(tool("control_phone_installed_identity","Read the installed Control package version, current signer digest and independently measured APK SHA-256",null));
    tools.put(tool("control_phone_own_logcat","Owner-only bounded Android logcat limited to Asterion Control process",null));
    tools.put(tool("control_phone_diagnostic_events","Read bounded durable Control app event history without global access",args("since","integer","limit","integer")));
    tools.put(tool("control_phone_exit_history","Read authorized Control process exit causes",null));
    tools.put(tool("control_phone_security_status","Read enforced local owner security policy",null));
    tools.put(tool("control_phone_permission_matrix","Read actual Android developer and permission capabilities",null));
    tools.put(tool("control_phone_vpn_status","Read optional owner WireGuard tunnel state without starting VPN",null));
    tools.put(tool("control_phone_health","Android native battery, memory, thermal and screen state",null));
    tools.put(tool("control_phone_transfer_start","Begin or resume an authenticated checksum-bound file transfer",args("name","string","size","integer","sha256","string","request_id","string"),"name","size","sha256"));
    tools.put(tool("control_phone_transfer_chunk","Append a bounded file chunk at an exact acknowledged offset",args("transfer_id","string","offset","integer","data","string"),"transfer_id","offset","data"));
    tools.put(tool("control_phone_transfer_status","Read an existing transfer receipt",args("transfer_id","string"),"transfer_id"));
    tools.put(tool("control_phone_transfer_finish","Request verified publication of an existing transfer",args("transfer_id","string"),"transfer_id"));
    tools.put(tool("control_phone_transfer_cancel","Cancel an existing unpublished transfer",args("transfer_id","string"),"transfer_id"));
    tools.put(tool("control_phone_transfer_export_list","List only the locally selected, time-limited phone file export",null));
    tools.put(tool("control_phone_transfer_export_chunk","Read a verified range of a locally selected export",args("export_id","string","offset","integer","length","integer"),"export_id","offset","length"));
    tools.put(tool("control_phone_performance_status","Read applied Android workload controls and observed pressure",null));
    tools.put(tool("control_phone_performance_mode","Set bounded phone workload mode: automatic, foreground, full, quiet",
      args("mode","string"),"mode"));
    tools.put(tool("control_phone_performance_optimize","Prioritize foreground app for 20 minutes by lowering Control overhead",null));
    tools.put(tool("control_phone_ui","Accessible active Android UI hierarchy",null));
    tools.put(tool("control_phone_screen","Current consented live native screen frame",null));
    tools.put(tool("control_phone_screen_detail","Lossless region of current consented native raster, maximum 131072 pixels",
      args("left","integer","top","integer","width","integer","height","integer"),"left","top","width","height"));
    tools.put(tool("control_phone_stream_status","Inspect ongoing consented native Android screen-sharing stream without screenshots",null));
    tools.put(tool("control_phone_input","Authorized Android gesture or UI action",args(
      "action","string","x","number","y","number","x2","number","y2","number",
      "duration_ms","integer","text","string","preview_width","integer","preview_height","integer",
      "expected_package","string","expected_signer","string","expected_version_code","integer",
      "expected_update_ms","integer","view_id","string"),"action"));
    tools.put(tool("control_phone_apps","Discover launchable installed Android apps",null));
    tools.put(tool("control_phone_app_bridges","List installed partner app bridges and on-device approval state",null));
    tools.put(tool("control_phone_ai_model_status","Control native kernel loading status on this phone; not a quality certificate",null));
    tools.put(tool("control_phone_ai_submit","Run a read-only local Control cognition job with a durable request ID",
      args("request_id","string","prompt","string"),"request_id","prompt"));
    tools.put(tool("control_phone_ai_job","Read the actual running/completed native inference result without rerunning the model",
      args("request_id","string"),"request_id"));
    tools.put(tool("control_phone_ai_cancel","Request cooperative cancellation of an existing native inference job",
      args("request_id","string"),"request_id"));
    tools.put(tool("control_phone_app_capabilities","Read a locally approved signed specialist's real versioned capabilities without executing it",
      args("package","string"),"package"));
    tools.put(tool("control_phone_intent_dispatch","Route a typed simple request directly to one advertised approved specialist without a generation engine in Control",
      args("intent","string","request_id","string","package","string","module","string","payload","object"),
      "intent","request_id"));
    tools.put(tool("control_phone_app_invoke","Invoke an owner-approved partner action once with a durable idempotency key",
      args("package","string","action","string","request_id","string","payload","object"),
      "package","action","request_id"));
    tools.put(tool("control_phone_app_invoke_pinned","Invoke one approved signed partner action under an exact reviewed authority revision",
      args("package","string","action","string","request_id","string","payload","object","expected_authority_revision","string"),
      "package","action","request_id","payload","expected_authority_revision"));
    tools.put(tool("control_phone_app_operation","Read status or request cancellation of an already-submitted app operation",
      args("package","string","request_id","string","cancel","boolean"),"package","request_id"));
    tools.put(tool("control_phone_app_launch","Request app launch when Control is foreground",
      args("package","string"),"package"));
    tools.put(tool("control_phone_chat_new","Request New chat navigation; requires external visual confirmation",null));
    tools.put(tool("control_phone_chat_direct","Directly type and tap blue Send in the visible ChatGPT writing bar (no queue)",
      args("message","string"),"message"));
    tools.put(tool("control_phone_continuation_status","Inspect owner-enabled checkpoint lifecycle",null));
    tools.put(tool("control_phone_continuation_queue","Queue canonical-project-referenced ChatGPT continuation",
      args("project","string","checkpoint_id","string","priority_tier","string",
        "spec_reference","string","message","string"),
      "project","checkpoint_id","priority_tier","spec_reference","message"));
    tools.put(tool("control_phone_continuation_dispatch","Attempt safe queued ChatGPT app submission",null));
    tools.put(tool("control_phone_continuation_ack","Acknowledge a real observed ChatGPT response",
      args("checkpoint_id","string","response_receipt","string"),"checkpoint_id","response_receipt"));
    tools.put(tool("control_phone_continuation_cancel","Cancel a queued/unverified-failure checkpoint",null));
    tools.put(tool("control_phone_observation_status","Inspect owner-selected app observation",null));
    tools.put(tool("control_phone_observation_events","Fetch bounded local observation events",null));
    tools.put(tool("control_phone_observation_frame","Fetch latest recorded selected-app frame",null));
    tools.put(tool("control_phone_observation_timeline","List retained sampled frames with timestamps",null));
    tools.put(tool("control_phone_observation_get_frame","Retrieve a selected retained gameplay evidence image",
      args("frame_id","string"),"frame_id"));
    tools.put(tool("control_phone_voice_enable","Enable owner-consented microphone when Control is foreground",null));
    tools.put(tool("control_phone_voice_stop","Stop owner-enabled microphone and speaker session",null));
    tools.put(tool("control_phone_voice_settings","Read installed Android TTS voice and natural speech settings",null));
    tools.put(tool("control_phone_voice_configure","Configure bounded Android TTS rate and pitch",
      args("rate","number","pitch","number"),"rate","pitch"));
    tools.put(tool("control_phone_voice_status","Read owner-enabled on-device voice question state",null));
    tools.put(tool("control_phone_voice_question","Speak once; listen with owner-enabled microphone",
      args("text","string","locale","string","question_id","string"),"text"));
    tools.put(tool("control_phone_voice_command","Ask owner for a spoken request and send it via real ChatGPT writing bar",
      args("locale","string")));
    tools.put(tool("control_phone_voice_say","Speak the assistant reply without opening microphone",
      args("text","string","locale","string"),"text"));
    tools.put(tool("control_phone_voice_ack","Acknowledge completed speech answer and erase transcript",
      args("question_id","string"),"question_id"));
    tools.put(tool("control_phone_cycle_status","Read durable ChatGPT checkpoint cycle state",null));
    tools.put(tool("control_phone_network_status","Inspect mobile-data, VPN and authenticated relay readiness",null));
    return new JSONObject().put("tools",tools);
  }
  private static JSONObject textContent(Object value)throws Exception{
    return new JSONObject().put("content",new JSONArray().put(
      new JSONObject().put("type","text").put("text",String.valueOf(value))));
  }
  private static JSONObject imageContent(byte[] jpeg)throws Exception{
    return imageContent(jpeg,"image/jpeg");
  }
  private static JSONObject imageContent(byte[] pixels,String mime)throws Exception{
    if(pixels==null||pixels.length==0)throw new IllegalStateException("Authorized screen frame not ready");
    if(!"image/jpeg".equals(mime)&&!"image/png".equals(mime))throw new IllegalArgumentException("Invalid raster encoding");
    return new JSONObject().put("content",new JSONArray().put(
      new JSONObject().put("type","image").put("mimeType",mime)
      .put("data",Base64.encodeToString(pixels,Base64.NO_WRAP))));
  }
  private static int pixelArgument(JSONObject args,String key)throws Exception{
    Object value=args.get(key);
    if(!(value instanceof Integer)&&!(value instanceof Long))
      throw new IllegalArgumentException("Native pixel coordinates must be integers");
    long n=((Number)value).longValue();
    if(n<0||n>8192)throw new IllegalArgumentException("Native pixel coordinate out of range");
    return (int)n;
  }
  private static JSONObject invoke(AgentService owner,String name,JSONObject args)throws Exception{
    if(!ControlSecurityPolicy.canTool(owner,name))
      throw new SecurityException("Remote tool denied by local owner security level");
    switch(name){
      case "control_phone_status":
        return textContent(new JSONObject().put("ok",true).put("android",Build.VERSION.RELEASE)
          .put("device",Build.MODEL).put("capture",CaptureService.active)
          .put("accessibility",ControlAccessibilityService.active!=null)
          .put("version",owner.getPackageManager().getPackageInfo(owner.getPackageName(),0).versionName).put("service_recovery",owner.recoveryStatus()));
      case "control_phone_bridge_status":
      case "control_phone_direct_status":return textContent(PhoneDirectMcp.status());
      case "control_phone_installed_identity":{
        if(args.length()!=0)throw new IllegalArgumentException("Installed identity takes no arguments");
        JSONObject readback=ControlInstalledIdentity.read(owner);
        if(!ControlSecurityPolicy.canTool(owner,name))throw new SecurityException("Diagnostic authorization changed");
        return textContent(readback);
      }
      case "control_phone_own_logcat":return textContent(owner.ownLogcat());
      case "control_phone_diagnostic_events":return textContent(
        ControlEventJournal.recent(owner,args.optLong("since",0),args.optInt("limit",100)));
      case "control_phone_exit_history":return textContent(
        ControlCrashDiagnostics.recentExitHistory(owner));
      case "control_phone_security_status":return textContent(
        ControlSecurityPolicy.status(owner));
      case "control_phone_permission_matrix":return textContent(
        ControlPermissionMatrix.status(owner));
      case "control_phone_vpn_status":return textContent(ControlPrivateVpn.status(owner));
      case "control_phone_health":return textContent(owner.health());
      case "control_phone_transfer_export_list":
        if(args.length()!=0)throw new IllegalArgumentException("Invalid export list request");
        return textContent(PhoneExportStore.list(owner));
      case "control_phone_transfer_export_chunk":return textContent(PhoneExportStore.chunk(owner,args));
      case "control_phone_transfer_start":
        return textContent(owner.transferStore().start(args));
      case "control_phone_transfer_chunk":{
        String id=args.getString("transfer_id");
        String encoded=args.getString("data");
        long offset=args.getLong("offset");
        if(!id.matches("[A-Za-z0-9_-]{8,64}")||encoded.length()>699052||offset<0)
          throw new IllegalArgumentException("Invalid bounded transfer chunk");
        byte[] bytes=java.util.Base64.getDecoder().decode(encoded);
        if(bytes.length<1||bytes.length>512*1024||offset>TransferCapacityPolicy.MAX_FILE_BYTES-bytes.length)
          throw new IllegalArgumentException("Invalid transfer chunk size");
        return textContent(owner.transferStore().append(id,offset,new java.io.ByteArrayInputStream(bytes),bytes.length));
      }
      case "control_phone_transfer_status":return textContent(owner.transferStore().status(args.getString("transfer_id")));
      case "control_phone_transfer_finish":return textContent(owner.transferStore().finish(args.getString("transfer_id")));
      case "control_phone_transfer_cancel":return textContent(owner.transferStore().cancel(args.getString("transfer_id")));
      case "control_phone_performance_status":return textContent(PerformanceManager.status(owner));
      case "control_phone_performance_mode":return textContent(
        PerformanceManager.setMode(owner,args.getString("mode")));
      case "control_phone_performance_optimize":return textContent(
        PerformanceManager.prioritizeForegroundNow(owner));
      case "control_phone_ui":{
        ControlAccessibilityService service=ControlAccessibilityService.active;
        if(service==null)throw new IllegalStateException("Owner has not enabled Android Accessibility");
        return textContent(service.dump());
      }
      case "control_phone_screen_detail":{
        if(args.length()!=4)throw new IllegalArgumentException("Exactly four native pixel bounds required");
        return imageContent(CaptureService.detailPng(pixelArgument(args,"left"),pixelArgument(args,"top"),
          pixelArgument(args,"width"),pixelArgument(args,"height")),"image/png");
      }
      case "control_phone_screen":{
        CaptureService.Frame frame=CaptureService.currentFrame(5000L);
        if(frame==null)throw new IllegalStateException("No fresh authorized screen frame");
        return imageContent(frame.jpeg);
      }
      case "control_phone_stream_status":return textContent(owner.nativeStreamStatus());
      case "control_phone_input":{
        ControlAccessibilityService access=ControlAccessibilityService.active;
        if(access==null)throw new IllegalStateException("Owner has not enabled Android Accessibility");
        return textContent(new JSONObject().put("ok",access.action(args)));
      }
      case "control_phone_apps":return textContent(AppCatalog.list(owner));
      case "control_phone_app_bridges":return textContent(AppBridge.list(owner));
      case "control_phone_ai_model_status":return textContent(NativeControlKernel.availability());
      case "control_phone_ai_submit":return textContent(OnDeviceAiJobs.submit(owner,args));
      case "control_phone_ai_job":return textContent(OnDeviceAiJobs.status(owner,args.getString("request_id")));
      case "control_phone_ai_cancel":return textContent(OnDeviceAiJobs.cancel(owner,args.getString("request_id")));
      case "control_phone_app_capabilities":return textContent(AppBridge.capabilities(owner,args.getString("package")));
      case "control_phone_intent_dispatch":return textContent(AppIntentFastPath.route(owner,args));
      case "control_phone_app_invoke":return textContent(AppBridge.invoke(owner,args));
      case "control_phone_app_invoke_pinned":return textContent(AppBridge.invokePinned(owner,args));
      case "control_phone_app_operation":return textContent(AppBridge.operation(owner,
        args.getString("package"),args.getString("request_id"),args.optBoolean("cancel",false)));
      case "control_phone_app_launch":return textContent(AppCatalog.requestLaunch(owner,args.getString("package")));
      case "control_phone_chat_direct":{
        ControlAccessibilityService control=ControlAccessibilityService.active;
        if(control==null)throw new IllegalStateException("Accessibility not enabled");
        String message=args.getString("message");
        if(message.isBlank()||message.length()>3000)
          throw new IllegalArgumentException("Invalid direct ChatGPT message");
        if(!"com.openai.chatgpt".equals(control.currentPackage()))
          return textContent(new JSONObject().put("sent",false).put("stage","foreground_requested")
            .put("details",control.requestChatForeground()));
        JSONObject keyboard=control.prepareChatKeyboard();
        if(!keyboard.optBoolean("ready",false))
          return textContent(new JSONObject().put("sent",false).put("stage","writing_bar_focus_requested")
            .put("details",keyboard));
        return textContent(control.sendChatMessage(message));
      }
      case "control_phone_chat_new":{
        ControlAccessibilityService service=ControlAccessibilityService.active;
        if(service==null)throw new IllegalStateException("Accessibility not enabled");
        return textContent(service.requestNewChat());
      }
      case "control_phone_continuation_status":{
        JSONObject state=owner.continuationStore().status();state.remove("pending");return textContent(state);
      }
      case "control_phone_continuation_queue":return textContent(owner.continuationStore().queue(args));
      case "control_phone_continuation_dispatch":return textContent(owner.continuationStore().dispatch());
      case "control_phone_continuation_ack":return textContent(owner.continuationStore().acknowledge(
        args.getString("checkpoint_id"),args.getString("response_receipt")));
      case "control_phone_continuation_cancel":return textContent(owner.continuationStore().cancel());
      case "control_phone_observation_status":return textContent(AppObservation.status(owner));
      case "control_phone_observation_events":return textContent(AppObservation.recentEvents(owner,80));
      case "control_phone_observation_frame":return imageContent(AppObservation.latestRecordedFrame(owner));
      case "control_phone_observation_timeline":return textContent(AppObservation.timeline(owner,100));
      case "control_phone_observation_get_frame":
        return imageContent(AppObservation.recordedFrame(owner,args.getString("frame_id")));
      case "control_phone_network_status":return textContent(TransportConnectivity.report(owner));
      case "control_phone_cycle_status":return textContent(new JSONObject()
        .put("controller","chatgpt").put("android_autonomous_cycle",false)
        .put("checkpoint",owner.continuationStore().status()));
      case "control_phone_cycle_start":
      case "control_phone_cycle_pause":
      case "control_phone_cycle_resume":
      case "control_phone_cycle_stop":
      case "control_phone_cycle_confirm_new_chat":
        throw new IllegalStateException("Android-owned cycles are disabled. "+
          "Use ChatGPT-operated control_phone_continuation_queue, dispatch, status and ack.");
      case "control_phone_voice_enable":return textContent(VoiceDialogueService.enableFromOwnerApi(owner));
      case "control_phone_voice_stop":return textContent(VoiceDialogueService.stopFromOwnerApi(owner));
      case "control_phone_voice_settings":{
        VoiceDialogueService v=VoiceDialogueService.active;
        if(v==null)throw new IllegalStateException("Voice session not enabled");
        return textContent(v.voiceSettings());
      }
      case "control_phone_voice_configure":{
        VoiceDialogueService v=VoiceDialogueService.active;
        if(v==null)throw new IllegalStateException("Voice session not enabled");
        return textContent(v.configureVoiceSettings(args));
      }
      case "control_phone_voice_status":{
        VoiceDialogueService voice=VoiceDialogueService.active;
        return textContent(voice==null?new JSONObject().put("enabled",false)
            .put("phase","stopped"):voice.report());
      }
      case "control_phone_voice_question":{
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null)throw new IllegalStateException("Owner has not enabled the microphone voice session");
        return textContent(voice.ask(args.getString("text"),args.optString("locale","en-US"),
          args.optString("question_id","")));
      }
      case "control_phone_voice_command":{
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null)throw new IllegalStateException("Voice session not enabled");
        return textContent(voice.beginOwnerVoiceControl(args.optString("locale","en-US")));
      }
      case "control_phone_voice_say":{
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null)throw new IllegalStateException("Voice session not enabled");
        return textContent(voice.sayOnly(args.getString("text"),args.optString("locale","en-US")));
      }
      case "control_phone_voice_ack":{
        VoiceDialogueService voice=VoiceDialogueService.active;
        if(voice==null)throw new IllegalStateException("Voice session not enabled");
        return textContent(voice.acknowledge(args.getString("question_id")));
      }
      default:throw new IllegalArgumentException("Unknown MCP tool: "+name);
    }
  }
  static JSONObject handle(AgentService owner,JSONObject message){
    Object id=message.opt("id");
    if(id==null||id==JSONObject.NULL)return null; // JSON-RPC notification
    JSONObject result=new JSONObject();
    try{
      result.put("jsonrpc","2.0").put("id",id);
      String method=message.optString("method","");
      switch(method){
        case "initialize":
          result.put("result",new JSONObject().put("protocolVersion",VERSION)
            .put("capabilities",new JSONObject().put("tools",new JSONObject()))
            .put("serverInfo",new JSONObject().put("name","asterion-control-android")
              .put("version",owner.getPackageManager().getPackageInfo(owner.getPackageName(),0).versionName)));
          break;
        case "ping":result.put("result",new JSONObject());break;
        case "tools/list":result.put("result",tools());break;
        case "tools/call":{
          JSONObject parameters=message.optJSONObject("params");
          if(parameters==null)throw new IllegalArgumentException("Missing tools/call params");
          String name=parameters.getString("name");
          JSONObject arguments=parameters.optJSONObject("arguments");
          result.put("result",invoke(owner,name,arguments==null?new JSONObject():arguments));
          break;
        }
        default:result.put("error",new JSONObject().put("code",-32601)
          .put("message","Unknown MCP method"));break;
      }
    }catch(AgentService.SubsystemRecoveringException recovering){
      try{result.put("error",new JSONObject().put("code",-32051)
        .put("message","Phone service recovering authorized durable state").put("data",new JSONObject().put("effect_dispatched",false)));}
      catch(Exception ignored){}
    }catch(Exception e){
      try{result.put("error",new JSONObject().put("code",-32000)
        .put("message",e.getClass().getSimpleName()+": "+String.valueOf(e.getMessage())));}
      catch(Exception ignored){}
    }
    return result;
  }
}
