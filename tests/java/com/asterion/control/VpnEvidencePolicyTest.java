package com.asterion.control;
public final class VpnEvidencePolicyTest {
    private static int n;
    static void expect(Object expected,Object actual){n++;if(!expected.equals(actual))throw new AssertionError("case "+n);}
    public static void main(String[] args)throws Exception{
        expect(true,VpnEvidencePolicy.freshNativeWire(1L,65000L,65000L));
        expect(false,VpnEvidencePolicy.freshNativeWire(1L,65001L,65000L));
        expect(false,VpnEvidencePolicy.freshNativeWire(0L,0L,65000L));
        expect(false,VpnEvidencePolicy.freshNativeWire(1L,-1L,65000L));
        String windows="w".repeat(43),phone="p".repeat(43);
        String identity=VpnEvidencePolicy.pairingIdentity(windows,phone);
        expect(64,identity.length());
        expect(identity,VpnEvidencePolicy.pairingIdentity(windows,phone));
        expect(false,identity.equals(VpnEvidencePolicy.pairingIdentity("x".repeat(43),phone)));
        expect(false,identity.equals(VpnEvidencePolicy.pairingIdentity(windows,"q".repeat(43))));
        expect(false,identity.equals(VpnEvidencePolicy.pairingIdentity(phone,windows)));
        expect("",VpnEvidencePolicy.pairingIdentity(windows,""));
        expect("",VpnEvidencePolicy.pairingIdentity("",phone));
        expect(true,VpnEvidencePolicy.independentlyConfirmedTor(true,"1.1.1.1","1.1.1.1"));
        expect(false,VpnEvidencePolicy.independentlyConfirmedTor(false,"1.1.1.1","1.1.1.1"));
        expect(false,VpnEvidencePolicy.independentlyConfirmedTor(true,"1.1.1.1","8.8.8.8"));
        expect(false,VpnEvidencePolicy.independentlyConfirmedTor(true,"192.168.1.1","192.168.1.1"));
        expect(true,VpnEvidencePolicy.independentlyConfirmedTor(true,"2606:4700:4700::1111","2606:4700:4700:0:0:0:0:1111"));
        String origin="http://192.168.1.42:8911";
        expect(true,VpnEvidencePolicy.retainsPairedLan(origin,origin,identity,identity,true));
        expect(false,VpnEvidencePolicy.retainsPairedLan(origin,origin,identity,identity,false));
        expect(false,VpnEvidencePolicy.retainsPairedLan(origin,"http://192.168.1.43:8911",identity,identity,true));
        expect(false,VpnEvidencePolicy.retainsPairedLan(origin,origin,identity,VpnEvidencePolicy.pairingIdentity(windows,"q".repeat(43)),true));
        expect(false,VpnEvidencePolicy.retainsPairedLan(origin,origin,"","",true));
        expect("wifi-2",VpnEvidencePolicy.selectInitialLan("cellular",java.util.List.of("wifi-2")));
        expect("ethernet",VpnEvidencePolicy.selectInitialLan("ethernet",java.util.List.of("wifi-2","ethernet")));
        expect(true,VpnEvidencePolicy.selectInitialLan("cellular",java.util.List.of("wifi-2","ethernet"))==null);
        expect(true,VpnEvidencePolicy.selectInitialLan("cellular",java.util.List.of())==null);
        expect("wifi-2",VpnEvidencePolicy.uniqueReplacementLan(java.util.List.of("wifi-2")));
        expect(true,VpnEvidencePolicy.uniqueReplacementLan(java.util.List.of())==null);
        expect(true,VpnEvidencePolicy.uniqueReplacementLan(java.util.List.of("wifi-2","ethernet"))==null);
        expect(true,VpnEvidencePolicy.uniqueReplacementLan(null)==null);
        expect(true,VpnEvidencePolicy.sameRenewalEpoch(4,4,true,false));
        expect(false,VpnEvidencePolicy.sameRenewalEpoch(4,5,true,false));
        expect(false,VpnEvidencePolicy.sameRenewalEpoch(4,4,false,false));
        expect(false,VpnEvidencePolicy.sameRenewalEpoch(4,4,true,true));
        expect(false,VpnEvidencePolicy.sameRenewalEpoch(-1,-1,true,false));
        expect(true,VpnEvidencePolicy.mayCommitEnrollment("attempt","attempt",false,false,false));
        expect(false,VpnEvidencePolicy.mayCommitEnrollment("old","new",false,false,false));
        expect(false,VpnEvidencePolicy.mayCommitEnrollment(null,"attempt",false,false,false));
        expect(false,VpnEvidencePolicy.mayCommitEnrollment("","",false,false,false));
        expect(false,VpnEvidencePolicy.mayCommitEnrollment("attempt","attempt",true,false,false));
        expect(false,VpnEvidencePolicy.mayCommitEnrollment("attempt","attempt",false,true,false));
        expect(false,VpnEvidencePolicy.mayCommitEnrollment("attempt","attempt",false,false,true));
        for(int i=0;i<32;i++)expect(i==31,VpnEvidencePolicy.fullRoute(
            (i&1)!=0,(i&2)!=0,(i&4)!=0,(i&8)!=0,(i&16)!=0?2:0));
        for(int i=0;i<8;i++)expect(i==7,VpnEvidencePolicy.freshReturnReceipt((i&1)!=0,(i&2)!=0,"native_wss",(i&4)!=0));
        expect(false,VpnEvidencePolicy.freshReturnReceipt(true,true,"unknown",true));
        expect(true,VpnEvidencePolicy.freshReturnReceipt(true,true,"private_lan",true));
        for(String mode:java.util.List.of("wifi","ethernet","cellular","vpn")){
            for(int mask=0;mask<64;mask++)expect(mask==63,VpnEvidencePolicy.nativeReturnReceipt(
                200,(mask&1)!=0,(mask&2)!=0,(mask&4)!=0,"native_wss",mode,mode,"self_hosted_"+mode,
                (mask&8)!=0,(mask&16)!=0,(mask&32)!=0));
        }
        expect(false,VpnEvidencePolicy.nativeReturnReceipt(401,true,true,true,"native_wss","vpn","vpn","self_hosted_vpn",true,true,true));
        expect(false,VpnEvidencePolicy.nativeReturnReceipt(200,true,true,true,"private_lan","vpn","vpn","self_hosted_vpn",true,true,true));
        expect(false,VpnEvidencePolicy.nativeReturnReceipt(200,true,true,true,"native_wss","vpn","cellular","self_hosted_cellular",true,true,true));
        expect(false,VpnEvidencePolicy.nativeReturnReceipt(200,true,true,true,"native_wss","vpn","vpn","self_hosted_wifi",true,true,true));
        expect(false,VpnEvidencePolicy.nativeReturnReceipt(200,true,true,true,"native_wss","unknown","unknown","self_hosted_unknown",true,true,true));
        byte[] host=java.net.InetAddress.getByName("192.168.1.42").getAddress();
        VpnRouteScope.Prefix network=new VpnRouteScope.Prefix(java.net.InetAddress.getByName("192.168.1.0").getAddress(),24);
        java.util.List<VpnRouteScope.Prefix> split=VpnRouteScope.minusHost(network,host);
        expect(true,VpnEvidencePolicy.excludesPairedHost(split,host,false));
        expect(false,VpnEvidencePolicy.excludesPairedHost(split,host,true));
        expect(false,VpnEvidencePolicy.excludesPairedHost(java.util.List.of(network),host,false));
        expect(false,VpnEvidencePolicy.excludesPairedHost(java.util.List.of(),host,false));
        expect(true,VpnEvidencePolicy.validExitCountry("JP"));
        expect(false,VpnEvidencePolicy.validExitCountry("XX"));
        expect(false,VpnEvidencePolicy.validExitCountry("ZZ"));
        expect(false,VpnEvidencePolicy.validExitCountry("jp"));
        expect(false,VpnEvidencePolicy.validExitCountry("JP\n"));
        expect("1.1.1.1",VpnEvidencePolicy.observedPublicAddress("1.1.1.1",false));
        for(String invalid:java.util.List.of("010.0.0.1","127.0.0.1","100.64.1.2","192.0.2.1",
            "198.18.0.1","203.0.113.1","8.8.8.256","8.8.8.8\n","::ffff:8.8.8.8"))
            expect("",VpnEvidencePolicy.observedPublicAddress(invalid,false));
        for(String invalid:java.util.List.of("::1","fc00::1","2001:db8::1","3fff::1","2002::1","fe80::1%12"))
            expect("",VpnEvidencePolicy.observedPublicAddress(invalid,true));
        expect("2606:4700:4700:0:0:0:0:1111",VpnEvidencePolicy.observedPublicAddress("2606:4700:4700::1111",true));
        expect("JP",VpnEvidencePolicy.traceObservation("ip=1.1.1.1\nloc=JP\n")[1]);
        expect("",VpnEvidencePolicy.traceObservation("ip=1.1.1.1\nloc=JP\nloc=US\n")[1]);
        expect("",VpnEvidencePolicy.traceObservation("ip=192.168.0.1\nloc=JP\n")[1]);
        // Numeric public IP and geography are independent observations.
        expect("1.1.1.1",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\nloc=T1\n")[0]);
        expect("",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\nloc=T1\n")[1]);
        expect("1.1.1.1",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\nloc=XX\n")[0]);
        expect("1.1.1.1",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\n")[0]);
        expect("",VpnEvidencePolicy.traceObservation("ip=1.1.1.1\nloc=T1\n")[0]);
        expect("",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\nip=8.8.8.8\nloc=JP\n")[0]);
        expect("",VpnEvidencePolicy.traceAddressObservation("ip=127.0.0.1\nloc=T1\n")[0]);
        expect("1.1.1.1",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\nloc=JP\nloc=US\n")[0]);
        expect("",VpnEvidencePolicy.traceAddressObservation("ip=1.1.1.1\nloc=JP\nloc=US\n")[1]);
        expect(true,VpnEvidencePolicy.independentlyReplacedTor("1.1.1.1",true,"8.8.8.8","8.8.4.4"));
        expect(false,VpnEvidencePolicy.independentlyReplacedTor("1.1.1.1",true,"8.8.8.8",""));
        expect(false,VpnEvidencePolicy.independentlyReplacedTor("1.1.1.1",true,"8.8.8.8","1.1.1.1"));
        expect(false,VpnEvidencePolicy.independentlyReplacedTor("1.1.1.1",true,"8.8.8.8","2606:4700:4700::1111"));
        expect(false,VpnEvidencePolicy.independentlyReplacedTor("1.1.1.1",false,"8.8.8.8","8.8.4.4"));
        expect(false,VpnEvidencePolicy.independentlyReplacedTor("1.1.1.1",true,"127.0.0.1","8.8.4.4"));
        expect(false,VpnEvidencePolicy.independentlyReplacedTor("2606:4700:4700::1111",true,"8.8.8.8","2606:4700:4700:0:0:0:0:1111"));

        expect(false,VpnEvidencePolicy.sameExitProfile("",""));
        expect(false,VpnEvidencePolicy.sameExitProfile("observed","changed"));
        expect(true,VpnEvidencePolicy.sameExitProfile("observed","observed"));
        expect(true,VpnEvidencePolicy.sameUnderlay(0,0));
        expect(false,VpnEvidencePolicy.sameUnderlay(0,1));
        expect(false,VpnEvidencePolicy.sameUnderlay(0,2)); // A -> B -> A cannot reuse A's original receipt
        expect(false,VpnEvidencePolicy.sameUnderlay(-1,-1));
        for(int mask=0;mask<16;mask++)
            expect(mask==13,VpnEvidencePolicy.currentCoexistenceProof((mask&1)!=0,(mask&2)!=0,4,4,
                (mask&4)!=0,(mask&8)!=0,10,240000));
        expect(false,VpnEvidencePolicy.currentCoexistenceProof(true,false,4,5,true,true,10,240000));
        expect(false,VpnEvidencePolicy.currentCoexistenceProof(true,false,4,4,true,true,240000,240000));
        expect(false,VpnEvidencePolicy.currentCoexistenceProof(true,false,4,4,true,true,-1,240000));
        expect(true,VpnEvidencePolicy.comparable("wifi","wifi",100,1000));
        expect(false,VpnEvidencePolicy.comparable("wifi","cellular",100,1000));
        expect(false,VpnEvidencePolicy.comparable("unknown","unknown",100,1000));
        expect(false,VpnEvidencePolicy.comparable("wifi","wifi",1000,1000));
        expect(false,VpnEvidencePolicy.comparable("wifi","wifi",-1,1000));
        expect(true,VpnEvidencePolicy.stableEgress("","2001:db8::1","","2001:db8::1"));
        expect(true,VpnEvidencePolicy.stableEgress("192.0.2.1","","192.0.2.1",""));
        expect(false,VpnEvidencePolicy.stableEgress("","","",""));
        expect(false,VpnEvidencePolicy.stableEgress("192.0.2.1","2001:db8::1","192.0.2.1",""));
        expect(false,VpnEvidencePolicy.stableEgress("192.0.2.1","","192.0.2.1","2001:db8::1"));
        expect(false,VpnEvidencePolicy.stableEgress("192.0.2.1","2001:db8::1","192.0.2.1","2001:db8::2"));
        for(int i=0;i<8;i++)expect(i==7,VpnEvidencePolicy.exitReplaced((i&1)!=0,(i&2)!=0,(i&4)!=0,"1.2.3.4","5.6.7.8"));
        expect(false,VpnEvidencePolicy.exitReplaced(true,true,true,"1.2.3.4","1.2.3.4"));
        expect(false,VpnEvidencePolicy.exitReplaced(true,true,true,"","5.6.7.8"));
        expect(false,VpnEvidencePolicy.exitReplaced(true,true,true,"192.168.10.3","1.1.1.1"));
        expect(false,VpnEvidencePolicy.exitReplaced(true,true,true,"2606:4700:4700::1111","1.1.1.1"));
        expect(false,VpnEvidencePolicy.exitReplaced(true,true,true,"2606:4700:4700::1111","2606:4700:4700:0:0:0:0:1111"));
        expect("unchanged_ipv6_possible_leak",VpnEvidencePolicy.ipv6Assessment(true,true,true,"2606:4700:4700::1111","2606:4700:4700:0:0:0:0:1111"));
        expect("ipv6_address_changed",VpnEvidencePolicy.ipv6Assessment(true,true,true,"2606:4700:4700::1111","2606:4700:4700::1001"));
        expect("inconclusive_ipv6_unavailable",VpnEvidencePolicy.ipv6Assessment(true,true,true,"2001:db8::1",""));
        expect("inconclusive",VpnEvidencePolicy.ipv6Assessment(true,false,true,"2001:db8::1","2001:db8::2"));
        expect(true,VpnEvidencePolicy.sameBaseline(4,4,8,8,3,100));
        expect(false,VpnEvidencePolicy.sameBaseline(4,5,8,8,3,100));
        expect(false,VpnEvidencePolicy.sameBaseline(4,4,8,7,3,100));
        expect(false,VpnEvidencePolicy.sameBaseline(0,0,8,8,3,100));
        expect(false,VpnEvidencePolicy.sameBaseline(4,4,-1,-1,3,100));
        expect(false,VpnEvidencePolicy.sameBaseline(4,4,8,8,-2,100));
        expect(false,VpnEvidencePolicy.sameBaseline(4,4,8,8,100,100));
        String old6="2606:4700:4700::1111",new6="2606:4700:4700::1001";
        expect("both_families_changed_between_30_and_60_minute_observations",
            VpnEvidencePolicy.observedExitTransition(true,1800000,"1.1.1.1",old6,"8.8.8.8",new6));
        expect("both_families_changed",
            VpnEvidencePolicy.observedExitTransition(true,1800001/2,"1.1.1.1",old6,"8.8.8.8",new6));
        expect("one_address_family_changed",
            VpnEvidencePolicy.observedExitTransition(true,2400000,"1.1.1.1",old6,"8.8.8.8",old6));
        expect("single_measured_family_changed",
            VpnEvidencePolicy.observedExitTransition(true,2400000,"1.1.1.1","","8.8.8.8",new6));
        expect("no_comparable_previous_exit",
            VpnEvidencePolicy.observedExitTransition(false,2400000,"1.1.1.1",old6,"8.8.8.8",new6));
        expect("both_public_addresses_changed",VpnEvidencePolicy.dualStackAssessment(
            true,true,true,"1.1.1.1",old6,"8.8.8.8",new6));
        expect("unchanged_public_address_detected",VpnEvidencePolicy.dualStackAssessment(
            true,true,true,"1.1.1.1",old6,"8.8.8.8",old6));
        expect("unchanged_public_address_detected",VpnEvidencePolicy.dualStackAssessment(
            true,true,true,"1.1.1.1",old6,"1.1.1.1",""));
        expect("one_or_more_families_unobserved",VpnEvidencePolicy.dualStackAssessment(
            true,true,true,"1.1.1.1",old6,"8.8.8.8",""));
        expect("inconclusive",VpnEvidencePolicy.dualStackAssessment(
            true,true,false,"1.1.1.1",old6,"8.8.8.8",new6));
        expect(true,VpnEvidencePolicy.sampleFitsWindow(29_999_999_999L,30_000_000_000L));
        expect(false,VpnEvidencePolicy.sampleFitsWindow(30_000_000_000L,30_000_000_000L));
        expect(false,VpnEvidencePolicy.sampleFitsWindow(30_000_000_001L,30_000_000_000L));
        expect(0.75,VpnEvidencePolicy.ratio(100,75));
        expect(0.0,VpnEvidencePolicy.ratio(0,75));
        expect(0.0,VpnEvidencePolicy.ratio(Double.NaN,75));
        if(!VpnEvidencePolicy.completeWindow(8000000,30_000_000_000L,30_000_000_000L,512L<<20,1,true))throw new AssertionError("complete sustained window");
        if(VpnEvidencePolicy.completeWindow(512L<<20,10_000_000_000L,30_000_000_000L,512L<<20,10,true))throw new AssertionError("cap is not duration");
        if(VpnEvidencePolicy.completeWindow(8000000,30_000_000_000L,30_000_000_000L,512L<<20,1,false))throw new AssertionError("unstable route");
        if(VpnEvidencePolicy.completeWindow(8000000,40_000_000_000L,30_000_000_000L,512L<<20,1,true))throw new AssertionError("overshot window");
        expect(true,VpnEvidencePolicy.completeUploadWindow(8L<<20,31_000_000_000L,30_000_000_000L,512L<<20,2,29_000_000_000L));
        expect(false,VpnEvidencePolicy.completeUploadWindow(8L<<20,31_000_000_000L,30_000_000_000L,512L<<20,2,20_000_000_000L));
        expect(false,VpnEvidencePolicy.completeUploadWindow(8L<<20,31_000_000_000L,30_000_000_000L,512L<<20,2,30_000_000_000L));
        expect(false,VpnEvidencePolicy.completeUploadWindow(512L<<20,19_000_000_000L,30_000_000_000L,512L<<20,128,18_000_000_000L));
        expect("different_country",VpnEvidencePolicy.countryChange("FR","JP","IPv4","IPv4",
            "1.1.1.1","","8.8.8.8",""));
        expect("same_country",VpnEvidencePolicy.countryChange("FR","FR","IPv4","IPv4",
            "1.1.1.1","","8.8.8.8",""));
        expect("country_address_family_mismatch",VpnEvidencePolicy.countryChange("FR","JP","IPv4","IPv6",
            "1.1.1.1","","8.8.8.8","2606:4700:4700::1111"));
        expect("country_changed_without_address_replacement",VpnEvidencePolicy.countryChange("FR","JP","IPv4","IPv4",
            "1.1.1.1","","1.1.1.1",""));
        expect("country_unavailable",VpnEvidencePolicy.countryChange("","JP","IPv4","IPv4",
            "1.1.1.1","","8.8.8.8",""));
        expect(true,VpnEvidencePolicy.importedCountryObserved("JP","JP","JP","IPv4 and IPv6",true,true,true,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","JP","NL","conflict",true,true,true,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","JP","","IPv4",true,true,true,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","NL","NL","IPv4 and IPv6",true,true,true,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","JP","JP","IPv4 and IPv6",false,true,true,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","JP","JP","IPv4 and IPv6",true,false,true,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","JP","JP","IPv4 and IPv6",true,true,false,true));
        expect(false,VpnEvidencePolicy.importedCountryObserved("JP","JP","JP","IPv4 and IPv6",true,true,true,false));
        expect("foreign_exit_observed",VpnEvidencePolicy.locationGoal("JP","JP","different_country","both_public_addresses_changed"));
        expect("foreign_exit_observed",VpnEvidencePolicy.locationGoal("","JP","different_country","both_public_addresses_changed"));
        expect("wrong_country",VpnEvidencePolicy.locationGoal("JP","NL","different_country","both_public_addresses_changed"));
        expect("same_country",VpnEvidencePolicy.locationGoal("","FR","same_country","both_public_addresses_changed"));
        expect("country_unknown",VpnEvidencePolicy.locationGoal("","XX","country_unavailable","both_public_addresses_changed"));
        expect("country_unknown",VpnEvidencePolicy.locationGoal("JP","","country_unavailable","both_public_addresses_changed"));
        expect("address_replacement_unverified",VpnEvidencePolicy.locationGoal("JP","JP","different_country","one_or_more_families_unobserved"));
        expect("country_change_unverified",VpnEvidencePolicy.locationGoal("JP","JP","country_address_family_mismatch","both_public_addresses_changed"));
        expect("JP",VpnEvidencePolicy.observedCountry("JP","JP"));
        expect("",VpnEvidencePolicy.observedCountry("JP","NL"));
        expect("conflict",VpnEvidencePolicy.countryFamilyEvidence("JP","NL"));
        expect("IPv6",VpnEvidencePolicy.countryFamilyEvidence("","JP"));
        expect("different_country",VpnEvidencePolicy.dualCountryChange("FR","FR","JP","JP",
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect("country_family_conflict",VpnEvidencePolicy.dualCountryChange("FR","FR","JP","NL",
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect("country_change_partial",VpnEvidencePolicy.dualCountryChange("FR","","JP","JP",
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect("country_family_conflict",VpnEvidencePolicy.locationGoal("JP","","country_family_conflict","both_public_addresses_changed"));
        expect(18L,VpnEvidencePolicy.uniquePhysicalNetwork(1,new long[]{18,19},new int[]{1,2},new boolean[]{true,true}));
        expect(0L,VpnEvidencePolicy.uniquePhysicalNetwork(1,new long[]{18,19},new int[]{1,1},new boolean[]{true,false}));
        expect(0L,VpnEvidencePolicy.uniquePhysicalNetwork(0,new long[]{18,19},new int[]{1,2},new boolean[]{true,true}));
        expect(0L,VpnEvidencePolicy.uniquePhysicalNetwork(3,new long[]{18,19},new int[]{1,2},new boolean[]{true,true}));
        expect(0L,VpnEvidencePolicy.uniquePhysicalNetwork(1,new long[]{18,19},new int[]{1,2},new boolean[]{false,true}));
        expect(19L,VpnEvidencePolicy.uniquePhysicalNetwork(0,new long[]{19},new int[]{2},new boolean[]{true}));
        expect(true,VpnEvidencePolicy.eligibleRegionalExit("JP","JP",true,1000,2000));
        expect(false,VpnEvidencePolicy.eligibleRegionalExit("JP","FR",true,1000,2000));
        expect(false,VpnEvidencePolicy.eligibleRegionalExit("JP","JP",false,1000,2000));
        expect(false,VpnEvidencePolicy.eligibleRegionalExit("XX","XX",true,1000,2000));
        expect(false,VpnEvidencePolicy.eligibleRegionalExit("JP","JP",true,2000,1999));
        expect(false,VpnEvidencePolicy.eligibleRegionalExit("JP","JP",true,1000,86_401_001));
        expect(true,VpnEvidencePolicy.verifiedRegionalSwitch("JP","FR","JP",18,18,4,4,
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect(false,VpnEvidencePolicy.verifiedRegionalSwitch("JP","FR","NL",18,18,4,4,
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect(false,VpnEvidencePolicy.verifiedRegionalSwitch("JP","FR","JP",18,19,4,4,
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect(false,VpnEvidencePolicy.verifiedRegionalSwitch("JP","FR","JP",18,18,4,5,
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2001:4860:4860::8888"));
        expect(false,VpnEvidencePolicy.verifiedRegionalSwitch("JP","FR","JP",18,18,4,4,
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8","2606:4700:4700::1111"));
        expect(false,VpnEvidencePolicy.verifiedRegionalSwitch("JP","FR","JP",18,18,4,4,
            "1.1.1.1","2606:4700:4700::1111","8.8.8.8",""));
        expect(false,VpnEvidencePolicy.betterDefaultRegion("FR","JP","FR",2000,"",0));
        expect(false,VpnEvidencePolicy.betterDefaultRegion("","JP","JP",2000,"",0));
        expect(true,VpnEvidencePolicy.betterDefaultRegion("FR","JP","JP",1000,"NL",2000));
        expect(false,VpnEvidencePolicy.betterDefaultRegion("FR","JP","NL",3000,"JP",2000));
        expect(true,VpnEvidencePolicy.betterDefaultRegion("FR","","NL",3000,"JP",2000));
        System.out.println("VpnEvidencePolicy: "+n+" assertions passed");
    }
}
