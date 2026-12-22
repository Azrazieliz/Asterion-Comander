"""One reviewed letter-free mark for the launcher and in-app icon."""
from pathlib import Path
import xml.etree.ElementTree as ET

ROOT=Path(__file__).resolve().parents[1]/"android/app/src/main"
ANDROID="{http://schemas.android.com/apk/res/android}"

def test_control_launcher_and_vector_use_shared_alignment_symbol():
    app=ET.parse(ROOT/"AndroidManifest.xml").find("application")
    assert app.get(ANDROID+"icon")==app.get(ANDROID+"roundIcon")=="@mipmap/ic_asterion_launcher"
    for filename in ("ic_asterion.xml","ic_asterion_launcher_foreground.xml"):
        vector=ET.parse(ROOT/"res/drawable"/filename)
        assert any(p.get(ANDROID+"pathData")=="@string/control_brand_symbol_path" for p in vector.iter("path"))
    for api in (26,33):
        icon=ET.parse(ROOT/f"res/mipmap-anydpi-v{api}/ic_asterion_launcher.xml").getroot()
        assert icon.find("background").get(ANDROID+"drawable")=="@color/control_brand_ultramarine"
        assert icon.find("foreground").get(ANDROID+"drawable")=="@drawable/ic_asterion_launcher_foreground"
        if api==33:
            assert icon.find("monochrome").get(ANDROID+"drawable")=="@drawable/ic_asterion_launcher_foreground"

def test_platform_controls_share_day_and_night_brand_accent():
    for directory in ("values","values-night"):
        styles=ET.parse(ROOT/"res"/directory/"styles.xml")
        for theme in ("AsterionTheme","AsterionDialog"):
            items=styles.find(f"./style[@name='{theme}']")
            assert items.find("./item[@name='android:colorAccent']").text=="@color/control_brand_accent"
            assert items.find("./item[@name='android:colorControlActivated']").text=="@color/control_brand_accent"
    default=ET.parse(ROOT/"res/values/control_brand.xml")
    dark=ET.parse(ROOT/"res/values-night/control_brand.xml")
    assert default.find("./color[@name='control_brand_accent']") is not None
    assert dark.find("./color[@name='control_brand_accent']") is not None
    assert default.find("./string[@name='control_brand_symbol_path']").get("translatable")=="false"
