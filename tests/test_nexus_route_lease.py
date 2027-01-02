"""Actual Control route publication under independent Android/peer boundary doubles."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

class NexusRouteLeaseTest(unittest.TestCase):
    def test_actual_route_publisher_authority_rotation_and_tor_transition(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        doubles={
            "android/os/Process.java":"package android.os;public class Process{public static int myUid(){return 42;}}",
            "android/os/SystemClock.java":"package android.os;public class SystemClock{public static long now=1000;public static long elapsedRealtime(){return now;}}",
            "android/os/Build.java":"package android.os;public class Build{public static class VERSION{public static int SDK_INT=35;}}",
            "android/provider/Settings.java":'package android.provider;public class Settings{public static class Global{public static int getInt(Object r,String k,int d){return 9;}}}',
            "android/content/Context.java":'''package android.content;import android.net.*;
                public class Context {public ConnectivityManager manager=new ConnectivityManager();
                    public Context getApplicationContext(){return this;}public <T>T getSystemService(Class<T> c){return c.cast(manager);}
                    public final Resolver resolver=new Resolver();
                    public Resolver getContentResolver(){return resolver;}
                    public static class Resolver{
                        public java.util.function.Supplier<android.os.Bundle> reply=()->null;
                        public int calls;
                        public android.os.Bundle call(android.net.Uri uri,String method,String arg,android.os.Bundle extras){
                            if(!"local_route".equals(method))throw new AssertionError("Wrong internal route endpoint");
                            calls++;return reply.get();
                        }
                    }}''',
            "android/os/Bundle.java":"package android.os;public class Bundle{private String result;public void putString(String k,String v){result=v;}public String getString(String k){return result;}}",
            "android/net/Uri.java":"package android.net;public class Uri{public static Uri parse(String value){return new Uri();}}",
            "android/net/Network.java":"package android.net;public class Network{long handle;public Network(long h){handle=h;}public long getNetworkHandle(){return handle;}}",
            "android/net/NetworkCapabilities.java":'''package android.net;public class NetworkCapabilities{
                public static final int TRANSPORT_VPN=1,NET_CAPABILITY_NOT_VPN=2,NET_CAPABILITY_INTERNET=3;
                public boolean vpn=true,internet=true;public int uid=42;
                public boolean hasTransport(int t){return t==TRANSPORT_VPN&&vpn;}
                public boolean hasCapability(int c){return c==NET_CAPABILITY_INTERNET&&internet||c==NET_CAPABILITY_NOT_VPN&&!vpn;}
                public int getOwnerUid(){return uid;}
            }''',
            "android/net/IpPrefix.java":'''package android.net;import java.net.*;
                public class IpPrefix {InetAddress address;int prefix;public IpPrefix(byte[] bytes,int p){try{address=InetAddress.getByAddress(bytes);}catch(Exception e){throw new RuntimeException(e);}prefix=p;}
                    public InetAddress getAddress(){return address;}public int getPrefixLength(){return prefix;}}''',
            "android/net/RouteInfo.java":'''package android.net;public class RouteInfo{
                public static final int RTN_UNICAST=1,RTN_UNREACHABLE=7;IpPrefix destination;
                public RouteInfo(IpPrefix p){destination=p;}public int getType(){return RTN_UNICAST;}
                public IpPrefix getDestination(){return destination;}}''',
            "android/net/LinkProperties.java":'''package android.net;import java.net.*;import java.util.*;
                public class LinkProperties{public List<InetAddress> dns=new ArrayList<>();public List<RouteInfo> routes=new ArrayList<>();
                    public List<InetAddress> getDnsServers(){return dns;}public List<RouteInfo> getRoutes(){return routes;}}''',
            "android/net/ConnectivityManager.java":'''package android.net;
                public class ConnectivityManager{
                    public Network network=new Network(77);public NetworkCapabilities caps=new NetworkCapabilities();public LinkProperties links=new LinkProperties();
                    public Network getActiveNetwork(){return network;}public NetworkCapabilities getNetworkCapabilities(Network n){return caps;}
                    public LinkProperties getLinkProperties(Network n){return links;}
                    public static class NetworkCallback{
                        public void onAvailable(Network n){}public void onLost(Network n){}
                        public void onCapabilitiesChanged(Network n,NetworkCapabilities caps){}public void onLinkPropertiesChanged(Network n,LinkProperties p){}
                    }public void registerDefaultNetworkCallback(NetworkCallback c){}
                }''',
            "org/json/JSONObject.java":'''package org.json;import java.util.*;
                public class JSONObject{
                    private final Map<String,Object> fields=new HashMap<>();
                    private static final Map<String,Map<String,Object>> wire=new HashMap<>();
                    public JSONObject(){}
                    public JSONObject(String data){if(!wire.containsKey(data))throw new IllegalArgumentException("Invalid fixture JSON");fields.putAll(wire.get(data));}
                    public String toString(){String data=new TreeMap<>(fields).toString();wire.put(data,new HashMap<>(fields));return data;}
                    public JSONObject put(String k,Object v){fields.put(k,v);return this;}
                    public Object opt(String k){return fields.get(k);} public boolean has(String k){return fields.containsKey(k);}
                    public boolean optBoolean(String k){return Boolean.TRUE.equals(fields.get(k));}
                    public String optString(String k){return fields.get(k) instanceof String s?s:"";}
                    public long optLong(String k){return fields.get(k) instanceof Number n?n.longValue():0;}
                    public int optInt(String k){return (int)optLong(k);}
                    public long getLong(String k){return ((Number)fields.get(k)).longValue();}
                    public String getString(String k){return (String)fields.get(k);}
                }''',
        }
        fixture='''package com.asterion.control;
import android.content.Context;import android.net.*;import android.os.SystemClock;import org.json.JSONObject;
import java.net.InetAddress;import java.lang.reflect.*;import java.util.*;
class ControlTorRouteService{
    record VerifiedRoute(long handle,String generation,boolean lockdown){}
    record State(boolean tunnel){}
    static VerifiedRoute route;static State state=new State(false);static boolean requested;
    static boolean ownerProtectionRequested(Context c){return requested;}
    static VerifiedRoute verifiedRoute(){return route;}static State status(){return state;}
}
class ControlPrivateVpn {
    static boolean up=true,full=true,transition;
    static JSONObject status(Context c){
        return new JSONObject().put("tunnel_generation",5).put("verified_active_tunnel",up)
            .put("active",up).put("android_validated_vpn_route",true).put("active_profile_verified",true)
            .put("full_tunnel_owner_approved",full).put("transition_in_progress",transition)
            .put("paired_private_host_exception",false).put("android_blocks_traffic_without_vpn",true);
    }
    static long underlayGeneration(){return 4;}
}
class AppBridge {
    static String authority="approval-a";static boolean omitDns,changeAuthorityDuringReply;
    static final List<JSONObject> sent=new ArrayList<>();
    static String approvedExternalIdentity(Context c,String pkg){if(authority.isBlank())throw new SecurityException();return authority;}
    static JSONObject observeNexusDownloadRoute(Context c,JSONObject observation,String identity){
        if(!authority.equals(identity))throw new SecurityException();
        if("active".equals(observation.optString("state"))&&!ControlNexusRoutePublisher.stillCurrent(c,observation))
            throw new SecurityException("Route changed before dispatch");
        sent.add(observation);
        JSONObject result=new JSONObject().put("full_tunnel",true).put("control_owner_verified",true)
            .put("activation_id",observation.getString("activation_id")).put("network_handle",observation.getLong("network_handle"))
            .put("observation_elapsed_realtime_ms",observation.getLong("elapsed_realtime_ms"));
        if(!omitDns)result.put("dns_mode",observation.getString("dns_mode"));
        if(changeAuthorityDuringReply){authority="approval-replaced-during-binder";changeAuthorityDuringReply=false;}
        return result;
    }
}
class BrowserDownloadProvider {
    static Uri uri(Context c){return Uri.parse("content://fixture.browser.download.internal");}
}
class RouteProof {
    static android.os.Bundle routeReply(Context main){
        try{
            android.os.Bundle reply=new android.os.Bundle();
            reply.putString("result_json",ControlNexusRoutePublisher.localBrowserRouteReceipt(main).toString());
            return reply;
        }catch(Exception invalid){throw new IllegalStateException(invalid);}
    }
    static void check(boolean value){if(!value)throw new AssertionError();}
    static JSONObject last(){return AppBridge.sent.get(AppBridge.sent.size()-1);}
    static String id(JSONObject o){return o.getString("activation_id");}
    static void tick(Method tick,long now)throws Exception{SystemClock.now=now;tick.invoke(null);}
    public static void main(String[] args)throws Exception{
        Context context=new Context();
        context.manager.links.routes.add(new RouteInfo(new IpPrefix(new byte[4],0)));
        context.manager.links.routes.add(new RouteInfo(new IpPrefix(new byte[16],0)));
        context.manager.links.dns.add(InetAddress.getByName("198.18.0.2"));
        ControlTorRouteService.route=new ControlTorRouteService.VerifiedRoute(77,"tor-1",true);
        ControlTorRouteService.state=new ControlTorRouteService.State(true);
        var app=ControlNexusRoutePublisher.class.getDeclaredField("app");app.setAccessible(true);app.set(null,context);
        var tick=ControlNexusRoutePublisher.class.getDeclaredMethod("tick");tick.setAccessible(true);
        check(ControlNexusRoutePublisher.hasCurrentRoute(context));
        tick(tick,1000);String first=id(last());check(ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        check(ControlNexusRoutePublisher.nexusRouteStatus(context)==ControlNexusRoutePublisher.NexusRouteStatus.ACKNOWLEDGED);
        ControlTorRouteService.requested=true;
        String reviewed=ControlNexusRoutePublisher.browserDownloadRouteReview(context);
        check(reviewed.equals("protected:"+first)&&ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,reviewed));
        int sent=AppBridge.sent.size();
        var local=ControlNexusRoutePublisher.localBrowserDownloadRoute(context);
        check(local!=null&&local.protectedRoute()&&local.networkHandle()==77);
        // The isolated Browser fixture has no own active network proof.
        // Its actual client must use the live main process's route receipt.
        Context browser=new Context();browser.manager.network=null;
        browser.resolver.reply=()->routeReply(context);
        var browserReview=BrowserDownloadRouteClient.read(browser);
        check(browserReview!=null&&browserReview.protectedRoute()&&browserReview.networkHandle()==77&&browser.resolver.calls==1);
        check(BrowserDownloadRouteClient.matches(browser,browserReview));
        check(BrowserDownloadRouteClient.decode(new JSONObject().put("ok","true").put("mode","ordinary").put("identity","ordinary").put("network_handle",0L))==null);
        check(BrowserDownloadRouteClient.decode(new JSONObject().put("ok",true).put("mode","protected").put("identity","bad").put("network_handle",77L))==null);
        check(BrowserDownloadRouteClient.decode(new JSONObject().put("ok",true).put("mode","ordinary").put("identity","ordinary").put("network_handle",77L))==null);
        check(BrowserDownloadRouteClient.decode(new JSONObject().put("ok",true).put("mode","ordinary").put("identity","ordinary").put("network_handle","0"))==null);

        AppBridge.authority="";check(!ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        check(ControlNexusRoutePublisher.nexusRouteStatus(context)==ControlNexusRoutePublisher.NexusRouteStatus.PEER_UNAVAILABLE);
        check(ControlNexusRoutePublisher.matchesLocalBrowserDownloadRoute(context,local)); // no Nexus approval required for own save
        check(BrowserDownloadRouteClient.matches(browser,browserReview));
        check(ControlNexusRoutePublisher.browserDownloadRouteReview(context).isEmpty()&&
              !ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,reviewed));
        tick(tick,1001);check(AppBridge.sent.size()==sent);
        AppBridge.authority="approval-b";tick(tick,1002);
        String second=id(last());check(!first.equals(second)&&ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        ControlTorRouteService.route=new ControlTorRouteService.VerifiedRoute(77,"tor-2",true);
        check(!ControlNexusRoutePublisher.matchesLocalBrowserDownloadRoute(context,local)); // same handle, different route generation
        check(!BrowserDownloadRouteClient.matches(browser,browserReview));
        tick(tick,1003);
        check("lost".equals(AppBridge.sent.get(AppBridge.sent.size()-2).optString("state"))&&
            second.equals(id(AppBridge.sent.get(AppBridge.sent.size()-2)))&&!second.equals(id(last())));
        check(ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        ControlTorRouteService.route=null; // Tor TUN retained, fresh exit proof unavailable.
        check(!ControlNexusRoutePublisher.hasCurrentRoute(context));
        check(ControlNexusRoutePublisher.localBrowserDownloadRoute(context)==null);
        check(BrowserDownloadRouteClient.read(browser)==null&&!BrowserDownloadRouteClient.ordinary(browser));
        check(ControlNexusRoutePublisher.browserDownloadRouteReview(context).isEmpty());
        tick(tick,1004);check("lost".equals(last().optString("state"))&&!ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        ControlTorRouteService.state=new ControlTorRouteService.State(false);
        context.manager.links.dns=List.of(InetAddress.getByName("1.1.1.1"));
        check(ControlNexusRoutePublisher.browserDownloadRouteReview(context).isEmpty());
        // Owner still requests Tor but the active Android VPN now describes
        // an otherwise valid WireGuard backend. Never publish that different
        // route to Nexus as a substitute for the requested protection.
        check(!ControlNexusRoutePublisher.hasCurrentRoute(context));
        int beforeWrongBackend=AppBridge.sent.size();
        tick(tick,1005);
        check(AppBridge.sent.size()==beforeWrongBackend);
        check(ControlNexusRoutePublisher.nexusRouteStatus(context)==ControlNexusRoutePublisher.NexusRouteStatus.LOCAL_UNAVAILABLE);
        ControlTorRouteService.requested=false;
        AppBridge.omitDns=true;tick(tick,1005);
        check("wireguard".equals(last().optString("kind"))&&ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        ControlTorRouteService.route=new ControlTorRouteService.VerifiedRoute(77,"tor-3",true);
        ControlTorRouteService.state=new ControlTorRouteService.State(true);
        context.manager.links.dns=List.of(InetAddress.getByName("198.18.0.2"));
        tick(tick,1006);String unack=id(last());
        check(ControlNexusRoutePublisher.hasCurrentRoute(context)&&!ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        check(ControlNexusRoutePublisher.nexusRouteStatus(context)==ControlNexusRoutePublisher.NexusRouteStatus.AWAITING_ACKNOWLEDGEMENT);
        AppBridge.omitDns=false;tick(tick,27007);
        check(!unack.equals(id(last()))&&ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        String oldAuthorityActivation=id(last());
        AppBridge.changeAuthorityDuringReply=true;tick(tick,35008);
        check(!ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        tick(tick,35009);
        check(!oldAuthorityActivation.equals(id(last()))&&ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        SystemClock.now=65010;check(!ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(context));
        context.manager.network=null;ControlTorRouteService.route=null;ControlTorRouteService.state=new ControlTorRouteService.State(false);ControlPrivateVpn.up=false;
        ControlTorRouteService.requested=true;
        check(ControlNexusRoutePublisher.browserDownloadRouteReview(context).isEmpty()); // process restore before route start
        ControlTorRouteService.requested=false;
        check("ordinary".equals(ControlNexusRoutePublisher.browserDownloadRouteReview(context)));
        var ordinary=ControlNexusRoutePublisher.localBrowserDownloadRoute(context);
        check(ordinary!=null&&!ordinary.protectedRoute()&&ControlNexusRoutePublisher.matchesLocalBrowserDownloadRoute(context,ordinary));
        check(BrowserDownloadRouteClient.ordinary(browser));
        check(!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,reviewed));
        check(ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,"ordinary"));
        ControlPrivateVpn.up=true;ControlPrivateVpn.full=false;
        check(ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,"ordinary")); // private-only VPN not IP concealment
        ControlPrivateVpn.full=true;
        check(!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,"ordinary"));
        ControlPrivateVpn.up=false;ControlPrivateVpn.transition=true;
        check(!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,"ordinary"));
        ControlPrivateVpn.transition=false;
        ControlTorRouteService.requested=true;
        check(!ControlNexusRoutePublisher.matchesBrowserDownloadRoute(context,"ordinary"));
        check(!ControlNexusRoutePublisher.matchesLocalBrowserDownloadRoute(context,ordinary));
        check(!BrowserDownloadRouteClient.ordinary(browser));
        browser.resolver.reply=()->null;check(BrowserDownloadRouteClient.read(browser)==null);
        browser.resolver.reply=()->{throw new SecurityException("Provider unavailable");};check(BrowserDownloadRouteClient.read(browser)==null);
        System.out.println("Main-process route proof across isolated Browser boundary passed");
    }
}
'''
        with tempfile.TemporaryDirectory() as work:
            root=Path(work);files=[]
            for name,data in doubles.items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(data);files.append(target)
            runner=root/"RouteProof.java";runner.write_text(fixture)
            sources=[SRC/name for name in ("ControlNexusRoutePublisher.java","ControlNexusRouteLease.java","ControlNexusRoutePolicy.java","VpnRouteScope.java","BrowserDownloadRouteClient.java")]
            subprocess.run([javac,"-d",work,runner,*files,*sources],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.RouteProof"],check=True,timeout=15)

    def test_actual_bridge_scope_and_no_route_activation_side_effect(self):
        bridge=(SRC/"AppBridge.java").read_text()
        publisher=(SRC/"ControlNexusRoutePublisher.java").read_text()
        lease=(SRC/"ControlNexusRouteLease.java").read_text()
        self.assertIn("approvalIdentity(pkg,expected).equals(peerIdentity)",bridge)
        self.assertIn('if("com.asterion.nexus".equals(pkg))ControlNexusRoutePublisher.changed()',bridge)
        self.assertIn("AppBridge.approvedExternalIdentity(context,NEXUS_PACKAGE)",publisher)
        self.assertIn("lease.current(observed,authority)",publisher)
        self.assertIn("admitted==lease&&stillCurrent(context,request)",publisher)
        self.assertIn("lostUnderSameAuthority(old,authority)",publisher)
        self.assertIn("if(mapDnsPresent||ControlTorRouteService.status().tunnel()||\n                ControlTorRouteService.ownerProtectionRequested(context))return null;",publisher)
        self.assertIn("wireguard.equals(locallyAdmitted)",publisher)
        self.assertIn("dnsReceiptMatches",lease)
        self.assertNotIn(".establish(",publisher)
        self.assertNotIn("startService(",publisher)
        self.assertNotIn("VpnService.prepare(",publisher)

        provider=(SRC/"BrowserDownloadProvider.java").read_text()
        panel=(SRC/"BrowserDownloadPanel.java").read_text()
        tor=(SRC/"ControlTorRouteService.java").read_text()
        self.assertIn('getSharedPreferences(INTENT_PREF,MODE_PRIVATE).getBoolean("enabled",false)',tor)
        self.assertIn("ControlTorRouteService.ownerProtectionRequested(context)",publisher)
        client=(SRC/"BrowserDownloadRouteClient.java").read_text()
        browser=(SRC/"BrowserActivity.java").read_text()
        transfer=(SRC/"BrowserOriginDownload.java").read_text()
        manifest=(SRC.parents[3]/"AndroidManifest.xml").read_text()
        self.assertIn('if("local_route".equals(method))result=ControlNexusRoutePublisher.localBrowserRouteReceipt(c)',provider)
        self.assertLess(provider.index("Binder.getCallingUid()!=Process.myUid()"),provider.index('if("local_route".equals(method))'))
        self.assertIn('android:name=".BrowserActivity"',manifest)
        self.assertIn('android:process=":asterion_browser"',manifest)
        self.assertIn('android:name=".BrowserDownloadProvider"',manifest)
        self.assertIn('android:exported="false"',manifest[manifest.index('android:name=".BrowserDownloadProvider"'):])
        self.assertIn('"local_route"',client)
        self.assertNotIn("ControlTorRouteService",client)
        self.assertNotIn("ControlNexusRoutePublisher",browser)
        self.assertNotIn("ControlNexusRoutePublisher",transfer)
        self.assertIn("BrowserDownloadRouteClient.ordinary(this)",browser)
        self.assertIn("BrowserDownloadRouteClient.matches(context,route)",transfer)
        self.assertIn('put("browser_route_review",routeReview)',provider)
        self.assertIn('request.putString("browser_route_review",engine.getString("browser_route_review"))',panel)
        self.assertIn("matchesBrowserDownloadRoute(c,routeReview)",provider)
        self.assertIn("AppBridge.invokeBrowserDownload(c",provider)
        self.assertIn("throws Exception",bridge[bridge.index("static JSONObject invokeBrowserDownload("):])
        dispatch=bridge[bridge.index('try{executing=submitApproved(ctx,pkg,expected,"asterion.v1.invoke",null,args,()->{'):]
        self.assertLess(dispatch.index("matchesBrowserDownloadRoute(ctx,browserRouteReview)"),dispatch.index("executing.get(7L"))
        self.assertIn("throw new BrowserRouteNotDispatched()",dispatch)
        self.assertIn('retained.edit().putString(receiptKey,binding+"|not_dispatched").commit()',dispatch)
        self.assertIn('put("dispatch_attempted",false)',bridge)

if __name__=="__main__":unittest.main()
