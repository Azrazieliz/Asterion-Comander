"""Run Control's real Connect and Android result callbacks on inert OS/transport borders."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1]
ANDROID = ROOT / "android/app/src"
JAVA = ANDROID / "main/java/com/asterion/control"
SOURCE = (JAVA / "MainActivity.java").read_text(encoding="utf-8")


def section(start, end):
    first = SOURCE.index(start)
    return SOURCE[first:SOURCE.index(end, first)]


def run_host(folder, name, source, extras=()):
    java = shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("Set CONTROL_JSON_JAR and provide a JDK")
    src = folder / (name + ".java")
    src.write_text(source, encoding="utf-8")
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(folder), str(src),
                    *map(str, extras)], check=True, timeout=30)
    subprocess.run([java, "-cp", str(folder) + os.pathsep + jar, name], check=True, timeout=15)


def test_one_shot_vpn_consent_uses_the_resumed_owner(tmp_path):
    # Android can return the system result while MainActivity is still paused.
    request = section("  private void requestVpnConsentAndConnect(){", "  private void connectPreservedVpn(){")
    state = section("  private boolean pendingVpnKeepLan", "  private final Handler handler")
    save = section('    out.putBoolean("pending_vpn_keep_lan",', "    if(pendingFolderBundle!=null)")
    restore = section('      pendingVpnKeepLan=b.getBoolean(', '      String pending=b.getString("pending_folder_bundle")')
    result = section("    if(request==VPN_REQUEST){", "  private void registerPhone(){")
    clear = section("  private void clearPendingExitCheck(){", "  private void showProtectedSwitchSetup(){")
    resume = section("    visibleActivity = new java.lang.ref.WeakReference<>(this);",
                     "    // Restore approved local reminder deadlines")
    run_host(tmp_path, "Consent", """
import java.util.*;
final class Consent {
    static final int RESULT_OK=1, VPN_REQUEST=119;
    static final class Intent {}
    static final class Bundle {
        final Map<String,Object> m=new HashMap<>();
        boolean getBoolean(String key){return getBoolean(key,false);}
        boolean getBoolean(String key,boolean fallback){return (boolean)m.getOrDefault(key,fallback);}
        String getString(String key,String fallback){return (String)m.getOrDefault(key,fallback);}
        long getLong(String key,long fallback){return (long)m.getOrDefault(key,fallback);}
        void putString(String key,String value){m.put(key,value);}
        void putBoolean(String key,boolean value){m.put(key,value);}
        void putLong(String key,long value){m.put(key,value);}
    }
    static final class ControlPrivateVpn {
        static Intent consentIntent(Consent owner){return owner.authorized?null:new Intent();}
    }
    static java.lang.ref.WeakReference<Consent> visibleActivity=new java.lang.ref.WeakReference<>(null);
    static Consent foregroundActivity(){return visibleActivity.get();}
    boolean destroyed,remoteHostResumed,authorized;
    int starts,connections;
    void startActivityForResult(Intent i,int code){check(code==VPN_REQUEST,"request code");starts++;}
    void toast(String message){}
    void showVpnDetails(){}
    static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    void connectPreservedVpn(){
        check(foregroundActivity()==this&&remoteHostResumed&&!destroyed,"VPN launched before foreground");
        check(authorized,"VPN launched without Android's approval");
        check("original".equals(pendingExitProfile)&&pendingDirectExitEpoch==19,"lost target");
        connections++;clearPendingExitCheck();
    }
""" + state + clear + request + """
    void begin(){
        pendingExitProfile="original";pendingDirectExitEpoch=19;requestVpnConsentAndConnect();
    }
    Bundle save(){Bundle out=new Bundle();
""" + save + """
        return out;
    }
    void restore(Bundle b){
""" + restore + """
    }
    void resume(){remoteHostResumed=true;
""" + resume + """
    }
    void pause(){remoteHostResumed=false;visibleActivity.clear();}
    void deliver(boolean granted){int request=VPN_REQUEST,code=granted?RESULT_OK:0;authorized=granted;
""" + result + """
    public static void main(String[] args){
        Consent first=new Consent();first.resume();first.begin();first.pause();
        first.deliver(true);check(first.connections==0,"early consent");
        first.resume();first.deliver(true);first.pause();first.resume();
        check(first.starts==1&&first.connections==1,"consent replay");
        Consent immediate=new Consent();immediate.resume();immediate.begin();immediate.deliver(true);
        check(immediate.connections==1,"foreground consent not consumed");
        Consent existing=new Consent();existing.authorized=true;existing.resume();existing.begin();
        check(existing.starts==0&&existing.connections==1,"existing Android grant");
        Consent refused=new Consent();refused.resume();refused.begin();refused.pause();
        refused.deliver(false);refused.resume();refused.deliver(true);
        check(refused.connections==0&&refused.pendingExitProfile.isEmpty(),"decline replay");
        Consent original=new Consent();original.resume();original.begin();original.pause();
        Bundle saved=original.save();original.destroyed=true;
        Consent replacement=new Consent();replacement.restore(saved);original.deliver(true);
        replacement.deliver(true);replacement.resume();
        check(original.connections==0&&replacement.connections==1&&replacement.starts==0,"rotation");
        Consent lost=new Consent();lost.resume();lost.begin();new Consent().resume();
        lost.deliver(true);lost.resume();check(lost.connections==0,"owner replacement");
        Consent stale=new Consent();stale.resume();stale.deliver(true);
        check(stale.connections==0,"unrequested Android result");
    }
}
""")


def test_default_connect_is_file_free_and_optional_import_is_separate():
    pane = section("  private void showVpnDetails(){", "  private void applyExitSummary(")
    assert '"Provider files"' not in pane
    assert "VpnProviderDocument.picker()" not in pane and "showAdvancedVpnFiles" not in pane
    assert SOURCE.count("showAdvancedVpnFiles();")==1
    assert 'settingRow(advanced,"folder","Optional VPN profile import"' in SOURCE
    importer=section("  private void showAdvancedVpnFiles(){","  private void showVpnUploadObserverConfig(){")
    assert "VpnProviderDocument.picker(),VPN_PROVIDER_DOCUMENT_REQUEST" in importer
    assert "ControlPrivateVpn.importProviderDocument(this,text,country)" in importer
    assert "requestVpnConsentAndConnect" not in importer and "connectPreservedVpn" not in importer
    assert "ControlFreeVpnProvisioner.enroll" not in SOURCE
    assert 'button(privacy,"Connect"' in pane
    assert "else if(regionalAvailable)" not in pane
    assert "configuredCountry(" not in pane and "reserveManagedDefault(" not in pane


def test_file_free_connection_flow(tmp_path):
    setup = section("  private void beginDefaultRegionalExit(){", "  private void clearPendingExitCheck(){")
    # Execute real orchestration. The four named borders below supply only
    # Android UI events, transport receipts, route state, and exit observations.
    run_host(tmp_path, "MainActivity", """
import java.util.*;
import java.util.concurrent.*;
import org.json.JSONObject;
final class MainActivity {
    static MainActivity owner;
    static MainActivity foregroundActivity(){return owner;}
    static int gets,probes,posts,reservations,accepts,starts,refreshes,consents,settings;
    static boolean ready,saved,usableSaved,configured,active,changing,dual,baseline,dropAfterProbe,wrongOffer;
    static String pairing,offer,report;
    static long now;
    boolean destroyed,remoteHostResumed=true,pendingProviderWithoutBaseline,pendingVpnKeepLan,pendingVpnApproved;
    long pendingDirectExitEpoch;
    String pendingExitProfile="",pendingExitCountry="",pendingDirectCountry="";
    static class DesignSystem {static final int TEXT=1,MUTED=2,WARNING=3;}
    static class TextView{void setText(String s){report=s;}}
    static class Intent {Intent(MainActivity o,Class<?> k){check(k==AgentService.class,"unrelated service");}}
    static class AgentService {static boolean running;}
    static class PhoneDirectMcp {static void networkChanged(){refreshes++;}}
    static class OwnerWorkspace{
        final OwnerWorkspace dialog=this,body=this;
        boolean showing;
        Runnable cancel;
        java.util.function.Consumer<OwnerWorkspace> onDismiss;
        OwnerWorkspace(MainActivity o,String title){report=title;}
        void setOnDismissListener(java.util.function.Consumer<OwnerWorkspace> r){onDismiss=r;}
        void dismiss(){if(!showing)return;showing=false;if(onDismiss!=null)onDismiss.accept(this);}
        void show(){showing=true;}
        boolean isShowing(){return showing;}
        TextView text(String t,int size,int color,boolean bold){report=t;return new TextView();}
        void add(OwnerWorkspace p,TextView t){}
        void bottomAction(String s,Runnable run){if(s.equals("Cancel"))cancel=run;}
        void row(String icon,String s,String sub,Runnable a){}
    }
    static class android {static class os {static class SystemClock {static long elapsedRealtime(){return now;}}}}
    static class ControlPrivateVpn {
        record DefaultRegionalConnection(String profile,String country){}
        static JSONObject status(MainActivity c){return new JSONObject().put("transition_in_progress",changing).put("active",active);}
        static boolean hasSavedRegionalDefault(MainActivity c){return saved;}
        static boolean regionalDefaultAvailable(MainActivity c){return saved||ready;}
        static String regionalPairing(MainActivity c){return pairing;}
        static DefaultRegionalConnection importedProviderConnection(MainActivity c){return null;}
        static DefaultRegionalConnection prepareRegionalDefault(MainActivity c,String direct){
            return usableSaved?new DefaultRegionalConnection("saved","DE"):null;
        }
        static ManagedRegionalProvisioner.Pending reserveManagedDefault(MainActivity c,String paired){
            check(!paired.isEmpty()&&paired.equals(pairing)&&ready,"unauthorized reservation");reservations++;
            return new ManagedRegionalProvisioner.Pending(paired);
        }
        static void forgetEndedRegionalAttempt(MainActivity c,ManagedRegionalProvisioner.Pending p){}
        static DefaultRegionalConnection acceptManagedDefault(MainActivity c,ManagedRegionalProvisioner.Pending p,
                ManagedRegionalProvisioner.Lease lease,String direct,long epoch){
            check(ready&&baseline&&pairing.equals(p.pairing())&&epoch==17,"stale approval");
            accepts++;return new DefaultRegionalConnection("leased",lease.country());
        }
    }
    static class ManagedRegionalProvisioner {
        record Pending(String pairing){}
        record Lease(String country){}
        static class Rejected extends Exception {Rejected(String m){super(m);}}
        static class EnrollmentEnded extends Exception {}
        static boolean available(){return ready;}
        static String configuredCountry(MainActivity c,String paired)throws Exception{
            check(ready&&paired.equals(pairing),"unauthorized GET");gets++;
            if(!configured)throw new Rejected("No VPN location available");
            return offer;
        }
        static Lease request(MainActivity c,Pending a,String country)throws Exception{
            check(ready&&a.pairing().equals(pairing)&&!offer.equals(country),"unauthorized POST");posts++;
            return new Lease(wrongOffer?"JP":offer);
        }
    }
    static class ControlVpnVerification {
        static JSONObject observeExit(MainActivity c){
            probes++;if(dropAfterProbe)ready=false;
            return new JSONObject().put("exit_comparison","normal_baseline").put("direct_evidence_epoch",17)
                .put("observed_country_code","FR").put("country_observed_address_family",dual?"IPv4 and IPv6":"IPv4");
        }
        static boolean sameDirectCountryBaseline(MainActivity c,String country,long epoch){
            return baseline&&country.equals("FR")&&epoch==17;
        }
    }
    final ArrayDeque<Runnable> jobs=new ArrayDeque<>(),ui=new ArrayDeque<>(),timers=new ArrayDeque<>();
    final MainActivity handler=this;
    final Executor vpnObservationIo=jobs::add;
    void postDelayed(Runnable task,long ms){check(ms>=250,"busy loop");timers.add(task);}
    void removeCallbacks(Runnable task){timers.remove(task);}
    void runOnUiThread(Runnable task){ui.add(task);}
    MainActivity getApplicationContext(){return this;}
    boolean activeVpnRoute(){return active;}
    JSONObject vpnDisplaySnapshot(){return ControlPrivateVpn.status(this);}
    void startForegroundService(Intent i){starts++;}
    void showVpnDetails(){report="VPN settings";}
    void show(int i){check(i==3,"wrong destination");settings++;}
    void toast(String msg){report=msg;}
    void clearPendingExitCheck(){pendingExitProfile="";}
    void confirmImportedProviderWithoutBaseline(ControlPrivateVpn.DefaultRegionalConnection connection){
        throw new AssertionError("Unexpected provider prompt");
    }
    void requestVpnConsentAndConnect(){consents++;}
    void drain(){
        for(int i=0;i<30;i++){
            if(!jobs.isEmpty())jobs.remove().run();
            else if(!ui.isEmpty())ui.remove().run();
            else return;
        }
        throw new AssertionError("unbounded replay");
    }
    void tick(){if(!timers.isEmpty())timers.remove().run();drain();}
    static void check(boolean pass,String why){if(!pass)throw new AssertionError(why);}
    static MainActivity fresh(){
        owner=new MainActivity();gets=probes=posts=reservations=accepts=starts=refreshes=consents=settings=0;
        ready=saved=usableSaved=active=changing=dropAfterProbe=wrongOffer=false;
        configured=dual=baseline=AgentService.running=true;pairing="pair-a";offer="DE";report="";now=5000;
        return owner;
    }
""" + setup + """
    public static void main(String[] args){
        MainActivity screen=fresh();screen.beginDefaultRegionalExit();screen.drain();
        check(gets+probes+reservations+consents==0&&refreshes==1&&screen.timers.size()==1,"offline");
        screen.beginDefaultRegionalExit();check(screen.timers.size()==1,"duplicate Connect");
        ready=true;screen.tick();screen.tick();
        check(gets==1&&probes==1&&posts==1&&reservations==1&&accepts==1&&consents==1,"reconnection");
        check(screen.pendingExitProfile.equals("leased")&&screen.pendingDirectExitEpoch==17,"binding");
        screen=fresh();pairing="";screen.beginDefaultRegionalExit();screen.drain();
        check(gets+probes+starts+refreshes+posts+consents==0&&screen.timers.isEmpty(),"missing authorization");
        screen=fresh();AgentService.running=false;screen.beginDefaultRegionalExit();
        check(starts==1&&refreshes==0,"authorized service start");screen.vpnSetup.page.cancel.run();
        ready=true;screen.tick();check(gets+posts+consents==0&&screen.timers.isEmpty(),"cancelled reconnect");
        screen=fresh();screen.beginDefaultRegionalExit();pairing="changed";ready=true;screen.tick();
        check(gets+probes+posts+consents==0&&screen.timers.isEmpty(),"changed pairing");
        screen=fresh();screen.beginDefaultRegionalExit();now+=120000;screen.tick();
        check(screen.timers.isEmpty()&&gets+posts+consents==0,"offline retry bounded");
        screen=fresh();ready=true;configured=false;screen.beginDefaultRegionalExit();screen.drain();
        check(gets==1&&probes+posts+reservations+consents==0&&report.contains("No VPN location"),"missing relay");
        screen=fresh();ready=true;dual=false;screen.beginDefaultRegionalExit();screen.drain();
        check(gets==1&&probes==1&&posts+reservations+consents==0,"one family");
        screen=fresh();ready=true;offer="FR";screen.beginDefaultRegionalExit();screen.drain();
        check(probes==1&&posts+reservations+consents==0,"same-country relay");
        screen=fresh();ready=true;baseline=false;screen.beginDefaultRegionalExit();screen.drain();
        check(probes==1&&posts+reservations+consents==0,"expired baseline");
        screen=fresh();ready=true;dropAfterProbe=true;screen.beginDefaultRegionalExit();screen.drain();
        check(probes==1&&posts+reservations+consents==0,"disconnected before enrollment");
        screen=fresh();ready=true;wrongOffer=true;screen.beginDefaultRegionalExit();screen.drain();
        check(posts==1&&accepts+consents==0,"changed offer");
        screen=fresh();ready=true;screen.beginDefaultRegionalExit();screen.jobs.remove().run();
        screen.vpnSetup.page.dialog.dismiss();screen.drain();
        check(reservations+posts+consents==0,"dismissed before enrollment");
        screen=fresh();ready=true;screen.beginDefaultRegionalExit();screen.jobs.remove().run();screen.ui.remove().run();
        screen.vpnSetup.page.cancel.run();screen.drain();
        check(reservations==1&&posts+consents==0,"cancelled queued enrollment");
        screen=fresh();ready=true;screen.beginDefaultRegionalExit();screen.jobs.remove().run();screen.ui.remove().run();
        screen.jobs.remove().run();screen.remoteHostResumed=false;screen.drain();
        check(posts==1&&accepts+consents==0,"stale receipt while paused");
        screen=fresh();ready=true;screen.beginDefaultRegionalExit();screen.jobs.remove().run();
        active=true;screen.drain();check(posts+consents==0,"competing VPN");
        screen=fresh();active=true;screen.beginDefaultRegionalExit();screen.drain();
        check(gets+probes+posts+starts+refreshes+consents==0,"do not replace VPN");
        screen=fresh();saved=usableSaved=true;screen.beginDefaultRegionalExit();screen.drain();
        check(probes==1&&gets+posts+starts+refreshes==0&&consents==1,"saved route");
        screen=fresh();saved=ready=true;screen.beginDefaultRegionalExit();screen.drain();
        check(probes==1&&gets==1&&posts==1&&consents==1,"ineligible saved route reuses baseline");
    }
}
""")


def test_vpn_does_not_send_the_owner_to_technical_receiver_setup():
    screen = section("  private void showVpnExitObservation(){", "  private boolean activeVpnRoute(){")
    menu = section("  private void showVpnUploadActions(){", "  private void showVpnUploadObserverConfig(){")
    assert 'if(ControlPrivateVpn.hasUploadObserver(this))' in screen
    assert 'showVpnUploadObserverConfig()' not in menu
    assert 'ControlPrivateVpn.removeUploadObserver(this)' in menu
    assert 'error.getClass().getSimpleName()' not in screen and 'error.getMessage()' not in screen


def _relay_host_boundaries():
    return {
        "Context": """package android.content;
public class Context {
    public static final int MODE_PRIVATE=0;
    public boolean enabled=true;
    public String agent="a".repeat(48),computer="c".repeat(48);
    public class Pref {
        String group; Pref(String name){group=name;}
        public boolean getBoolean(String name,boolean fallback){return enabled;}
        public String getString(String name,String fallback){return group.equals("agent")?agent:computer;}
    }
    public Pref getSharedPreferences(String name,int mode){return new Pref(name);}
}
""",
        "Base64": """package android.util;
public class Base64 {
    public static final int DEFAULT=0,NO_WRAP=2,URL_SAFE=8;
    public static byte[] decode(String key,int flags){return java.util.Base64.getDecoder().decode(key);}
    public static String encodeToString(byte[] k,int flags){return ((flags&URL_SAFE)==0?java.util.Base64.getEncoder():java.util.Base64.getUrlEncoder()).encodeToString(k);}
}
""",
        "InetAddresses": """package android.net;
public class InetAddresses {
    public static java.net.InetAddress parseNumericAddress(String text){
        if(!text.matches("[0-9a-fA-F:.]+"))throw new IllegalArgumentException();
        try{return java.net.InetAddress.getByName(text);}
        catch(Exception e){throw new IllegalArgumentException();}
    }
}
""",
    }


def test_private_relay_protocol_on_existing_authorization_only(tmp_path):
    """Use production permission checks, WireGuard response parser and Android fixture.
    No Android key store, real credentials, sockets, tunnels or provider traffic.
    """
    stubs = _relay_host_boundaries()
    authority = (JAVA / "ControlPrivateVpn.java").read_text(encoding="utf-8")
    def extract(start, end):
        first = authority.index(start)
        return authority[first:authority.index(end,first)]
    checks = (
        extract("  private static String existingPhoneToken(", "  /** No arbitrary address lookup") +
        extract("  private static String currentPairingIdentity(", "  private static boolean nativeRouteCurrent(") +
        extract("  static String regionalPairing(", "  static synchronized ManagedRegionalProvisioner.Pending reserveManagedDefault(") +
        extract("  static String regionalEnrollmentBearer(", "  static synchronized void forgetEndedRegionalAttempt(")
    )
    files=[]
    for name, value in stubs.items():
        path=tmp_path / (name+".java")
        path.write_text(value,encoding="utf-8")
        files.append(path)
    files.extend([JAVA / "ManagedRegionalProvisioner.java", JAVA / "VpnRouteScope.java", JAVA / "VpnEvidencePolicy.java",
                  ANDROID / "androidTest/java/com/asterion/control/ManagedRegionalLeaseProbe.java",
                  ROOT / "tests/java/com/asterion/control/VpnEvidencePolicyTest.java",
                  ROOT / "tests/java/com/asterion/control/VpnRouteScopeTest.java"])
    run_host(tmp_path, "com.asterion.control.RegionalExchange", """package com.asterion.control;
import org.json.*;
import android.content.Context;

class AgentService {static final String PREF_REMOTE_ENABLED="remote_enabled";}
class ControlPrivateVpn {
""" + checks + """
}
class WindowsReverseRpc {
    static boolean change,missing,ended,malformed,invalidDns;
    static long remaining=180000;
    static int gets,posts;
    static final class Session {boolean current(){return true;}}
    static Session currentSession(){return new Session();}
    static JSONObject requestWindows(Context c,String method,String path,String bearer,JSONObject body)throws Exception{
        if(!bearer.equals(c.computer)||!path.equals("/api/v1/vpn/default-regional"))throw new AssertionError("binding");
        if(change)c.enabled=false;
        if(method.equals("GET")){
            if(body!=null)throw new AssertionError("GET body");
            gets++;
            if(missing)return new JSONObject().put("status",503).put("body",new JSONObject().put("state","not_configured"));
            return new JSONObject().put("status",200).put("body",new JSONObject().put("state","configured").put("country","JP"));
        }
        if(!method.equals("POST")||body==null||body.length()!=2||!body.getString("attempt_id").equals("b".repeat(32))
           ||!body.getString("public_key").equals(RegionalExchange.PUBLIC))throw new AssertionError("POST fields");
        posts++;
        if(ended){
            if(malformed)body.put("attempt_id","x");
            return new JSONObject().put("status",410).put("body",body.put("state","enrollment_ended"));
        }
        return new JSONObject().put("status",200).put("body",body.put("country","JP")
            .put("peer_public_key","AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=").put("endpoint","8.8.8.8:51820")
            .put("client_ipv4","10.84.0.2/32").put("client_ipv6","fd00:ab::2/128")
            .put("dns",new JSONArray().put(invalidDns?"127.0.0.1":"1.1.1.1"))
            .put("expires_at_ms",System.currentTimeMillis()+remaining));
    }
}
class RegionalExchange {
    static final String PUBLIC="AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
    interface Action {void run()throws Exception;}
    static void denied(Action a,String cause)throws Exception{
        try{a.run();throw new AssertionError("Unexpected acceptance: "+cause);}
        catch(ManagedRegionalProvisioner.Rejected e){}
    }
    public static void main(String[] args)throws Exception{
        VpnEvidencePolicyTest.main(args);
        VpnRouteScopeTest.main(args);
        ManagedRegionalLeaseProbe.verify();
        Context c=new Context();String p=ControlPrivateVpn.regionalPairing(c);
        ManagedRegionalProvisioner.Pending pending=new ManagedRegionalProvisioner.Pending("b".repeat(32),PUBLIC,"fixture-only","prior",p);
        c.enabled=false;
        denied(()->ManagedRegionalProvisioner.configuredCountry(c,p),"remote disabled");
        denied(()->ManagedRegionalProvisioner.request(c,pending,"FR"),"disabled lease");
        c.enabled=true;c.agent="d".repeat(48);
        denied(()->ManagedRegionalProvisioner.configuredCountry(c,p),"phone pairing changed");
        c.agent="a".repeat(48);c.computer="e".repeat(48);
        denied(()->ManagedRegionalProvisioner.request(c,pending,"FR"),"Windows pairing changed");
        if(WindowsReverseRpc.gets+WindowsReverseRpc.posts!=0)throw new AssertionError("traffic without valid pairing");
        c.computer="c".repeat(48);
        WindowsReverseRpc.missing=true;
        denied(()->ManagedRegionalProvisioner.configuredCountry(c,p),"unconfigured");
        WindowsReverseRpc.missing=false;
        if(!"JP".equals(ManagedRegionalProvisioner.configuredCountry(c,p)))throw new AssertionError("country");
        WindowsReverseRpc.change=true;
        denied(()->ManagedRegionalProvisioner.configuredCountry(c,p),"access stopped during GET");
        c.enabled=true;
        denied(()->ManagedRegionalProvisioner.request(c,pending,"FR"),"access stopped during POST");
        c.enabled=true;WindowsReverseRpc.change=false;
        if(!"JP".equals(ManagedRegionalProvisioner.request(c,pending,"FR").country()))throw new AssertionError("lease");

        WindowsReverseRpc.remaining=11000;
        try{
            ManagedRegionalProvisioner.request(c,pending,"FR");
            throw new AssertionError("short-lived result was admitted");
        }catch(ManagedRegionalProvisioner.Rejected near){
            if(!near.getMessage().contains("No VPN was started")
              ||!near.getMessage().matches(".*about (11|12) seconds.*"))throw new AssertionError(near.getMessage());
        }
        WindowsReverseRpc.invalidDns=true;
        try{
            ManagedRegionalProvisioner.request(c,pending,"FR");
            throw new AssertionError("malformed short-lived result was admitted");
        }catch(ManagedRegionalProvisioner.Rejected invalid){
            if(invalid.getMessage().contains("seconds"))throw new AssertionError("trusted timing from invalid record");
        }
        WindowsReverseRpc.invalidDns=false;WindowsReverseRpc.remaining=180000;
        WindowsReverseRpc.ended=true;WindowsReverseRpc.malformed=true;
        denied(()->ManagedRegionalProvisioner.request(c,pending,"FR"),"mismatched retirement");
        WindowsReverseRpc.malformed=false;
        try{ManagedRegionalProvisioner.request(c,pending,"FR");throw new AssertionError("retirement");}
        catch(ManagedRegionalProvisioner.EnrollmentEnded correct){}
        if(WindowsReverseRpc.gets!=3||WindowsReverseRpc.posts!=6)throw new AssertionError("automatic replay");
    }
}
""",files)


def test_first_use_lease_recovery_and_second_exit(tmp_path):
    """Run the actual Android enrollment, durable retry and candidate decisions together.

    Only UI, authenticated transport, tunnel/OS/measurement and key-store boundaries
    are inert. No sockets, relay access, real credentials or device properties.
    """
    stubs = _relay_host_boundaries()
    stubs["Context"] = """package android.content;
public class Context {
    public static final int MODE_PRIVATE=0;
    public <T> T getSystemService(Class<T> kind){throw new AssertionError("unexpected context");}
    private final java.util.Map<String,SharedPreferences> stores=new java.util.HashMap<>();
    public SharedPreferences getSharedPreferences(String name,int mode){
        return stores.computeIfAbsent(name,ignored->new SharedPreferences());
    }
}
"""
    stubs["SharedPreferences"] = """package android.content;
public class SharedPreferences {
    private final java.util.Map<String,Object> values=new java.util.HashMap<>();
    public String getString(String k,String d){return (String)values.getOrDefault(k,d);}
    public long getLong(String k,long d){return (long)values.getOrDefault(k,d);}
    public boolean getBoolean(String k,boolean d){return (boolean)values.getOrDefault(k,d);}
    public Editor edit(){return new Editor();}
    public final class Editor {
        final java.util.Map<String,Object> next=new java.util.HashMap<>(values);
        public Editor putString(String k,String v){next.put(k,v);return this;}
        public Editor putLong(String k,long v){next.put(k,v);return this;}
        public Editor putBoolean(String k,boolean v){next.put(k,v);return this;}
        public Editor remove(String k){next.remove(k);return this;}
        public boolean commit(){values.clear();values.putAll(next);return true;}
    }
}
"""
    stubs["KeyPair"] = """package com.wireguard.crypto;
public class KeyPair {
    private static int generated;
    private final int serial=++generated;
    public record Key(String toBase64){}
    public Key getPublicKey(){return new Key("fixture-public-"+serial);}
    public Key getPrivateKey(){return new Key("fixture-private-"+serial);}
}
"""
    files = [JAVA / f"{name}.java" for name in ("ManagedRegionalProvisioner", "VpnRouteScope", "VpnEvidencePolicy")]
    for name,value in stubs.items():
        path=tmp_path / f"{name}.java"
        path.write_text(value,encoding="utf-8")
        files.append(path)
    vpn = (JAVA / "ControlPrivateVpn.java").read_text(encoding="utf-8")

    def methods(start,end):
        first=vpn.index(start)
        return vpn[first:vpn.index(end,first)]

    storage = (
        methods("  private static final String PREF=", "  private static final java.util.concurrent.ExecutorService WORKER=")
        + methods("  private static SharedPreferences pref(", "  private static SecretKey key()")
        + methods("  private static String existingPhoneToken(", "  /** No arbitrary address lookup")
        + methods("  private static String currentPairingIdentity(", "  private static boolean nativeRouteCurrent(")
        + methods("  static synchronized String[] savedExitNames(", "  static synchronized String savedExitTarget(")
        + methods("  record RegionalExit(", "  static synchronized String importProviderDocument(")
        + methods("  static synchronized boolean hasSavedRegionalDefault(", "  private static boolean androidBlocksOutsideVpn(")
    )
    setup=section("  private void beginDefaultRegionalExit(){", "  private void clearPendingExitCheck(){")
    run_host(tmp_path, "com.asterion.control.MainActivity", """package com.asterion.control;
import org.json.*;
import android.content.Context;
import android.content.SharedPreferences;
import android.util.Base64;
import java.nio.charset.StandardCharsets;
import java.util.*;

class Network {}
class NetworkCapabilities {
    static final int TRANSPORT_VPN=4;
    boolean hasTransport(int transport){return false;}
}
class ConnectivityManager {
    Network getActiveNetwork(){return new Network();}
    NetworkCapabilities getNetworkCapabilities(Network n){return new NetworkCapabilities();}
}
class Activity extends Context {
    boolean isFinishing(){return false;}
    @Override public <T> T getSystemService(Class<T> kind){return kind.cast(new ConnectivityManager());}
}
class AgentService {static final String PREF_REMOTE_ENABLED="remote_enabled";static boolean running=true;}
class ControlVpnVerification {
    static int probes;
    static String direct="FR";
    static String retainedDirectCountry(Context c){return direct;}
    static boolean sameDirectCountryBaseline(Context c,String country,long epoch){
        return epoch==42&&direct.equals(country);
    }
    static JSONObject observeExit(Context c){
        probes++;
        return new JSONObject().put("exit_comparison","normal_baseline").put("direct_evidence_epoch",42)
            .put("observed_country_code",direct).put("country_observed_address_family","IPv4 and IPv6");
    }
}
class ControlPrivateVpn {
    static final java.util.concurrent.atomic.AtomicBoolean TRANSITION=new java.util.concurrent.atomic.AtomicBoolean();
    static boolean runtimeProfileUncertain;
    static boolean tunnelUp(){return false;}
    static String encrypt(String raw){return "fixture:"+raw;}
    static String decryptConfiguration(String sealed){
        if(!sealed.startsWith("fixture:"))throw new AssertionError("unprotected value");
        return sealed.substring(8);
    }
    static void parseAndValidate(String text,boolean full){
        if(!full||!text.contains("PrivateKey = fixture-private-")||!text.contains("AllowedIPs = 0.0.0.0/0, ::/0"))
            throw new AssertionError("unexpected configuration");
    }
""" + storage + """
    static SharedPreferences settings(Context c){return pref(c);}
    static String pending(Context c){return pref(c).getString(MANAGED_PENDING,"");}
    static void changeCreationTime(Context c,long time){
        JSONObject record=new JSONObject(decryptConfiguration(pending(c))).put("created",time);
        pref(c).edit().putString(MANAGED_PENDING,encrypt(record.toString())).commit();
    }
    static void observe(Context c,String sealed,String target,String actual,long time,boolean dual,
                        boolean conflict,boolean full,String source)throws Exception{
        SharedPreferences store=pref(c);
        JSONObject rows=new JSONObject(store.getString("saved_exits","{}"));
        if(!source.isEmpty())rows.put(sealed,new JSONObject().put("profile",sealed).put("target_country",target)
            .put("full",full).put("source",source));
        JSONObject history=new JSONObject(store.getString("saved_exit_observations_v1","{}"));
        history.put(exitProfileIdentity(sealed,full),new JSONObject().put("country",actual)
            .put("family_conflict",conflict).put("dual_family",dual).put("observed_ms",time));
        store.edit().putString("saved_exits",rows.toString()).putString("saved_exit_observations_v1",history.toString()).commit();
    }
}
class WindowsReverseRpc {
    static String country="",mode="timeout";
    static int gets;
    static final List<String> sent=new ArrayList<>();
    static final class Session {boolean current(){return true;}}
    static Session currentSession(){return new Session();}
    static JSONObject reply(int status,JSONObject body){return new JSONObject().put("status",status).put("body",body);}
    static JSONObject requestWindows(Context c,String method,String path,String bearer,JSONObject body)throws Exception{
        if(!bearer.equals("w".repeat(48))||!path.equals("/api/v1/vpn/default-regional"))throw new AssertionError("route");
        if(method.equals("GET")){
            gets++;
            return country.isEmpty()?reply(503,new JSONObject().put("state","not_configured")):
                reply(200,new JSONObject().put("state","configured").put("country",country));
        }
        if(!method.equals("POST")||body.length()!=2||!body.getString("public_key").startsWith("fixture-public-"))
            throw new AssertionError("outbound fields");
        sent.add(body.getString("attempt_id")+":"+body.getString("public_key"));
        if(mode.equals("timeout"))throw new java.io.IOException("no response");
        if(mode.equals("wrong"))return reply(410,body.put("state","enrollment_ended").put("public_key","not-ours"));
        if(mode.equals("ended"))return reply(410,body.put("state","enrollment_ended"));
        if(mode.equals("revoke"))c.getSharedPreferences("agent",0).edit().putBoolean("remote_enabled",false).commit();
        return reply(200,body.put("country",country).put("peer_public_key","AgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=")
            .put("endpoint",mode.equals("bad")?"invalid":"8.8.8.8:51820")
            .put("client_ipv4","10.84.0.2/32").put("client_ipv6","fd00:ab::2/128")
            .put("dns",new JSONArray().put("1.1.1.1")).put("expires_at_ms",System.currentTimeMillis()+180000L));
    }
}
class MainActivity extends Activity {
    static MainActivity owner;
    static MainActivity foregroundActivity(){return owner;}
    static class DesignSystem {static final int TEXT=1;}
    static class Intent {Intent(MainActivity c,Class<?> k){throw new AssertionError("unexpected start");}}
    static class PhoneDirectMcp {static void networkChanged(){throw new AssertionError("unexpected reconnect");}}
    static class android {static class os {static class SystemClock {static long elapsedRealtime(){return 1;}}}}
    static class TextView{void setText(String message){}}
    class OwnerWorkspace {
        final OwnerWorkspace dialog=this,body=this;
        boolean showing;
        OwnerWorkspace(MainActivity c,String title){pageTitle=title;}
        void setOnDismissListener(java.util.function.Consumer<OwnerWorkspace> f){}
        void dismiss(){showing=false;}
        void show(){showing=true;}
        boolean isShowing(){return showing;}
        TextView text(String value,int size,int color,boolean bold){reason=value;return new TextView();}
        void add(OwnerWorkspace b,TextView t){}
        void row(String icon,String s,String sub,Runnable a){}
        void bottomAction(String action,Runnable run){if(action.equals("Try again"))retry=run;}
    }
    boolean destroyed,remoteHostResumed=true,pendingVpnKeepLan,pendingVpnApproved,pendingProviderWithoutBaseline;
    long pendingDirectExitEpoch;
    int consents;
    String pendingExitProfile="",pendingExitCountry="",pendingDirectCountry="",pageTitle="",reason="";
    Runnable retry;
    final MainActivity handler=this;
    final java.util.concurrent.Executor vpnObservationIo=Runnable::run;
    void postDelayed(Runnable task,long ms){throw new AssertionError("unexpected retry");}
    void removeCallbacks(Runnable task){}
    void runOnUiThread(Runnable task){task.run();}
    Context getApplicationContext(){return this;}
    boolean activeVpnRoute(){return false;}
    JSONObject vpnDisplaySnapshot(){return new JSONObject().put("active",false);}
    void startForegroundService(Intent i){throw new AssertionError("unexpected service");}
    void showVpnDetails(){throw new AssertionError("unexpected redirection");}
    void show(int i){throw new AssertionError("unexpected settings");}
    void toast(String msg){throw new AssertionError(msg);}
    void confirmImportedProviderWithoutBaseline(ControlPrivateVpn.DefaultRegionalConnection plan){
        throw new AssertionError("unexpected manual setup");
    }
    void requestVpnConsentAndConnect(){consents++;}
""" + setup + """
    static final List<String> problems=new ArrayList<>();
    static void check(boolean ok,String label){if(!ok)problems.add(label);}
    void tapRetry(String mode){
        WindowsReverseRpc.mode=mode;
        Runnable tap=retry;retry=null;
        if(tap==null)throw new AssertionError("missing retry button");
        tap.run();tap.run(); // second tap on the dismissed page must do nothing
    }
    void runEnrollment()throws Exception{
        getSharedPreferences("agent",0).edit().putBoolean("remote_enabled",true).putString("token","a".repeat(48)).commit();
        getSharedPreferences("control",0).edit().putString("token","w".repeat(48)).commit();
        List<String> sent=WindowsReverseRpc.sent;
        beginDefaultRegionalExit();
        check(pageTitle.equals("VPN not started")&&reason.contains("no VPN location available")&&reason.contains("unchanged")
            &&WindowsReverseRpc.gets==1&&sent.isEmpty()&&ControlVpnVerification.probes==0&&consents==0
            &&ControlPrivateVpn.pending(this).isEmpty()&&!ControlPrivateVpn.hasSavedRegionalDefault(this),"unconfigured");
        WindowsReverseRpc.country="DE";
        tapRetry("timeout");
        check(sent.size()==1&&!ControlPrivateVpn.pending(this).isEmpty()&&consents==0,"uncertain request persisted");
        long now=System.currentTimeMillis();
        ControlPrivateVpn.changeCreationTime(this,now+3600000L);
        tapRetry("wrong");
        check(sent.size()==2&&sent.get(0).equals(sent.get(1))&&!ControlPrivateVpn.pending(this).isEmpty(),
            "clock rollback or mismatched 410 replaced attempt");
        ControlPrivateVpn.changeCreationTime(this,now-90000000L);
        tapRetry("revoke");
        check(sent.size()==3&&sent.get(0).equals(sent.get(2))&&consents==0&&!ControlPrivateVpn.hasSavedRegionalDefault(this),
            "old attempt or revoked authorization");
        getSharedPreferences("agent",0).edit().putBoolean("remote_enabled",true).commit();
        tapRetry("bad");
        check(reason.contains("Try again")&&!reason.contains("endpoint")&&!reason.contains("lease")&&consents==0,
            "technical rejection leaked to the owner");
        tapRetry("ended");
        check(new HashSet<>(sent).size()==1&&sent.size()==5&&ControlPrivateVpn.pending(this).isEmpty()&&consents==0,
            "retire only matching attempt");
        WindowsReverseRpc.country="JP";
        tapRetry("ok");
        check(sent.size()==6&&!sent.get(5).equals(sent.get(0))&&consents==1&&pendingExitCountry.equals("JP")
            &&pendingDirectExitEpoch==42&&pendingExitProfile.equals(ControlPrivateVpn.exitProfileIdentity(this))
            &&ControlPrivateVpn.pending(this).isEmpty()&&ControlPrivateVpn.hasSavedRegionalDefault(this)
            &&ControlPrivateVpn.prepareRegionalDefault(this,"JP")==null,"new grant or local-country reuse");
    }
    void runRotation()throws Exception{
        long now=System.currentTimeMillis();
        String selected=ControlPrivateVpn.settings(this).getString("encrypted_configuration","");
        String saved="manual_profile";
        ControlPrivateVpn.observe(this,selected,"JP","JP",now,true,false,true,"");
        check(ControlPrivateVpn.defaultProtectedAlternative(this)==null,"one lease is not a second exit");
        ControlPrivateVpn.observe(this,"same","JP","JP",now,true,false,true,saved);
        ControlPrivateVpn.observe(this,"local","FR","FR",now,true,false,true,saved);
        ControlPrivateVpn.observe(this,"old","DE","DE",now-90000000L,true,false,true,saved);
        ControlPrivateVpn.observe(this,"future","US","US",now+60000L,true,false,true,saved);
        ControlPrivateVpn.observe(this,"single","NO","NO",now,false,false,true,saved);
        ControlPrivateVpn.observe(this,"split","US","US",now,true,false,false,saved);
        ControlPrivateVpn.observe(this,"conflict","GB","GB",now,true,true,true,saved);
        ControlPrivateVpn.observe(this,"temporary","IE","IE",now,true,false,true,"managed_regional_v1");
        check(ControlPrivateVpn.defaultProtectedAlternative(this)==null,"ineligible second exit");
        ControlPrivateVpn.observe(this,"mismatch","GB","ES",now,true,false,true,saved);
        check(ControlPrivateVpn.defaultProtectedAlternative(this)==null,"declared exit differs from observation");
        ControlPrivateVpn.observe(this,"eligible","NL","NL",now-5000,true,false,true,saved);
        ControlPrivateVpn.observe(this,"older","NL","NL",now-6000,true,false,true,saved);
        var choice=ControlPrivateVpn.defaultProtectedAlternative(this);
        check(choice!=null&&choice.name().equals("eligible")&&choice.country().equals("NL"),
            "most recent distinct verified exit");
        ControlVpnVerification.direct="";
        check(ControlPrivateVpn.defaultProtectedAlternative(this)==null,"lost direct baseline");
        ControlVpnVerification.direct="FR";
        ControlPrivateVpn.observe(this,selected,"JP","",now,false,true,true,"");
        check(ControlPrivateVpn.defaultProtectedAlternative(this)==null,"unknown current exit cannot prove distinctness");
    }
    public static void main(String[] args)throws Exception{
        owner=new MainActivity();owner.runEnrollment();owner.runRotation();
        if(!problems.isEmpty())throw new AssertionError(String.join("; ",problems));
    }
}
""", files)
