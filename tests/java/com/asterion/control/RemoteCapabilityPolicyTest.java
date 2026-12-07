package com.asterion.control;
import java.util.Set;
import java.util.function.Predicate;

public final class RemoteCapabilityPolicyTest {
  private static int assertions;
  private static void require(boolean valid,String message){assertions++;if(!valid)throw new AssertionError(message);}
  private static void same(String method,String path,String rpc,String kind){
    require(kind.equals(RemoteCapabilityPolicy.http(method,path)),method+" "+path);
    require(kind.equals(RemoteCapabilityPolicy.rpc("control_phone_"+rpc)),rpc);
  }
  public static void main(String[] args){
    same("GET","/health","health","status");
    same("POST","/diagnostics/events","diagnostic_events","status");
    same("GET","/transfer/status/0123456789abcdef","transfer_status","status");
    same("GET","/cycles/status","cycle_status","status");
    same("GET","/voice/settings","voice_settings","status");
    same("GET","/screen/detail/0/0/128/128","screen_detail","content");
    same("GET","/observation/frame/frame-1700000000000.jpg","observation_get_frame","content");
    same("POST","/input","input","remote_input");
    same("POST","/apps/launch","app_launch","app_launch");
    same("POST","/app-bridge/capabilities","app_capabilities","app_bridge");
    same("POST","/intent/dispatch","intent_dispatch","app_bridge");
    same("POST","/transfer/export/list","transfer_export_list","file_transfer");
    same("PUT","/transfer/chunk/0123456789abcdef","transfer_chunk","file_transfer");
    same("POST","/continuation/dispatch","continuation_dispatch","cycle_automation");
    same("GET","/diagnostics/logcat","own_logcat","developer_diagnostics");
    same("POST","/voice/settings","voice_configure","normal_only");
    same("POST","/performance/optimize","performance_optimize","normal_only");
    same("POST","/unknown","unknown","unknown");
    Predicate<String> no=cap->false,all=cap->true;
    for(String cap:Set.of("content","remote_input","app_launch","app_bridge","file_transfer","cycle_automation","normal_only","developer_diagnostics","unknown")){
      require(!RemoteCapabilityPolicy.allowed("lockdown",cap,all),"Lockdown refuses "+cap);
    }
    require(RemoteCapabilityPolicy.allowed("lockdown","status",no),"Lockdown status recovery");
    require(!RemoteCapabilityPolicy.allowed("normal","developer_diagnostics",all),"Normal cannot read developer logs");
    require(RemoteCapabilityPolicy.allowed("developer","developer_diagnostics",no),"Developer authorized logs");
    require(!RemoteCapabilityPolicy.allowed("developer","unknown",all),"Unknown fails closed");
    for(String cap:Set.of("remote_input","app_launch","app_bridge","file_transfer","cycle_automation","developer_diagnostics")){
      require(!RemoteCapabilityPolicy.allowed("custom",cap,no),"Custom denies unselected "+cap);
      require(RemoteCapabilityPolicy.allowed("custom",cap,cap::equals),"Custom exact capability "+cap);
    }
    require(!RemoteCapabilityPolicy.allowed("custom","normal_only",all),"No unapproved new custom category");
    require(!RemoteCapabilityPolicy.allowed("invalid","status",all),"Unknown mode not authorized");
    require("unknown".equals(RemoteCapabilityPolicy.http("GET","/transfer/status/../../private")),"traversal rejected");
    require("unknown".equals(RemoteCapabilityPolicy.http("POST","/app-bridge/other")),"unknown app action rejected");
    long wall=1700000000000L,elapsed=10000,end=wall+3600000;
    require(RemoteCapabilityPolicy.developerValid(wall,end,elapsed,wall+1,elapsed+1,7,7),"live Developer grant");
    require(!RemoteCapabilityPolicy.developerValid(wall,end,elapsed,wall-1,elapsed+1,7,7),"wall rollback");
    require(!RemoteCapabilityPolicy.developerValid(wall,end,elapsed,wall+1,elapsed+3600000,7,7),"elapsed expiry");
    require(!RemoteCapabilityPolicy.developerValid(wall,end,elapsed,wall+1,elapsed+1,7,8),"reboot expires");
    require(!RemoteCapabilityPolicy.developerValid(wall,end,elapsed,wall+1,elapsed+1,-1,-1),"unknown boot denied");
    System.out.println("Remote capability enforcement: "+assertions+" assertions passed");
  }
}
