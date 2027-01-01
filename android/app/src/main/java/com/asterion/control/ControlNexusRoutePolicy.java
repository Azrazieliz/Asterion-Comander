package com.asterion.control;
import java.util.ArrayList;
import java.util.List;
/** Dual-stack prefix coverage, not merely the presence of a VPN icon.
 * Upstream rejects every route type that could fall back. A terminal
 * unreachable prefix still conceals that address family. */
final class ControlNexusRoutePolicy {
    private ControlNexusRoutePolicy(){}
    static boolean fullTunnel(List<byte[]> addresses,List<Integer> lengths){
        if(addresses.size()!=lengths.size())return false;
        List<VpnRouteScope.Prefix> routes=new ArrayList<>(addresses.size());
        try{
            for(int i=0;i<addresses.size();i++)routes.add(new VpnRouteScope.Prefix(addresses.get(i),lengths.get(i)));
            return VpnRouteScope.completeDualStack(routes);
        }catch(IllegalArgumentException|NullPointerException invalid){return false;}
    }
}
