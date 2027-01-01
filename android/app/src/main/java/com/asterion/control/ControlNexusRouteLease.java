package com.asterion.control;

/** One authenticated peer activation and its exact observed-route receipt.
 * It carries no credentials and never authorizes or establishes a route. */
final class ControlNexusRouteLease {
    private ControlNexusRouteLease(){}
    record Activation<R>(R route,String authority,String id,long issuedElapsed,long acknowledgedElapsed){
        boolean current(R observed,String peer){
            return observed!=null&&route.equals(observed)&&peer!=null&&!peer.isBlank()&&authority.equals(peer);
        }
        boolean acknowledged(long now){
            long age=now-acknowledgedElapsed;
            return acknowledgedElapsed>=0&&age>=0&&age<=30000L;
        }
        boolean rotate(long now){
            long reference=acknowledgedElapsed>=0?acknowledgedElapsed:issuedElapsed;
            return now<reference||now-reference>25000L;
        }
        boolean renew(long now){
            return acknowledgedElapsed<0||now-acknowledgedElapsed>=8000L;
        }
        Activation<R> confirmed(long observation){
            return observation<issuedElapsed||observation<acknowledgedElapsed?this:
                new Activation<>(route,authority,id,issuedElapsed,observation);
        }
    }
    static <R> Activation<R> fresh(R route,String authority,String id,long issuedElapsed){
        if(route==null||authority==null||authority.isBlank()||id==null||id.isBlank()||issuedElapsed<0)
            throw new IllegalArgumentException("Invalid route activation scope");
        return new Activation<>(route,authority,id,issuedElapsed,-1);
    }
    static boolean lostUnderSameAuthority(Activation<?> prior,String currentAuthority){
        return prior!=null&&currentAuthority!=null&&!currentAuthority.isBlank()&&prior.authority().equals(currentAuthority);
    }
    static boolean dnsReceiptMatches(String requested,boolean present,String observed){
        // Older ordinary-IP peers may not echo this additive field. A
        // Tor map-DNS lease cannot be called compatible without its exact
        // acknowledgement: DNS answers are synthetic and not public IPs.
        return ("ordinary_ip".equals(requested)&&!present)||
            present&&("ordinary_ip".equals(requested)||"tor_mapdns_v1".equals(requested))&&requested.equals(observed);
    }
}
