"""Run the actual VPN menu and details callbacks with inert status and view doubles."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

MAIN = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control/MainActivity.java"


def snapshot_source():
    source = MAIN.read_text(encoding="utf-8")
    (button,) = [line for line in source.splitlines() if 'page.row("activity","Connection details"' in line]
    start = source.index("  private void showVpnConnectionEvidence(")
    return button, source[start:source.index("  private String exitCountryName(", start)]


def test_vpn_details_use_one_local_snapshot_without_starting_checks():
    button, render = snapshot_source()
    assert "showVpnConnectionEvidence();" in button
    assert render.count("ControlPrivateVpn.") == render.count("ControlPrivateVpn.status(this)") == 1
    assert "ControlVpnVerification." not in render and "postDelayed" not in render


def run_host(tmp_path, name, source):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    runner = tmp_path / (name + ".java")
    runner.write_text(source, encoding="utf-8")
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(tmp_path), str(runner)],
                   check=True, timeout=30)
    subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, name], check=True, timeout=15)


def test_vpn_details_show_the_state_at_tap_not_when_the_menu_opened(tmp_path):
    button, render = snapshot_source()
    source = MAIN.read_text(encoding="utf-8")
    # Keep the actual first menu classification and its exception path. The
    # host does not inflate buttons or construct Android settings intents.
    menu_start = source.index("  private void showVpnDetails(){")
    menu = (source[menu_start:source.index("      OwnerWorkspace page=", menu_start)]
            + source[source.index("      String current=changing?"):source.index("      TextView publicStatus=t(current")]
            + "      report=current;\n"
            + source[source.index('    }catch(Exception e){toast("VPN status unavailable.");}', menu_start):
                     source.index("  private void showVpnSavedLocations()", menu_start)])
    run_host(tmp_path, "VpnDetails", """import org.json.JSONObject;
final class VpnDetails {
    Runnable tap;
    String report;
    final StringBuilder issues=new StringBuilder();
    boolean route;
    boolean activeVpnRoute(){return route;}
    static final class DesignSystem { static final int TEXT=1,MUTED=2,WARNING=3; }
    static final class ControlPrivateVpn {
        static int reads;
        static JSONObject current;
        static JSONObject status(VpnDetails owner) throws Exception {
            reads++;
            if(current==null)throw new Exception("Unavailable");
            return current;
        }
    }
    static final class OwnerWorkspace {
        final VpnDetails owner;
        final OwnerWorkspace dialog=this;
        final StringBuilder body=new StringBuilder();
        OwnerWorkspace(VpnDetails owner,String title){this.owner=owner;}
        void row(String icon,String name,String hint,Runnable action){owner.tap=action;}
        void heading(String title){body.append(title);}
        String text(String value,int sp,int color,boolean bold){return value;}
        void add(StringBuilder destination,String value){destination.append(value);}
        void dismiss(){}
        void show(){owner.report=body.toString();}
    }
    void toast(String message){report=message;}
    void checkMenu(JSONObject tunnel,boolean vpnRoute,String expected){
        ControlPrivateVpn.current=tunnel;ControlPrivateVpn.reads=0;report="";route=vpnRoute;
        showVpnDetails();
        if(!report.contains(expected)||ControlPrivateVpn.reads!=1)
            issues.append("Expected "+expected+"; got "+report+"; reads="+ControlPrivateVpn.reads+" / ");
    }
    void check(JSONObject tunnel,JSONObject after,String expected,String stale) {
        OwnerWorkspace page=new OwnerWorkspace(this,"menu");
        ControlPrivateVpn.current=tunnel;ControlPrivateVpn.reads=0;report="";
""" + button + """
        if(ControlPrivateVpn.reads!=0)throw new AssertionError("Unexpected prefetch");
        ControlPrivateVpn.current=after;
        tap.run();
        if(!report.contains(expected)||report.contains(stale)||ControlPrivateVpn.reads!=1)
            issues.append("Expected "+expected+" without "+stale+"; got "+report+"; reads="+ControlPrivateVpn.reads+" / ");
    }
""" + menu + render + """
    public static void main(String[] args) throws Exception {
        VpnDetails screen=new VpnDetails();
        JSONObject down=new JSONObject().put("active",false);
        JSONObject verified=new JSONObject().put("active",true).put("peer_reachability_verified",true)
            .put("control_coexistence_roundtrip_verified",true).put("real_bytes_received",4096L);
        JSONObject waiting=new JSONObject().put("active",true).put("real_bytes_received",8192L);
        screen.check(verified,down,"WireGuard stopped","Windows link verified");
        screen.check(verified,waiting,"Waiting for a verified Windows return connection.","Peer handshake verified.");
        screen.check(verified,waiting,"8 KiB received","4 KiB received");
        screen.check(down,verified,"Windows link verified in both directions.","WireGuard stopped");
        screen.check(verified,null,"unavailable","Windows link verified");

        // ControlPrivateVpn.status returns active=false and the initial zero
        // counters if getState throws, but active=true if only getStatistics fails.
        JSONObject unavailable=new JSONObject().put("active",false)
            .put("peer_statistics_error_code","IllegalStateException")
            .put("real_bytes_received",0L).put("real_bytes_sent",0L);
        screen.check(verified,unavailable,"unavailable","WireGuard stopped");
        screen.check(verified,unavailable,"unavailable","VPN off");
        screen.check(verified,unavailable,"unavailable","KiB received");
        JSONObject noStats=new JSONObject().put("active",true)
            .put("peer_statistics_error_code","IllegalStateException")
            .put("control_coexistence_roundtrip_verified",true)
            .put("real_bytes_received",0L).put("real_bytes_sent",0L);
        screen.check(verified,noStats,"WireGuard running","KiB received");
        screen.check(verified,noStats,"Windows link verified in both directions.","KiB sent");
        screen.check(verified,noStats,"unavailable","IllegalStateException");
        screen.check(verified,noStats,"unavailable","Peer handshake not verified.");
        screen.checkMenu(noStats,true,"VPN active");
        JSONObject idle=new JSONObject().put("active",true).put("peer_statistics_error_code","")
            .put("real_bytes_received",0L).put("real_bytes_sent",0L);
        screen.check(noStats,idle,"0 KiB received / 0 KiB sent","unavailable");
        screen.check(noStats,verified,"4 KiB received","unavailable");
        screen.check(unavailable,down,"WireGuard stopped","unavailable");
        screen.checkMenu(unavailable,true,"unavailable");
        screen.checkMenu(unavailable,false,"unavailable");
        screen.checkMenu(down,true,"Another Android VPN is active");
        screen.checkMenu(down,false,"Not connected");
        if(screen.issues.length()>0)throw new AssertionError(screen.issues.toString());
    }
}
""")


def test_vpn_summary_drops_external_status_when_returning_from_settings(tmp_path):
    source = MAIN.read_text(encoding="utf-8")
    initial = source[source.index("      String current=changing?"):source.index("      TextView publicStatus=t(current")]
    refresh = source[source.index("      Runnable showLatest=new Runnable()"):
                     source.index("      page.dialog.setOnDismissListener(dialog->handler.removeCallbacks(showLatest))")]
    render = source[source.index("  private void applyExitSummary("):source.index("  private void showVpnConnectionEvidence(")]
    vpn = MAIN.with_name("ControlPrivateVpn.java").read_text(encoding="utf-8")
    menu_guard = vpn[vpn.index("  static boolean menuChanged("):vpn.index("  static JSONObject status(")]
    run_host(tmp_path, "VpnMenu", """import org.json.JSONObject;
final class VpnMenu {
    static final class DesignSystem { static final int TEXT=1,TEAL=2,WARNING=3; }
    static final class View { static final int VISIBLE=0,GONE=8; }
    static final class TextView {
        String text="";
        void setText(String value){text=value;}
        void setTextColor(int color){}
        void setVisibility(int value){}
    }
    static final class ControlVpnVerification {
        record ExitSummary(String country,String family,String outcome){}
        static ExitSummary currentExitSummary(VpnMenu owner){return null;}
    }
    static final class VpnEvidencePolicy { static boolean validExitCountry(String code){return false;} }
    String exitCountryName(String code){throw new AssertionError("No exit observation");}
    static final class ControlPrivateVpn {
        static final java.util.concurrent.atomic.AtomicLong TUNNEL_GENERATION=new java.util.concurrent.atomic.AtomicLong();
        static final java.util.concurrent.atomic.AtomicBoolean TRANSITION=new java.util.concurrent.atomic.AtomicBoolean();
""" + menu_guard + """
    }
    boolean destroyed,remoteHostResumed=true,showing=true,focused=true;
    Boolean observed=true;
    int reads,rebuilds;
    boolean hasWindowFocus(){return focused;}
    void dismiss(){showing=false;}
    void showVpnDetails(){rebuilds++;}
    void expectReplacement(){
        if(rebuilds!=1||showing)throw new AssertionError("Stale VPN actions: "+rebuilds);
        int before=reads;next.run();
        if(rebuilds!=1||reads!=before)throw new AssertionError("Retired menu still live");
    }
    boolean activeVpnRoute(){
        reads++;
        if(observed==null)throw new IllegalStateException("Status unavailable");
        return observed;
    }
    final VpnMenu page=this,root=this,dialog=this,handler=this;
    Runnable next;
    boolean isShowing(){return showing;}
    void postDelayed(Runnable task,long delay){next=task;}
""" + render + """
    void check(boolean systemVpn,boolean active,boolean changing){
        boolean full=active;
        observed=active||systemVpn;
        ControlPrivateVpn.TUNNEL_GENERATION.set(17);
        ControlPrivateVpn.TRANSITION.set(changing);
        JSONObject tunnel=new JSONObject().put("tunnel_generation",17).put("transition_in_progress",changing);
        TextView publicStatus=new TextView(),exitEvidence=new TextView();
""" + initial + refresh + """
        showLatest.run();
        if(rebuilds!=0)throw new AssertionError("Rebuilt unchanged menu");
        if(changing||active){
            if(changing)ControlPrivateVpn.TRANSITION.set(false);
            else ControlPrivateVpn.TUNNEL_GENERATION.incrementAndGet();
            next.run();expectReplacement();return;
        }
        if(!systemVpn){
            observed=true;next.run();expectReplacement();return;
        }
        if(!publicStatus.text.contains("Another Android VPN is active"))throw new AssertionError(publicStatus.text);
        int before=reads;
        remoteHostResumed=false;observed=false;next.run();
        if(before!=reads)throw new AssertionError("Background lookup");
        if(publicStatus.text.contains("VPN is active"))throw new AssertionError("Stale while paused");
        // Do not replace a menu under an open alert or while backgrounded.
        remoteHostResumed=true;focused=false;next.run();
        if(!publicStatus.text.contains("VPN route unavailable"))throw new AssertionError("Stale after return: "+publicStatus.text);
        observed=true;next.run();
        if(!publicStatus.text.equals(current))throw new AssertionError("Reconnection not reflected");
        focused=true;observed=null;next.run();
        if(rebuilds!=0)throw new AssertionError("Unknown route treated as disconnected");
        if(!publicStatus.text.contains("unavailable"))throw new AssertionError("Missing state treated as active");
        observed=false;next.run();expectReplacement();
    }
    public static void main(String[] args){
        new VpnMenu().check(true,false,false);  // external VPN disconnected
        new VpnMenu().check(false,false,false); // external VPN connected
        new VpnMenu().check(false,true,false);  // Control tunnel generation changed
        new VpnMenu().check(false,false,true);  // Control transition ended
    }
}
""")
