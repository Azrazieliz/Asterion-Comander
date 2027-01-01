package com.asterion.control;
import java.net.InetAddress;
import java.util.ArrayList;
import java.util.List;
/** Actual dual-stack mathematics used before Control publishes a route.
 * Literal addresses only; no real sockets or external DNS. */
public final class ControlNexusRoutePolicyTest {
    private static boolean covers(String... cidrs)throws Exception{
        List<byte[]> addresses=new ArrayList<>();List<Integer> lengths=new ArrayList<>();
        for(String cidr:cidrs){
            String[] part=cidr.split("/");
            addresses.add(InetAddress.getByName(part[0]).getAddress());lengths.add(Integer.parseInt(part[1]));
        }
        return ControlNexusRoutePolicy.fullTunnel(addresses,lengths);
    }
    private static void check(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        check(covers("0.0.0.0/0","::/0"));
        check(covers("0.0.0.0/1","128.0.0.0/1","::/1","8000::/1"));
        check(!covers("0.0.0.0/0"));
        check(!covers("0.0.0.0/0","::/1","8000::/2"));
        check(!covers("0.0.0.0/1","128.0.0.0/2","::/0"));
        check(!ControlNexusRoutePolicy.fullTunnel(List.of(new byte[4]),List.of(33)));
        System.out.println("Control route full-tunnel coverage: 6 assertions passed");
    }
}
