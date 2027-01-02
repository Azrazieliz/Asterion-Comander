"""Actual local Tor route identity under inert Android network observations."""
from pathlib import Path
import tempfile
import subprocess
import shutil
import unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
STUBS={
"android.content.Context":"""public class Context{
 public final android.net.ConnectivityManager manager=new android.net.ConnectivityManager();
 public <T>T getSystemService(Class<T> type){return type.cast(manager);}
}""",
"android.net.Network":"public record Network(long handle){public long getNetworkHandle(){return handle;}}",
"android.net.NetworkCapabilities":"""public class NetworkCapabilities{
 public static final int TRANSPORT_WIFI=1,TRANSPORT_CELLULAR=2,TRANSPORT_ETHERNET=3,TRANSPORT_VPN=4,NET_CAPABILITY_VALIDATED=10,NET_CAPABILITY_INTERNET=11;
 public final java.util.Set<Integer> transports=new java.util.HashSet<>();public boolean validated=true,internet=true;
 public NetworkCapabilities(int... values){for(int v:values)transports.add(v);}
 public boolean hasTransport(int t){return transports.contains(t);}
 public boolean hasCapability(int c){return c==NET_CAPABILITY_VALIDATED&&validated||c==NET_CAPABILITY_INTERNET&&internet;}
}""",
"android.net.LinkProperties":"""import java.net.*;
 public class LinkProperties{
 public final String name;public final java.util.List<String> addresses=new java.util.ArrayList<>(),routes=new java.util.ArrayList<>();
 public final java.util.List<InetAddress> dns=new java.util.ArrayList<>();public String privateDns="";
 public LinkProperties(String n)throws Exception{name=n;addresses.add("192.0.2.2/24");routes.add("0.0.0.0/0");dns.add(InetAddress.getByName("192.0.2.53"));}
 public String getInterfaceName(){return name;}public java.util.List<String> getLinkAddresses(){return addresses;}
 public java.util.List<String> getRoutes(){return routes;}public java.util.List<InetAddress> getDnsServers(){return dns;}
 public boolean isPrivateDnsActive(){return !privateDns.isEmpty();}public String getPrivateDnsServerName(){return privateDns;}
}""",
"android.net.ConnectivityManager":"""public class ConnectivityManager{
 public Network active;public final java.util.Map<Network,NetworkCapabilities> caps=new java.util.LinkedHashMap<>();
 public final java.util.Map<Network,LinkProperties> links=new java.util.HashMap<>();
 public Network getActiveNetwork(){return active;}public NetworkCapabilities getNetworkCapabilities(Network n){return caps.get(n);}
 public LinkProperties getLinkProperties(Network n){return links.get(n);}
 public Network[] getAllNetworks(){return caps.keySet().toArray(Network[]::new);}
}"""
}
RUN=r"""package com.asterion.control;
import android.content.*;import android.net.*;
class TorIdentityProof{
 static int assertions;
 static void check(boolean yes){if(!yes)throw new AssertionError(assertions);assertions++;}
 public static void main(String[] args)throws Exception{
    Context app=new Context();var cm=app.manager;
    Network wifi=new Network(11),cell=new Network(22),tun=new Network(77);
    cm.caps.put(wifi,new NetworkCapabilities(NetworkCapabilities.TRANSPORT_WIFI));cm.links.put(wifi,new LinkProperties("wlan0"));
    cm.caps.put(cell,new NetworkCapabilities(NetworkCapabilities.TRANSPORT_CELLULAR));cm.links.put(cell,new LinkProperties("rmnet0"));
    cm.active=wifi;
    var before=ControlTorRouteIdentity.observe(app);check(before!=null&&!before.vpn()&&before.physical().handle()==11);
    cm.active=tun;cm.caps.put(tun,new NetworkCapabilities(NetworkCapabilities.TRANSPORT_VPN,NetworkCapabilities.TRANSPORT_WIFI));
    var through=ControlTorRouteIdentity.observe(app);check(through.protectedOn(tun)&&through.matchesBaseline(before.physical()));
    check(through.stable(ControlTorRouteIdentity.observe(app)));
    cm.links.get(cell).dns.add(java.net.InetAddress.getByName("192.0.2.54")); // unselected transport
    check(through.stable(ControlTorRouteIdentity.observe(app)));
    cm.links.get(wifi).addresses.add("2001:db8::2/64");
    var sameHandleChanged=ControlTorRouteIdentity.observe(app);
    check(!through.stable(sameHandleChanged)&&!sameHandleChanged.matchesBaseline(before.physical()));
    cm.caps.put(tun,new NetworkCapabilities(NetworkCapabilities.TRANSPORT_VPN,NetworkCapabilities.TRANSPORT_CELLULAR));
    var handedOff=ControlTorRouteIdentity.observe(app);check(!handedOff.matchesBaseline(before.physical())&&!through.stable(handedOff)&&handedOff.physical().handle()==22);
    cm.caps.put(tun,new NetworkCapabilities(NetworkCapabilities.TRANSPORT_VPN));
    var ambiguous=ControlTorRouteIdentity.observe(app);check(ambiguous.physical()==null&&!ambiguous.matchesBaseline(before.physical())&&ambiguous.stable(ControlTorRouteIdentity.observe(app)));
    cm.caps.remove(cell);check(!ambiguous.stable(ControlTorRouteIdentity.observe(app)));
    cm.links.remove(wifi);check(ControlTorRouteIdentity.observe(app).physical()==null);
    cm.caps.remove(wifi);var unknown=ControlTorRouteIdentity.observe(app);
    check(unknown.protectedOn(tun)&&unknown.physical()==null&&!unknown.matchesBaseline(before.physical()));
    cm.active=cell;check(ControlTorRouteIdentity.observe(app)==null);
    String two=ControlTorRouteIdentity.describeExit("8.8.8.8","8.8.4.4","FR");
    check(two.contains("Tor check: 8.8.8.8")&&two.contains("Independent check: 8.8.4.4 · observed country FR")&&!two.contains("8.8.8.8 ·"));
    check(ControlTorRouteIdentity.describeExit("8.8.8.8","8.8.8.8","US").contains("8.8.8.8 · observed country US"));
    check(ControlTorRouteIdentity.describeExit("8.8.8.8","8.8.4.4","").contains("country unavailable"));
    System.out.println(assertions+" actual local route identity, mismatch and geography checks passed");
 }
}
"""

class TorUnderlayTest(unittest.TestCase):
 def test_actual_identity_observations(self):
  javac,java=shutil.which("javac"),shutil.which("java")
  if not javac or not java:self.skipTest("JDK required")
  with tempfile.TemporaryDirectory() as work:
   files=[]
   for name,body in STUBS.items():
    p=Path(work)/(name.replace(".","/")+".java");p.parent.mkdir(parents=True,exist_ok=True)
    p.write_text("package "+name.rsplit(".",1)[0]+";\n"+body);files.append(p)
   runner=Path(work)/"TorIdentityProof.java";runner.write_text(RUN)
   subprocess.run([javac,"-d",work,*map(str,files),str(runner),*[str(SRC/f) for f in ("ControlTorRouteIdentity.java","VpnEvidencePolicy.java","VpnRouteScope.java")]],check=True,timeout=30)
   subprocess.run([java,"-cp",work,"com.asterion.control.TorIdentityProof"],check=True,timeout=15)

 def test_shipping_initial_direct_observation_and_protected_renewal(self):
  service=(SRC/"ControlTorRouteService.java").read_text()
  initial=service[service.index("if(initial)io.execute"):service.index("private void restoreHeldRoute(")]
  self.assertIn("before.active()",initial)
  self.assertIn("!before.stable(after)",initial)
  restore=service[service.index("private void restoreHeldRoute("):service.index("private void connectRelay(")]
  self.assertIn("establishHeldRoute()",restore)
  self.assertNotIn("cloudflare.com",restore)
  verify=service[service.index("private void verifyRoutedExit("):service.index("private static boolean controlOwnsCurrentNetwork(")]
  self.assertIn("!physical.stable(after)",verify)
  self.assertIn("independentlyConfirmedTor",verify)
  self.assertIn("independent[0]",verify)
  held=service[service.index("private void observeHeldUnderlay("):service.index("private void loseRouteObservation(")]
  self.assertIn("invalidatedUnderlay==proof",held)
  self.assertIn("routeGeneration=java.util.UUID.randomUUID()",held)
  self.assertIn("scheduleProof(null,1000)",held)
  self.assertNotIn("tun.close()",held)
  verified=service[service.index("static VerifiedRoute verifiedRoute("):service.index("private synchronized void markInvalidated(")]
  self.assertIn("owner.markInvalidated(proof,observed)",verified)
  self.assertIn("owner.invalidatedUnderlay==proof",verified)
  self.assertIn("ControlTorRouteIdentity.describeExit(now.ip(),now.independentIp(),now.country())",(SRC/"MainActivity.java").read_text())

if __name__=="__main__":unittest.main()
