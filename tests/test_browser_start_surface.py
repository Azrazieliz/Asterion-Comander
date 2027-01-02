"""Public-facing start controls exercised from BrowserActivity's actual native hierarchy builder.
Framework doubles record each node and dispatch its own listener. No Android pixel result implied.
"""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[1]
ACTIVITY = ROOT / "android/app/src/main/java/com/asterion/control/BrowserActivity.java"


def test_first_use_regular_and_private_actions(tmp_path):
    source = ACTIVITY.read_text()
    home = source[source.index("private View createNativeHome()"):source.index("private void addShortcutGrid(")]
    program = (ROOT / "tests/fixtures/BrowserStartSurface.java.in").read_text().replace("/* ACTUAL_HOME */", home)
    fixture = tmp_path / "BrowserStartSurface.java"
    fixture.write_text(program)
    java = shutil.which("java")
    if not java:
        pytest.skip("JDK required")
    subprocess.run([java, str(fixture)], check=True, timeout=40)


def test_primary_controls_do_not_draw_their_own_icons():
    # Keep visual assets in the shrinker-retained packaged icon set.
    import xml.etree.ElementTree as ET
    source = ACTIVITY.read_text()
    assert "class BrowserIcon extends View" not in source
    ns = "{http://schemas.android.com/apk/res/android}"
    res = ROOT / "android/app/src/main/res"
    for name in ("search", "back", "home", "tabs", "more", "bookmark", "history", "download", "refresh"):
        image = ET.parse(res / "drawable" / f"ac_icon_{name}.xml").getroot()
        assert image.tag == "vector" and any(n.attrib.get(ns + "pathData") for n in image.iter("path"))
    assert "@drawable/ac_icon_*" in (res / "raw/com_asterion_control_icons_keep.xml").read_text()


def test_search_chrome_tracks_the_actual_tab_and_focus(tmp_path):
    source = ACTIVITY.read_text()
    render = source[source.index("private void refreshStartEntryChrome("):source.index("private void focusSearch()")]
    first_focus = source[source.index("private void beginAddressEdit("):source.index("private void endAddressFocus()")]
    toolbar = source[source.index("private void refreshToolbar()"):source.index("private void openEmbeddedTor(")]
    assert "refreshStartEntryChrome(tab);" in first_focus and "refreshStartEntryChrome(tab);" in toolbar
    fixture = tmp_path / "AddressChrome.java"
    fixture.write_text("""
class AddressChrome {
  static class BrowserTab {String pageUrl;Object failure;boolean rendererRecovery;}
  static class View {static final int VISIBLE=0,GONE=8;int visibility=-1;Object background;
    boolean focus;void setVisibility(int v){visibility=v;}void setBackground(Object b){background=b;}boolean hasFocus(){return focus;}}
  static class DesignSystem {static int SURFACE2=2;static Object shape(Object ignored,int a,int b,int c){return new Object();}}
  static final String START="about:blank";boolean addressSurfaceKnown,addressOnHome;
  View homeSearchIcon=new View(),site=new View(),addressAction=new View(),addressCancel=new View(),address=new View();
""" + render + """
  void check(BrowserTab t,boolean focused,boolean home){
    address.focus=focused;refreshStartEntryChrome(t);
    if((site.visibility==View.VISIBLE)!=(!home&&!focused)||(homeSearchIcon.visibility==View.VISIBLE)!=(home&&!focused)||
       (addressCancel.visibility==View.VISIBLE)!=focused||
       (addressAction.visibility==View.VISIBLE)!=(focused||!home)||(address.background==null)!=home)
      throw new AssertionError("stale or absent field control");
    Object bg=address.background;refreshStartEntryChrome(t);
    if(bg!=address.background)throw new AssertionError("recreated field during progress update");
  }
  public static void main(String[]args){
    AddressChrome a=new AddressChrome();BrowserTab t=new BrowserTab();t.pageUrl=START;
    a.check(t,false,true);a.check(t,true,true);a.check(t,false,true);
    t.pageUrl="https://offline.example/";a.check(t,false,false);a.check(t,true,false);
    t.pageUrl=START;t.rendererRecovery=true;a.check(t,false,false);t.rendererRecovery=false;
    t.failure=new Object();a.check(t,false,false);t.failure=null;a.check(t,false,true);
  }
}""")
    java = shutil.which("java")
    if not java:
        pytest.skip("JDK required")
    subprocess.run([java, str(fixture)], check=True, timeout=40)
