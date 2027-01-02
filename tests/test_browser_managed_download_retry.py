"""Execute the direct-download retry eligibility with unfamiliar source URLs."""
from pathlib import Path
import tempfile
import subprocess

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_public_recoverable_retry_policy():
    with tempfile.TemporaryDirectory() as output:
        source=Path(output)/"RetryProof.java"
        source.write_text(r"""package com.asterion.control;
class RetryProof {
  static int checks;
  static void check(boolean ok){if(!ok)throw new AssertionError(checks);checks++;}
  public static void main(String[] args) {
    for(int reason:new int[]{408,429,500,502,503,504,1004,1008})
      check(BrowserManagedDownloadRetry.recoverable(reason));
    for(int reason:new int[]{401,403,404,1000,1001,1002,1006,1007,1009})
      check(!BrowserManagedDownloadRetry.recoverable(reason));
    check(BrowserManagedDownloadRetry.publicSource("https://files.example/a%20b.zip","files.example"));
    check(BrowserManagedDownloadRetry.publicSource("http://files.example/a.zip","files.example"));
    check(!BrowserManagedDownloadRetry.publicSource("https://else.example/a.zip","files.example"));
    check(!BrowserManagedDownloadRetry.publicSource("https://files.example/a.zip?token=secret","files.example"));
    check(!BrowserManagedDownloadRetry.publicSource("https://files.example/a.zip?id=42","files.example"));
    check(!BrowserManagedDownloadRetry.publicSource("https://files.example/login/download","files.example"));
    check(!BrowserManagedDownloadRetry.publicSource("https://files.example/a.zip#fragment","files.example"));
    check(!BrowserManagedDownloadRetry.publicSource("https://user:pass@files.example/a.zip","files.example"));
    check(BrowserManagedDownloadRetry.newFilename("../a.zip","123").equals(".._a-retry-123.zip"));
    check(BrowserManagedDownloadRetry.newFilename("file.pdf","123").equals("file-retry-123.pdf"));
    check(!BrowserManagedDownloadRetry.newFilename("file.pdf","123").equals("file.pdf"));
    System.out.println(checks+" retry policy checks passed");
  }
}""")
        subprocess.run(["javac","-d",output,str(source),
            *(str(SRC/f"{name}.java") for name in ("BrowserManagedDownloadRetry","BrowserNavigationPolicy","TorAddressPolicy","TorRoutePolicy"))],check=True)
        subprocess.run(["java","-cp",output,"com.asterion.control.RetryProof"],check=True)
