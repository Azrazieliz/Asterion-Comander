package com.asterion.control;

import java.util.ArrayList;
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
        final boolean unicast;
        Prefix(byte[] address,int bits){this(address,bits,true);}
        Prefix(byte[] address,int bits,boolean unicast){
            if(address==null||(address.length!=4&&address.length!=16)||bits<0||bits>address.length*8)
                throw new IllegalArgumentException("Invalid route");
            this.address=address.clone();this.bits=bits;this.unicast=unicast;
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
            result.add(new Prefix(sibling,bit+1,route.unicast));
        }
        return result;
    }

    private static int bit(byte[] address,int depth){
        return (address[depth/8]>>>(7-depth%8))&1;
    }

    /** Effective longest-prefix result. Equal-length conflicting entries are
     * ambiguous, so never use them as positive evidence. */
    static boolean unicastTo(List<Prefix> routes,byte[] address){
        int best=-1;
        boolean unicast=false;
        for(Prefix route:routes){
            if(route.bits<best||!route.contains(address))continue;
            unicast=route.bits==best?unicast&&route.unicast:route.unicast;
            best=route.bits;
        }
        return unicast;
    }

    private static final class Node{
        Node left,right;
        boolean includes,blocks,exception;
        Node insert(byte[] address,int bits){
            Node node=this;
            for(int depth=0;depth<bits;depth++){
                if(bit(address,depth)==0){
                    if(node.left==null)node.left=new Node();
                    node=node.left;
                }else{
                    if(node.right==null)node.right=new Node();
                    node=node.right;
                }
            }
            return node;
        }
        static boolean covered(Node node,boolean inherited){
            if(node==null)return inherited;
            boolean unicast=node.blocks?false:node.includes||inherited;
            if(node.exception)return !unicast;
            return covered(node.left,unicast)&&covered(node.right,unicast);
        }
    }

    /** Import checks the complete declared space without assuming a single
     * default prefix. Actual OS installation is independently checked later. */
    static boolean completeDualStack(List<Prefix> routes){
        return coversExcept(routes,4,null)&&coversExcept(routes,16,null);
    }

    /** Verify the effective VPN coverage, not the union of unicast entries:
     * a more specific throw/unreachable entry can shadow a default route.
     * Only the one exact, independently paired private host may be omitted. */
    static boolean coversExcept(List<Prefix> routes,int bytes,byte[] exception){
        if(bytes!=4&&bytes!=16)return false;
        if(exception!=null&&(!pairedPrivateHost(exception)||exception.length!=bytes))return false;
        Node root=new Node();
        for(Prefix route:routes){
            if(route.address.length!=bytes)continue;
            Node leaf=root.insert(route.address,route.bits);
            if(route.unicast)leaf.includes=true;else leaf.blocks=true;
        }
        if(exception!=null)root.insert(exception,bytes*8).exception=true;
        return Node.covered(root,false);
    }
}
