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
    System.out.println("14 VPN scope cases and exact IPv4/IPv6 host complement checks passed");
  }
}
