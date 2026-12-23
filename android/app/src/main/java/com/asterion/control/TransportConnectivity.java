package com.asterion.control;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.LinkProperties;
import android.net.LinkAddress;
import android.net.RouteInfo;
import org.json.JSONObject;

/** Phone-initiated private HTTPS relay; no public inbound phone port. */
final class TransportConnectivity {
  private TransportConnectivity(){}
  static JSONObject report(Context ctx)throws Exception {
    ConnectivityManager cm=(ConnectivityManager)ctx.getSystemService(Context.CONNECTIVITY_SERVICE);
    JSONObject out=new JSONObject().put("network","offline")
      .put("connected",false).put("validated",false).put("metered",true)
      .put("https_outbound_only",true).put("requires_home_wifi",false)
      .put("requires_pc_for_phone_commands",true) // Legacy remote gateway field.
      .put("remote_phone_commands_require_gateway_host",true)
      .put("phone_native_local_operations_require_pc",false)
      .put("windows_remote_operations_require_worker",true)
      .put("windows_worker_status","not_measured")
      .put("local_agent_ready",AgentService.running&&AgentService.listenerReady)
      .put("network_observation_available",false)
      .put("direct_mcp",PhoneDirectMcp.status());
    if(cm==null)return out;
    Network current=cm.getActiveNetwork();
    NetworkCapabilities caps=current==null?null:cm.getNetworkCapabilities(current);
    // No active network is an observation; a missing capability record for
    // an active network is not evidence that the phone is disconnected.
    out.put("network_observation_available",current==null||caps!=null);
    try{
      boolean wifi=false,cellular=false,vpn=false;
      int networks=0;
      for(Network candidate:cm.getAllNetworks()){
        NetworkCapabilities candidateCaps=cm.getNetworkCapabilities(candidate);
        if(candidateCaps==null)continue;
        networks++;
        wifi|=candidateCaps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI);
        cellular|=candidateCaps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR);
        vpn|=candidateCaps.hasTransport(NetworkCapabilities.TRANSPORT_VPN);
      }
      boolean ipv4=false,ipv6=false,ipv6Global=false,default4=false,default6=false;
      int mtu=0,dns=0,routes=0;
      LinkProperties links=current==null?null:cm.getLinkProperties(current);
      if(links!=null){
        mtu=links.getMtu();dns=links.getDnsServers().size();routes=links.getRoutes().size();
        for(LinkAddress link:links.getLinkAddresses()){
          java.net.InetAddress address=link.getAddress();
          if(address instanceof java.net.Inet4Address)ipv4=true;
          if(address instanceof java.net.Inet6Address){
            ipv6=true;
            byte[] bytes=address.getAddress();
            ipv6Global|=(bytes[0]&0xe0)==0x20&&!address.isLinkLocalAddress()&&!address.isLoopbackAddress();
          }
        }
        for(RouteInfo route:links.getRoutes())if(route.isDefaultRoute()){
          java.net.InetAddress destination=route.getDestination().getAddress();
          default4|=destination instanceof java.net.Inet4Address;
          default6|=destination instanceof java.net.Inet6Address;
        }
      }
      JSONObject routeEvidence=new JSONObject().put("available",true).put("observed_networks",networks).put("wifi_present",wifi)
        .put("cellular_present",cellular).put("vpn_present",vpn).put("wifi_cellular_coexist",wifi&&cellular)
        .put("link_properties_available",links!=null).put("ipv4_present",ipv4).put("ipv6_present",ipv6)
        .put("global_ipv6_address_present",ipv6Global).put("ipv4_default_route",default4).put("ipv6_default_route",default6)
        .put("mtu",mtu).put("dns_count",dns).put("route_count",routes)
        .put("nat_status","not_measured").put("internet_reachability","not_measured");
      out.put("route_evidence",routeEvidence);
    }catch(Exception unavailable){
      // Secondary topology observations may fail independently of the
      // active network. Never turn that into a fabricated route or outage.
      out.put("route_evidence",new JSONObject().put("available",false)
        .put("nat_status","not_measured").put("internet_reachability","not_measured"));
    }
    if(caps==null)return out;
    String mode=caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)?"vpn":
      caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)?"cellular":
      caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)?"wifi":
      caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)?"ethernet":"other";
    return out.put("network",mode)
      .put("connected",caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET))
      .put("validated",caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED))
      .put("metered",cm.isActiveNetworkMetered())
      .put("data_saver_restricted",
        cm.getRestrictBackgroundStatus()==ConnectivityManager.RESTRICT_BACKGROUND_STATUS_ENABLED);
  }
  static boolean usable(Context ctx){
    try{return report(ctx).optBoolean("validated",false);}
    catch(Exception ignored){return false;}
  }
}
