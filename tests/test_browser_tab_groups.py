"""Browser grouping is a normal-session feature, not a browsing profile."""
from pathlib import Path
import shutil
import subprocess
import pytest

SRC = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"


def test_group_names_and_atomic_restore(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    fixture = tmp_path / "GroupTest.java"
    fixture.write_text('''
package com.asterion.control;
import java.util.*;
class GroupTest {
    static void same(Object actual,Object expected){
        if(!Objects.equals(actual,expected))throw new AssertionError(actual+" != "+expected);
    }
    public static void main(String[] args){
        same(BrowserTabGroups.validName("  Études  "),"Études");
        same(BrowserTabGroups.validName("E\\u0301tudes"),"Études");
        same(BrowserTabGroups.validName(" "),null);
        same(BrowserTabGroups.validName("bad\\nname"),null);
        same(BrowserTabGroups.validName("a".repeat(61)),null);
        same(BrowserTabGroups.validName("旅行"),"旅行");
        same(BrowserTabGroups.existingName("études",List.of("Études")),"Études");
        same(BrowserTabGroups.restore(List.of("Work","","work","旅行"),4),List.of("Work","","Work","旅行"));
        same(BrowserTabGroups.restore(List.of("Work",""),3),null);
        same(BrowserTabGroups.restore(List.of("Work",19,"旅行"),3),null);
        same(BrowserTabGroups.restore(List.of("Work","\\n","旅行"),3),null);
        same(BrowserTabGroups.restore(List.of(),0),List.of());
    }
}
''', encoding="utf-8")
    subprocess.run([javac, "-encoding", "UTF-8", "-d", tmp_path, SRC / "BrowserTabGroups.java", fixture], check=True, timeout=30)
    subprocess.run([java, "-cp", tmp_path, "com.asterion.control.GroupTest"], check=True, timeout=15)


def test_group_metadata_remains_isolated_and_follows_owned_tab():
    source = (SRC / "BrowserActivity.java").read_text(encoding="utf-8")
    persist = source[source.index("private void persistTabs()"):source.index("private int normalActiveIndex()")]
    assert "if(tab.privateProfile==null)" in persist
    assert "groups.put(tab.group)" in persist
    assert '.putString("regular_groups",groups.toString())' in persist
    assert persist.index("groups.put(tab.group)") < persist.index("browserPrefs.edit()")
    save = source[source.index("@Override protected void onSaveInstanceState("):source.index("@Override protected void onDestroy()")]
    assert "if(tab.privateProfile==null)" in save and "groups.add(tab.group)" in save
    assert "child.group=tab.group" in source and "replacement.group=tab.group" in source
    assert "tabs.contains(item)&&!namedIdentity(item)&&(item.privateProfile!=null)==privateMode" in source
    assert "if(tab.privateProfile!=null)return;" in source[source.index("private void restoreTabGroups("):]
    assert "if(!namedIdentity(tab)&&(tab.privateProfile!=null)==privateMode&&tab.group.equals(group))" in source
