package com.asterion.control;
import java.net.InetAddress;
public final class VpnRouteScopeTest {
  private static void test(String ip,int mask,boolean want)throws Exception{
    if(VpnRouteScope.privateSubnet(InetAddress.getByName(ip).getAddress(),mask)!=want)
      throw new AssertionError(ip+"/"+mask);
  }
  private static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
  private static byte[] ip(String s)throws Exception{return InetAddress.getByName(s).getAddress();}
  private static void exactHost(String host,String[] included)throws Exception{
    byte[] pc=ip(host);
    var full=new VpnRouteScope.Prefix(new byte[pc.length],0);
    var routes=VpnRouteScope.minusHost(full,pc);
    check(routes.size()==pc.length*8,"Exact host complement size");
    check(VpnRouteScope.coversExcept(routes,pc.length,pc),"Complete exact-host complement");
    check(!VpnRouteScope.coversExcept(routes,pc.length,null),"Not strict full coverage");
    check(VpnRouteScope.coversExcept(java.util.List.of(full),pc.length,null),"Strict full coverage");
    check(!VpnRouteScope.coversExcept(java.util.List.of(full),pc.length,pc),"Cannot claim excluded host is exempt");
    for(var r:routes)check(!r.contains(pc),"Paired host must not enter tunnel");
    for(String addr:included){
      byte[] other=ip(addr);
      check(routes.stream().anyMatch(r->r.contains(other)),"Unexpected bypass: "+addr);
    }
    var incomplete=new java.util.ArrayList<>(routes);incomplete.remove(0);
    check(!VpnRouteScope.coversExcept(incomplete,pc.length,pc),"Missing public route must fail");
  }
  private static void effectiveRoutes(String zero,String hole,String halfA,String halfB,String resolver,int mask)throws Exception{
    byte[] host=ip(resolver);
    var routes=new java.util.ArrayList<VpnRouteScope.Prefix>();
    routes.add(new VpnRouteScope.Prefix(ip(zero),0));
    routes.add(new VpnRouteScope.Prefix(ip(hole),mask,false));
    check(!VpnRouteScope.coversExcept(routes,host.length,null),"Specific exclusion overrides default");
    check(!VpnRouteScope.unicastTo(routes,host),"Excluded DNS address does not inherit default");
    routes.add(new VpnRouteScope.Prefix(ip(hole),mask));
    check(!VpnRouteScope.coversExcept(routes,host.length,null),"Ambiguous equal-length route cannot qualify");
    routes.add(new VpnRouteScope.Prefix(ip(halfA),mask+1));
    check(!VpnRouteScope.coversExcept(routes,host.length,null),"Restoring only half leaves a hole");
    routes.add(new VpnRouteScope.Prefix(ip(halfB),mask+1));
    check(VpnRouteScope.coversExcept(routes,host.length,null),"Both more specific routes restore coverage");
    check(VpnRouteScope.unicastTo(routes,host),"Restored DNS address has effective coverage");
  }
  private static void explicitPairedThrow(String host)throws Exception{
    byte[] address=ip(host);
    var all=new VpnRouteScope.Prefix(new byte[address.length],0);
    var exclude=new VpnRouteScope.Prefix(address,address.length*8,false);
    var routes=java.util.List.of(all,exclude);
    check(VpnRouteScope.coversExcept(routes,address.length,address),"Exact active private exclusion");
    check(!VpnRouteScope.coversExcept(routes,address.length,null),"No exception without verified pairing");
    check(!VpnRouteScope.unicastTo(routes,address),"DNS at the paired exception is not routed through VPN");
  }
  public static void main(String[] args)throws Exception{
    test("10.0.0.0",8,true);test("10.0.0.0",7,false);
    test("172.16.0.0",12,true);test("172.16.0.0",11,false);
    test("192.168.0.0",16,true);test("192.168.0.0",15,false);
    test("100.64.0.0",10,true);test("100.64.0.0",9,false);
    test("0.0.0.0",1,false);test("128.0.0.0",1,false);
    test("fd00::",8,true);test("fc00::",7,true);test("fc00::",6,false);
    test("::",0,false);test("2001:4860::",32,false);
    exactHost("192.168.1.42",new String[]{"1.1.1.1","192.168.1.41","192.168.1.43","0.0.0.0","255.255.255.255","100.64.0.1"});
    exactHost("fd00::42",new String[]{"fd00::41","fd00::43","2001:4860::1","::","ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"});
    for(String address:new String[]{"8.8.8.8","100.64.0.1","2001:4860::1"}){
      byte[] a=ip(address);
      check(!VpnRouteScope.pairedPrivateHost(a),"Non-LAN exception must fail: "+address);
      try{VpnRouteScope.minusHost(new VpnRouteScope.Prefix(new byte[a.length],0),a);throw new AssertionError("Non-LAN exception accepted");}
      catch(IllegalArgumentException expected){}
    }
    effectiveRoutes("0.0.0.0","203.0.113.0","203.0.113.0","203.0.113.128","203.0.113.8",24);
    effectiveRoutes("::","2001:db8::","2001:db8::","2001:db8:8000::","2001:db8:ffff::1",32);
    var splitDefaults=new java.util.ArrayList<VpnRouteScope.Prefix>();
    for(String half:new String[]{"0.0.0.0","128.0.0.0","::","8000::"})
      splitDefaults.add(new VpnRouteScope.Prefix(ip(half),1));
    check(VpnRouteScope.completeDualStack(splitDefaults),"Equivalent partitioned defaults are fully routed");
    var missingV6=new java.util.ArrayList<>(splitDefaults);
    missingV6.remove(2);
    check(!VpnRouteScope.completeDualStack(missingV6),"Partial IPv6 coverage does not pass");
    splitDefaults.add(new VpnRouteScope.Prefix(ip("203.0.113.1"),32,false));
    check(!VpnRouteScope.completeDualStack(splitDefaults),"A public host hole cannot pass import policy");
    explicitPairedThrow("192.168.1.42");
    explicitPairedThrow("fd00::42");
    System.out.println("VPN scope, exact host complements and effective IPv4/IPv6 coverage cases passed");
  }
}
