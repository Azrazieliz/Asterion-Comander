package com.asterion.control;

/** A positive official Tor check must carry a numeric, nonempty IP address.
 * Does not certify DNS leaks, fingerprinting, or anonymity beyond that request.
 */
final class TorProofPolicy {
    static boolean allowRequest(boolean closed,boolean ready,boolean checking,boolean fixedProof,
                                String method,boolean validDestination){
        return !closed&&"GET".equals(method)&&validDestination&&
            (checking?fixedProof:ready);
    }
    static final String CHECK_URL="https://check.torproject.org/api/ip";
    static boolean internalProof(String url){
        if(url==null)return false;
        try{
            java.net.URI u=java.net.URI.create(url);
            return "https".equalsIgnoreCase(u.getScheme())&&"check.torproject.org".equalsIgnoreCase(u.getHost())&&
                (u.getPort()<0||u.getPort()==443)&&u.getRawUserInfo()==null&&
                ("/api/ip".equals(u.getPath())||"/api/ip/".equals(u.getPath()));
        }catch(IllegalArgumentException invalid){return false;}
    }
    static boolean reveal(boolean closed,boolean ready,boolean checking,String committed,String current,boolean allowed){
        return !closed&&ready&&!checking&&allowed&&committed!=null&&committed.equals(current)&&!internalProof(committed);
    }
    static int backOffset(int current,java.util.function.IntFunction<String> visit,java.util.function.Predicate<String> allowed){
        if(current<1)return 0;
        String displayed=visit.apply(current);
        for(int i=current-1;i>=0;i--){
            String url=visit.apply(i);
            if(url!=null&&!url.equals(displayed)&&!internalProof(url)&&allowed.test(url))return i-current;
        }
        return 0;
    }
    static boolean isTor(boolean claim,String ip){
        if(!claim||ip==null||ip.isBlank()||ip.length()>45||ip.indexOf('%')>=0)return false;
        if(ip.indexOf(':')>=0){
            if(!ip.matches("[0-9a-fA-F:.]+"))return false;
            try{return java.net.InetAddress.getByName(ip) instanceof java.net.Inet6Address;}
            catch(Exception invalid){return false;}
        }
        String[] parts=ip.split("\\.",-1);
        if(parts.length!=4)return false;
        for(String part:parts){
            if(!part.matches("[0-9]{1,3}")||Integer.parseInt(part)>255)return false;
        }
        return true;
    }
}
