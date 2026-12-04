package com.asterion.control;

import java.math.BigInteger;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Verify complete containment of a split subnet in an approved private range. */
final class VpnRouteScope {
    private VpnRouteScope(){}
    static boolean privateSubnet(byte[] address,int prefix){
        if(address==null)return false;
        if(address.length==4){
            if(prefix<0||prefix>32)return false;
            int a=address[0]&255,b=address[1]&255;
            return (a==10&&prefix>=8)||(a==172&&b>=16&&b<=31&&prefix>=12)||
                (a==192&&b==168&&prefix>=16)||(a==100&&b>=64&&b<=127&&prefix>=10);
        }
        return address.length==16&&prefix>=7&&prefix<=128&&(address[0]&254)==252;
    }

    static final class Prefix {
        final byte[] address;
        final int bits;
        Prefix(byte[] address,int bits){
            if(address==null||(address.length!=4&&address.length!=16)||bits<0||bits>address.length*8)
                throw new IllegalArgumentException("Invalid route");
            this.address=address.clone();this.bits=bits;
            for(int i=bits;i<address.length*8;i++)
                this.address[i/8]&=(byte)~(0x80>>(i%8));
        }
        boolean contains(byte[] host){
            if(host==null||host.length!=address.length)return false;
            for(int i=0;i<bits;i++)
                if(((host[i/8]^address[i/8])&(0x80>>(i%8)))!=0)return false;
            return true;
        }
    }

    /** Only directly paired RFC1918/ULA hosts, never public IPv4/IPv6 or a
     * carrier shared address. Do not exempt a subnet or an application. */
    static boolean pairedPrivateHost(byte[] host){
        if(host==null||!privateSubnet(host,host.length*8))return false;
        return host.length==16||(host[0]&255)!=100;
    }

    /** Subtract one exact host from a route; no broader route can escape. */
    static List<Prefix> minusHost(Prefix route,byte[] host){
        if(!pairedPrivateHost(host))throw new IllegalArgumentException("Not a private paired host");
        if(!route.contains(host))return List.of(route);
        List<Prefix> result=new ArrayList<>();
        for(int bit=route.bits;bit<host.length*8;bit++){
            byte[] sibling=host.clone();
            sibling[bit/8]^=(byte)(0x80>>(bit%8));
            result.add(new Prefix(sibling,bit+1));
        }
        return result;
    }

    /** Verify the actual union of installed unicast routes. No assumption
     * that a backend UP flag or two /1 route labels imply full coverage. */
    static boolean coversExcept(List<Prefix> routes,int bytes,byte[] exception){
        if(bytes!=4&&bytes!=16)return false;
        if(exception!=null&&(!pairedPrivateHost(exception)||exception.length!=bytes))return false;
        BigInteger limit=BigInteger.ONE.shiftLeft(bytes*8);
        BigInteger excluded=exception==null?null:new BigInteger(1,exception);
        List<BigInteger[]> intervals=new ArrayList<>();
        for(Prefix route:routes){
            if(route.address.length!=bytes)continue;
            BigInteger start=new BigInteger(1,route.address);
            BigInteger end=start.add(BigInteger.ONE.shiftLeft(bytes*8-route.bits));
            if(excluded!=null&&start.compareTo(excluded)<=0&&end.compareTo(excluded)>0)
                return false;
            intervals.add(new BigInteger[]{start,end});
        }
        intervals.sort((a,b)->a[0].compareTo(b[0]));
        BigInteger next=BigInteger.ZERO;
        for(BigInteger[] interval:intervals){
            if(excluded!=null&&next.equals(excluded))next=next.add(BigInteger.ONE);
            if(interval[0].compareTo(next)>0)return false;
            if(interval[1].compareTo(next)>0)next=interval[1];
        }
        if(excluded!=null&&next.equals(excluded))next=next.add(BigInteger.ONE);
        return next.equals(limit);
    }
}
