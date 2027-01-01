package com.asterion.control;

/** Conservative acceptance rules for actual measured VPN observations. */
final class VpnEvidencePolicy {
    private VpnEvidencePolicy(){}
    // A provider reply must not replace a profile imported after enrollment began.
    static boolean mayCommitEnrollment(String expected,String current,boolean configured,
                                       boolean transition,boolean active){
        return expected!=null&&!expected.isEmpty()&&expected.equals(current)&&
            !configured&&!transition&&!active;
    }
    // In-memory identity of both existing pairing secrets; never persisted
    // or exposed by the VPN status API. A rotated or revoked pairing must
    // not inherit the previous network exception.
    static String pairingIdentity(String windows,String phone)throws java.security.GeneralSecurityException{
        if(windows==null||phone==null||windows.length()<32||phone.length()<32)return "";
        java.security.MessageDigest sha=java.security.MessageDigest.getInstance("SHA-256");
        byte[] first=sha.digest(windows.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        byte[] second=sha.digest(phone.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        sha.update("Asterion VPN paired LAN v1".getBytes(java.nio.charset.StandardCharsets.US_ASCII));
        sha.update(first);sha.update(second);
        byte[] digest=sha.digest();
        StringBuilder text=new StringBuilder(64);
        for(byte v:digest)text.append(Character.forDigit((v&255)>>>4,16)).append(Character.forDigit(v&15,16));
        return text.toString();
    }
    static boolean retainsPairedLan(String original,String current,String originalPairing,
                                    String currentPairing,boolean directlyAttached){
        return directlyAttached&&original!=null&&original.equals(current)&&
            originalPairing!=null&&!originalPairing.isEmpty()&&originalPairing.equals(currentPairing);
    }
    static <T> T selectInitialLan(T active,java.util.List<T> attached){
        if(attached==null||attached.isEmpty())return null;
        if(active!=null&&attached.contains(active))return active;
        return uniqueReplacementLan(attached);
    }
    static <T> T uniqueReplacementLan(java.util.List<T> attached){
        // A replacement may be challenged only when its directly attached
        // physical route is unambiguous. A challenge is not a bearer grant.
        return attached!=null&&attached.size()==1?attached.get(0):null;
    }
    static boolean sameRenewalEpoch(long admitted,long current,boolean sameException,boolean transition){
        return admitted>=0&&admitted==current&&sameException&&!transition;
    }
    static boolean excludesPairedHost(java.util.List<VpnRouteScope.Prefix> routes,byte[] host,boolean full){
        if(!VpnRouteScope.pairedPrivateHost(host)||routes==null||routes.isEmpty())return false;
        for(VpnRouteScope.Prefix route:routes)if(route.contains(host))return false;
        return !full||VpnRouteScope.coversExcept(routes,4,host.length==4?host:null)&&
            VpnRouteScope.coversExcept(routes,16,host.length==16?host:null);
    }
    static boolean freshReturnReceipt(boolean paired,boolean reachable,String transport,boolean healthy){
        return paired&&reachable&&healthy&&("native_wss".equals(transport)||"private_lan".equals(transport));
    }
    static boolean nativeReturnReceipt(int code,boolean paired,boolean reachable,boolean healthy,
                                       String transport,String expectedMode,String actualMode,String directRoute,
                                       boolean connected,boolean directConnected,boolean exactDevice){
        return code==200&&paired&&reachable&&healthy&&"native_wss".equals(transport)&&
            ("vpn".equals(expectedMode)||knownTransport(expectedMode))&&expectedMode.equals(actualMode)&&
            ("self_hosted_"+expectedMode).equals(directRoute)&&connected&&directConnected&&exactDevice;
    }
    static boolean freshNativeWire(long observedUnix,long age,long maxAge){
        return observedUnix>0&&age>=0&&age<=maxAge;
    }
    static boolean validExitCountry(String code){
        return code!=null&&code.matches("[A-Z]{2}")&&
            java.util.Arrays.asList(java.util.Locale.getISOCountries()).contains(code);
    }
    static String observedPublicAddress(String value,boolean ipv6){
        if(value==null||value.isEmpty()||value.length()>45)return "";
        try {
            if(ipv6){
                if(!value.matches("[0-9A-Fa-f:]+")||!value.contains(":"))return "";
                java.net.InetAddress address=java.net.InetAddress.getByName(value);
                if(!(address instanceof java.net.Inet6Address))return "";
                byte[] b=address.getAddress();
                // Only global-unicast observations; not local, transition
                // mapped, documentation or deprecated 6to4 values.
                if((b[0]&0xe0)!=0x20||(b[0]==0x20&&b[1]==2)||
                   (b[0]==0x20&&b[1]==1&&b[2]==0x0d&&(b[3]&255)==0xb8)||
                   (b[0]==0x3f&&(b[1]&255)==0xff&&(b[2]&0xf0)==0))return "";
                return address.getHostAddress();
            }
            String[] parts=value.split("\\.",-1);
            if(parts.length!=4)return "";
            int[] b=new int[4];
            for(int i=0;i<4;i++){
                if(!parts[i].matches("0|[1-9][0-9]{0,2}"))return "";
                b[i]=Integer.parseInt(parts[i]);if(b[i]>255)return "";
            }
            int x=b[0],y=b[1],z=b[2];
            if(x==0||x==10||x==127||x>=224||(x==100&&y>=64&&y<=127)||
               (x==169&&y==254)||(x==172&&y>=16&&y<=31)||
               (x==192&&((y==168)||(y==0&&(z==0||z==2))||(y==88&&z==99)))||
               (x==198&&(y==18||y==19||(y==51&&z==100)))||(x==203&&y==0&&z==113))return "";
            return value;
        }catch(java.net.UnknownHostException|NumberFormatException invalid){return "";}
    }

    /** Cloudflare may return an actual globally routable address while
     * geography is unavailable (for example a Tor-specific T1 or XX code).
     * Separate these independent statements. Duplicate IP fields always
     * invalidate the address; ambiguous geography never qualifies country.
     */
    static String[] traceAddressObservation(String body){
        String address=null,country=null;boolean countryConflict=false;
        if(body==null)return new String[]{"",""};
        for(String line:body.split("\\R")){
            if(line.startsWith("ip=")){
                if(address!=null)return new String[]{"",""};
                String raw=line.substring(3);
                address=observedPublicAddress(raw,raw.contains(":"));
            }else if(line.startsWith("loc=")){
                if(country!=null)countryConflict=true;
                country=line.substring(4);
            }
        }
        if(address==null||address.isEmpty())return new String[]{"",""};
        return new String[]{address,!countryConflict&&validExitCountry(country)?country:""};
    }
    /** Existing geography-specific callers still require BOTH facts. */
    static String[] traceObservation(String body){
        String[] result=traceAddressObservation(body);
        return result[1].isEmpty()?new String[]{"",""}:result;
    }
    static String publicAddress(String ip){
        return ip==null?"":observedPublicAddress(ip,ip.contains(":"));
    }
    static boolean samePublicFamily(String first,String second){
        String a=publicAddress(first),b=publicAddress(second);
        return !a.isEmpty()&&!b.isEmpty()&&a.contains(":")==b.contains(":");
    }
    /** Both the actual Tor authority AND an independently observed changed
     * address in the original address family are necessary. Unknown
     * geography is not permission to accept an absent or unchanged IP. */
    static boolean independentlyReplacedTor(String direct,boolean torClaim,String torIp,String independent){
        String before=publicAddress(direct),tor=publicAddress(torIp),after=publicAddress(independent);
        return !before.isEmpty()&&!tor.isEmpty()&&torClaim&&!tor.equals(before)&&
            samePublicFamily(before,after)&&!after.equals(before);
    }
    /** A restart under Android lockdown may have no lawful fresh direct
     * measurement. An independent endpoint must then observe the same exact
     * numeric exit as the official Tor authority. This proves these protected
     * requests, not IP replacement relative to an unmeasured direct address. */
    static boolean independentlyConfirmedTor(boolean torClaim,String torIp,String independent){
        String tor=publicAddress(torIp),after=publicAddress(independent);
        return torClaim&&!tor.isEmpty()&&tor.equals(after);
    }
    static boolean sameExitProfile(String observed,String current){
        return observed!=null&&!observed.isEmpty()&&observed.equals(current);
    }
    static boolean sameUnderlay(long observed,long current){
        return observed>=0&&observed==current;
    }
    static boolean currentCoexistenceProof(boolean up,boolean transition,long admitted,long generation,
                                            boolean sameLan,boolean routeValid,long age,long maxAge){
        return up&&!transition&&admitted>=0&&admitted==generation&&sameLan&&routeValid&&age>=0&&age<maxAge;
    }
    static boolean fullRoute(boolean vpn,boolean validated,boolean ipv4,boolean ipv6,int dnsCount){
        return vpn&&validated&&ipv4&&ipv6&&dnsCount>0;
    }
    static boolean knownTransport(String transport){
        return "wifi".equals(transport)||"cellular".equals(transport)||"ethernet".equals(transport);
    }
    static boolean comparable(String before,String after,long age,long maxAge){
        return knownTransport(before)&&before.equals(after)&&age>=0&&age<maxAge;
    }
    /** A single Android-advertised transport may resolve Wi-Fi plus
     * cellular inventory, but not two plausible networks of that type. */
    static long uniquePhysicalNetwork(int advertised,long[] handles,int[] transports,boolean[] validated){
        if(handles.length!=transports.length||handles.length!=validated.length||
           (advertised!=0&&Integer.bitCount(advertised)!=1))return 0;
        long handle=0;
        boolean verified=false;
        for(int i=0;i<handles.length;i++){
            int candidate=transports[i];
            if(advertised!=0&&(candidate&advertised)==0)continue;
            if(handles[i]==0||Integer.bitCount(candidate)!=1||handle!=0)return 0;
            handle=handles[i];verified=validated[i];
        }
        return verified?handle:0;
    }
    static boolean sameBaseline(long activeNetwork,long savedNetwork,int boot,int savedBoot,long age,long maxAge){
        return activeNetwork!=0&&activeNetwork==savedNetwork&&boot>=0&&boot==savedBoot&&age>=0&&age<maxAge;
    }
    // A negative observation is not proof of a blocked family. If a family
    // appears/disappears during the sample, don't compare a moving target.
    static boolean stableEgress(String ipv4,String ipv6,String next4,String next6){
        return (!ipv4.isEmpty()||!ipv6.isEmpty())&&ipv4.equals(next4)&&ipv6.equals(next6);
    }
    static boolean exitReplaced(boolean baseline,boolean route,boolean peer,String before,String after){
        if(!baseline||!route||!peer||after==null)return false;
        boolean ipv6=after.contains(":");
        String original=observedPublicAddress(before,ipv6),observed=observedPublicAddress(after,ipv6);
        return !original.isEmpty()&&!observed.isEmpty()&&!original.equals(observed);
    }
    static String ipv6Assessment(boolean comparable,boolean route,boolean peer,String before,String after){
        if(!comparable||!route||!peer)return "inconclusive";
        String original=observedPublicAddress(before,true),observed=observedPublicAddress(after,true);
        if(original.isEmpty()||observed.isEmpty())return "inconclusive_ipv6_unavailable";
        return original.equals(observed)?"unchanged_ipv6_possible_leak":"ipv6_address_changed";
    }
    static String dualStackAssessment(boolean comparable,boolean route,boolean peer,
                                      String before4,String before6,String after4,String after6){
        if(!comparable||!route||!peer)return "inconclusive";
        return observedAddressReplacement(before4,before6,after4,after6);
    }
    static String observedAddressReplacement(String before4,String before6,String after4,String after6){
        String original4=observedPublicAddress(before4,false),observed4=observedPublicAddress(after4,false);
        String original6=observedPublicAddress(before6,true),observed6=observedPublicAddress(after6,true);
        boolean compared4=!original4.isEmpty()&&!observed4.isEmpty();
        boolean compared6=!original6.isEmpty()&&!observed6.isEmpty();
        if((compared4&&original4.equals(observed4))||(compared6&&original6.equals(observed6)))
            return "unchanged_public_address_detected";
        if(!compared4||!compared6)return "one_or_more_families_unobserved";
        return "both_public_addresses_changed";
    }
    static boolean sampleFitsWindow(long elapsed,long target){
        return elapsed>=0&&elapsed<target;
    }
    static String countryChange(String direct,String tunnel,String directFamily,String tunnelFamily,
                                String direct4,String direct6,String vpn4,String vpn6){
        if(!validExitCountry(direct)||!validExitCountry(tunnel))return "country_unavailable";
        if(!directFamily.equals(tunnelFamily)||!("IPv4".equals(tunnelFamily)||"IPv6".equals(tunnelFamily)))
            return "country_address_family_mismatch";
        if(direct.equals(tunnel))return "same_country";
        boolean v6="IPv6".equals(tunnelFamily);
        if(!exitReplaced(true,true,true,v6?direct6:direct4,v6?vpn6:vpn4))
            return "country_changed_without_address_replacement";
        return "different_country";
    }
    static boolean betterDefaultRegion(String local,String preferred,String candidate,long measured,
                                       String incumbent,long incumbentMeasured){
        if(!validExitCountry(local)||!validExitCountry(candidate)||local.equals(candidate))return false;
        if(!validExitCountry(incumbent))return true;
        boolean requested=validExitCountry(preferred)&&candidate.equals(preferred);
        boolean priorRequested=validExitCountry(preferred)&&incumbent.equals(preferred);
        return requested!=priorRequested?requested:measured>incumbentMeasured;
    }
    static boolean eligibleRegionalExit(String requested,String observed,boolean dualFamily,long measured,long now){
        return dualFamily&&validExitCountry(requested)&&requested.equals(observed)&&measured>0&&now>=measured&&
            now-measured<=24L*60*60*1000;
    }
    static boolean verifiedRegionalSwitch(String target,String beforeCountry,String afterCountry,
                                          long beforePhysical,long afterPhysical,long beforeUnderlay,long afterUnderlay,
                                          String before4,String before6,String after4,String after6){
        return validExitCountry(target)&&target.equals(afterCountry)&&validExitCountry(beforeCountry)&&
            beforePhysical!=0&&beforePhysical==afterPhysical&&sameUnderlay(beforeUnderlay,afterUnderlay)&&
            "both_public_addresses_changed".equals(observedAddressReplacement(before4,before6,after4,after6));
    }
    static String observedCountry(String ipv4,String ipv6){
        boolean a=validExitCountry(ipv4),b=validExitCountry(ipv6);
        if(a&&b)return ipv4.equals(ipv6)?ipv4:"";
        return a?ipv4:b?ipv6:"";
    }
    static String countryFamilyEvidence(String ipv4,String ipv6){
        boolean a=validExitCountry(ipv4),b=validExitCountry(ipv6);
        if(a&&b)return ipv4.equals(ipv6)?"IPv4 and IPv6":"conflict";
        return a?"IPv4":b?"IPv6":"";
    }
    static String dualCountryChange(String old4,String old6,String new4,String new6,
                                    String ipOld4,String ipOld6,String ipNew4,String ipNew6){
        if("conflict".equals(countryFamilyEvidence(new4,new6)))return "country_family_conflict";
        if("conflict".equals(countryFamilyEvidence(old4,old6)))return "baseline_country_family_conflict";
        String v4=countryChange(old4,new4,"IPv4","IPv4",ipOld4,ipOld6,ipNew4,ipNew6);
        String v6=countryChange(old6,new6,"IPv6","IPv6",ipOld4,ipOld6,ipNew4,ipNew6);
        if("different_country".equals(v4)&&"different_country".equals(v6))return "different_country";
        if("same_country".equals(v4)||"same_country".equals(v6))return "same_country";
        if("country_changed_without_address_replacement".equals(v4)||"country_changed_without_address_replacement".equals(v6))
            return "country_changed_without_address_replacement";
        if("different_country".equals(v4)||"different_country".equals(v6))return "country_change_partial";
        return "country_unavailable";
    }
    /** A locally declared target can be verified without a direct screen,
     * but this cannot prove public IP replacement or a country change. */
    static boolean importedCountryObserved(String target,String ipv4Country,String ipv6Country,String family,
        boolean controlTunnel,boolean tunnelTraffic,boolean fullRoutes,boolean dnsCovered){
        return controlTunnel&&tunnelTraffic&&fullRoutes&&dnsCovered&&validExitCountry(target)&&
            "IPv4 and IPv6".equals(family)&&target.equals(ipv4Country)&&target.equals(ipv6Country);
    }

    static String locationGoal(String target,String observed,String comparison,String dualStack){
        if("country_family_conflict".equals(comparison))return "country_family_conflict";
        if(!validExitCountry(observed))return "country_unknown";
        if(validExitCountry(target)&&!target.equals(observed))return "wrong_country";
        if("same_country".equals(comparison))return "same_country";
        if(!"different_country".equals(comparison))return "country_change_unverified";
        return "both_public_addresses_changed".equals(dualStack)?"foreign_exit_observed":"address_replacement_unverified";
    }
    static String observedExitTransition(boolean sameRoute,long age,String old4,String old6,String new4,String new6){
        if(!sameRoute||age<=0||age>24L*60*60*1000)return "no_comparable_previous_exit";
        String a4=observedPublicAddress(old4,false),b4=observedPublicAddress(new4,false);
        String a6=observedPublicAddress(old6,true),b6=observedPublicAddress(new6,true);
        boolean valid4=!a4.isEmpty()&&!b4.isEmpty(),valid6=!a6.isEmpty()&&!b6.isEmpty();
        if(!valid4&&!valid6)return "no_comparable_previous_exit";
        boolean changed4=valid4&&!a4.equals(b4),changed6=valid6&&!a6.equals(b6);
        if(!changed4&&!changed6)return "observed_addresses_unchanged";
        if(valid4&&valid6&&changed4!=changed6)return "one_address_family_changed";
        if(!valid4||!valid6)return "single_measured_family_changed";
        return age>=30L*60*1000&&age<=60L*60*1000?
            "both_families_changed_between_30_and_60_minute_observations":"both_families_changed";
    }
    static double ratio(double baseline,double measured){
        return Double.isFinite(baseline)&&Double.isFinite(measured)&&baseline>0&&measured>=0?measured/baseline:0;
    }
    static boolean completeUploadWindow(long bytes,long elapsed,long target,long cap,int samples,long lastAck){
        return completeWindow(bytes,elapsed,target,cap,samples,true)&&lastAck<=elapsed&&
            sampleFitsWindow(lastAck,target)&&target-lastAck<=6_000_000_000L;
    }
    static boolean completeWindow(long bytes,long elapsed,long target,long cap,int completedPayloads,boolean stable){
        return stable&&target>0&&elapsed>=target&&elapsed<=target+6_000_000_000L&&
            bytes>0&&bytes<=cap&&completedPayloads>=1;
    }
}
