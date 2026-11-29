"""Trusted JVM behavior for the reviewed project recall defect."""
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "android/app/src/main/java/com/asterion/control/AssistantMemorySearch.java"
LEGACY = ROOT / "tests/java/com/asterion/control/AssistantMemorySearchTest.java"


def test_japanese_retrieval_retains_exact_source(tmp_path):
    source = tmp_path / "RecallProbe.java"
    source.write_text("""package com.asterion.control;
final class RecallProbe {
    public static void main(String[] args) {
        AssistantMemorySearch query = new AssistantMemorySearch("木曜に利用できる倉庫を教えて");
        String original = "木曜は倉庫Ｂが休館。木曜は倉庫Ａを利用できます。";
        query.add("older", "Logistics", "資料", original, 100, true);
        query.add("newer", "Logistics", "資料", "火曜日の貨物便の予定", 200, true);
        String result = query.render();
        if (!result.contains("Memory ID: older") || !result.contains(original)
            || result.contains("Memory ID: newer")) {
            throw new AssertionError("Japanese recall failed to find its original, relevant excerpt");
        }
    }
}
""", encoding="utf-8")
    subprocess.run(["javac", "-encoding", "UTF-8", "-d", str(tmp_path), str(JAVA), str(LEGACY), str(source)],
                   check=True, timeout=30)
    subprocess.run(["java", "-cp", str(tmp_path), "com.asterion.control.AssistantMemorySearchTest"],
                   check=True, timeout=25)
    subprocess.run(["java", "-cp", str(tmp_path), "com.asterion.control.RecallProbe"],
                   check=True, timeout=25)
