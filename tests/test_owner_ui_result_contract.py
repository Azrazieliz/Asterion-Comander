"""Source contracts for the screenshot corrective work. Runtime UI and
physical IP measurements remain distinct acceptance gates."""
from pathlib import Path
JAVA=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
def source(name):return (JAVA/name).read_text("utf8")
def method(text,start,end):return text.split(start,1)[1].split(end,1)[0]

def test_ip_button_runs_observation_and_shows_values_not_instructions():
    main=source("MainActivity.java")
    entry=method(main,"private void showVpnVerification()","private void showVpnShortMeasurement")
    assert "showVpnExitObservation();" in entry and ".setItems(" not in entry
    display=method(main,"private void showVpnExitObservation()","private boolean activeVpnRoute()")
    for item in ("ControlVpnVerification.observeExit(app)","refresh.run();","ipv4.setText(","ipv6.setText(","country.setText(","route.setText(","Current IP unavailable","Copy IP"):
        assert item in display
    assert "measureSustained(" not in display
    assert "showVpnSustainedMeasurement(" in display

def test_observation_survives_single_address_family_failure():
    vpn=method(source("ControlVpnVerification.java"),"static JSONObject observeExit(","private static final class SpeedSample")
    assert 'if(ipv4.isEmpty()&&ipv6.isEmpty())' in vpn
    assert 'if(!ipv4.isEmpty()&&!prefs.getString("exit_normal_ipv4","").isEmpty())' in vpn
    assert 'before.stable(new RouteSnapshot(context))' in vpn

def test_no_stale_vpn_off_label_and_screen_uses_fresh_pixels():
    main=source("MainActivity.java")
    assert "optional Asterion VPN is not active" not in main
    assert "activeVpnRoute()?" in main
    status=method(main,"private void observeRemoteScreenStatus()","private void updateHealth()")
    assert "freshFrame(image)" in status and "remoteBindingCurrent()" in status

def test_home_single_address_control_and_private_previews_not_retained():
    browser=source("BrowserActivity.java")
    assert browser.count("address=new EditText(this)")==1
    assert "add(body,addressBar)" in browser and "root.addView(addressBar,0" in browser
    assert "addShortcutGrid(body,wallpaper)" in browser
    capture=method(browser,"private void captureTabPreview(","private void showTabSwitcher()")
    assert "tab.privateProfile!=null" in capture
    assert "viewport.draw(canvas)" in capture
    assert "safeSessionUrl(tab.committedUrl)" in capture
    assert "!privateMode&&item.preview" in browser
    assert "navigateResolved(exact)" in browser
