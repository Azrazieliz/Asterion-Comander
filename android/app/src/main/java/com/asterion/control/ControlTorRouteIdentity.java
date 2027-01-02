package com.asterion.control;

import android.content.Context;
import android.net.ConnectivityManager;
import android.net.LinkProperties;
import android.net.Network;
import android.net.NetworkCapabilities;
import java.util.ArrayList;
import java.util.List;

/** Local observed Android route identity. This does not select/bind a
 * physical route, request a network, or perform any public IP measurement. */
final class ControlTorRouteIdentity {
    private ControlTorRouteIdentity(){}
    record Physical(long handle,int transport,boolean validated,String interfaceName,
                    List<String> addresses,List<String> routes,List<String> dns,boolean privateDns,String privateDnsServer){}
    record Observation(Network active,boolean vpn,Physical physical,List<Physical> inventory){
        boolean stable(Observation other){
            if(other==null||!active.equals(other.active)||vpn!=other.vpn)return false;
            if(physical!=null||other.physical!=null)return physical!=null&&physical.equals(other.physical);
            return inventory.equals(other.inventory);
        }
        boolean protectedOn(Network expected){return vpn&&active.equals(expected);}
        boolean matchesBaseline(Physical baseline){return baseline!=null&&baseline.equals(physical);}
    }
    private static int transports(NetworkCapabilities caps){
        return (caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)?1:0)|
            (caps.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR)?2:0)|
            (caps.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET)?4:0);
    }
    private static Physical physical(ConnectivityManager manager,Network network,NetworkCapabilities caps){
        LinkProperties link=manager.getLinkProperties(network);
        if(link==null)return null;
        ArrayList<String> addresses=new ArrayList<>(),routes=new ArrayList<>(),dns=new ArrayList<>();
        for(var item:link.getLinkAddresses())addresses.add(item.toString());
        for(var item:link.getRoutes())routes.add(item.toString());
        for(var item:link.getDnsServers())dns.add(item.getHostAddress());
        java.util.Collections.sort(addresses);java.util.Collections.sort(routes);java.util.Collections.sort(dns);
        return new Physical(network.getNetworkHandle(),transports(caps),
            caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED),
            java.util.Objects.toString(link.getInterfaceName(),""),List.copyOf(addresses),List.copyOf(routes),List.copyOf(dns),
            link.isPrivateDnsActive(),java.util.Objects.toString(link.getPrivateDnsServerName(),""));
    }
    static Observation observe(Context context){
        try{
            ConnectivityManager manager=context.getSystemService(ConnectivityManager.class);
            Network active=manager==null?null:manager.getActiveNetwork();
            if(active==null)return null;
            NetworkCapabilities caps=manager.getNetworkCapabilities(active);
            if(caps==null)return null;
            if(!caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)){
                Physical p=physical(manager,active,caps);
                if(p==null||!caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)||!p.validated()||
                    p.handle()==0||Integer.bitCount(p.transport())!=1||p.interfaceName().isBlank()||p.addresses().isEmpty())return null;
                return new Observation(active,false,p,List.of(p));
            }
            // Android may advertise an underlying transport but not its
            // exact Network. Use the existing conservative physical
            // identity resolver. An ambiguous observation cannot support
            // same-underlay direct-baseline comparison.
            Network[] known=manager.getAllNetworks();ArrayList<Physical> inventory=new ArrayList<>();
            long[] handles=new long[known.length];int[] kinds=new int[known.length];boolean[] validated=new boolean[known.length];int count=0;
            for(Network candidate:known){
                NetworkCapabilities underlying=manager.getNetworkCapabilities(candidate);
                if(underlying==null||underlying.hasTransport(NetworkCapabilities.TRANSPORT_VPN)||
                    !underlying.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET))continue;
                Physical p=physical(manager,candidate,underlying);
                // Keep unavailable link observations distinct, without
                // converting an incompletely known link into an exact
                // same-baseline witness or discarding other known links.
                if(p==null)p=new Physical(candidate.getNetworkHandle(),transports(underlying),
                    underlying.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED),"",List.of(),List.of(),List.of(),false,"");
                inventory.add(p);handles[count]=p.handle();kinds[count]=p.transport();validated[count]=p.validated();count++;
            }
            long selected=VpnEvidencePolicy.uniquePhysicalNetwork(transports(caps),
                java.util.Arrays.copyOf(handles,count),java.util.Arrays.copyOf(kinds,count),java.util.Arrays.copyOf(validated,count));
            inventory.sort(java.util.Comparator.comparingLong(Physical::handle));
            Physical physical=null;for(Physical p:inventory)if(selected!=0&&p.handle()==selected&&!p.interfaceName().isBlank()&&!p.addresses().isEmpty())physical=p;
            return new Observation(active,true,physical,List.copyOf(inventory));
        }catch(Exception|LinkageError unavailable){return null;}
    }
    /** The independent service's country belongs only to its own numeric
     * observed address. Tor may use different circuits for different sites. */
    static String describeExit(String official,String independent,String country){
        if(independent==null||independent.isBlank())return "Tor check: "+official+". Independent address unavailable.";
        String location=country==null||country.isBlank()?"country unavailable":"observed country "+country;
        return official.equals(independent)?"Observed public exit: "+official+" · "+location+".":
            "Tor check: "+official+". Independent check: "+independent+" · "+location+". Different sites observed different exits.";
    }
}
