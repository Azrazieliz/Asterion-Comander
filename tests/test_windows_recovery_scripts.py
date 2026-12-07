"""Parse and execute actual recovery policy in a fresh PowerShell process.

No scheduled tasks, network endpoints, credentials or live Windows jobs touched.
Windows CI must have Windows PowerShell; non-Windows can use pwsh if available.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
PS = shutil.which("powershell.exe") or shutil.which("pwsh")
RECOVERY = (
    "control_worker_address.ps1",
    "control_repair_evidence.ps1",
    "control_repair_watchdog.ps1",
    "install_control_repair_watchdog.ps1",
    "control_full_repair.ps1",
    "control_finalize_restart.ps1",
    "restart_control_worker.ps1",
    "reload_native_wss_after_idle_20261119.ps1",
)


def run_ps(tmp_path, source):
    if not PS:
        if os.name == "nt":
            pytest.fail("Windows recovery scripts require a real PowerShell parser")
        pytest.skip("PowerShell unavailable on this non-Windows test host")
    runner = tmp_path / "probe.ps1"
    runner.write_text("$ErrorActionPreference='Stop'\n" + source, encoding="utf-8")
    result = subprocess.run(
        [PS, "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass",
         "-File", str(runner)], cwd=ROOT, capture_output=True, text=True, timeout=30
    )
    assert result.returncode == 0, result.stdout + result.stderr
    return result.stdout


@pytest.mark.parametrize("name", RECOVERY)
def test_actual_powershell_parser(tmp_path, name):
    path = str(SCRIPTS / name).replace("'", "''")
    output = run_ps(tmp_path, f"""
$tokens=$null;$errors=$null
[void][System.Management.Automation.Language.Parser]::ParseFile('{path}',[ref]$tokens,[ref]$errors)
if(@($errors).Count){{throw ($errors|Out-String)}}
Write-Output 'PARSE_OK'
""")
    assert "PARSE_OK" in output


def test_only_current_canonical_local_address_gets_bearer(tmp_path):
    helper = str(SCRIPTS / "control_worker_address.ps1").replace("'", "''")
    output = run_ps(tmp_path, f". '{helper}'\n" + r"""
$script:requests=0
$script:identity='Asterion Control'
$script:fail=$false
function Get-NetIPAddress {
    param($AddressFamily,$IPAddress,$ErrorAction)
    if($IPAddress -eq '192.168.10.8'){
        [pscustomobject]@{IPAddress=$IPAddress;AddressState='Preferred'}
    }
}
function Invoke-RestMethod {
    param($Uri,$Headers,$MaximumRedirection,$TimeoutSec,$ErrorAction)
    $script:requests++
    if($Uri -cne 'http://192.168.10.8:8911/api/v1/health'){throw 'Wrong target'}
    if($MaximumRedirection -ne 0 -or $Headers.Authorization -ne ('Bearer '+('x'*32))){
        throw 'Credential scope or redirect guard missing'
    }
    if($script:fail){throw 'Offline'}
    [pscustomobject]@{ok=$true;app=$script:identity}
}
$secret='x'*32
foreach($url in @('http://192.168.10.9:8911','http://192.168.010.8:8911',
    'http://8.8.8.8:8911','http://192.168.10.8:8911/path',
    'http://192.168.10.8:8911@elsewhere','http://0.0.0.0:8911')){
    if(Test-ControlWorkerHealth $url $secret){throw 'Invalid target accepted'}
}
if($script:requests -ne 0){throw 'Invalid endpoint was contacted'}
if(Test-ControlWorkerHealth 'http://192.168.10.8:8911' 'short'){throw 'Short bearer accepted'}
if($script:requests -ne 0){throw 'Invalid authorization contacted target'}
if(-not(Test-ControlWorkerHealth 'http://192.168.10.8:8911' $secret)){throw 'Healthy local endpoint refused'}
$script:identity='Other app'
if(Test-ControlWorkerHealth 'http://192.168.10.8:8911' $secret){throw 'Wrong service accepted'}
$script:identity='Asterion Control';$script:fail=$true
if(Test-ControlWorkerHealth 'http://192.168.10.8:8911' $secret){throw 'Offline accepted'}
if($script:requests -ne 3){throw 'Unexpected request count'}
Write-Output 'LOCAL_SCOPE_VERIFIED'
""")
    assert "LOCAL_SCOPE_VERIFIED" in output


def test_watchdog_installer_requires_battery_independent_nonoverlapping_task():
    text = (SCRIPTS / "install_control_repair_watchdog.ps1").read_text("utf-8")
    assert text.index("Parser]::ParseFile") < text.index("schtasks.exe /Create")
    assert "$settings.DisallowStartIfOnBatteries=$false" in text
    assert "$settings.StopIfGoingOnBatteries=$false" in text
    assert "$settings.MultipleInstances=2" in text
    assert "[int]$observed.Settings.MultipleInstances -ne 2" in text


def test_recovery_distinguishes_operational_link_from_missing_cellular_or_video(tmp_path):
    helper = str(SCRIPTS / "control_repair_evidence.ps1").replace("'", "''")
    output = run_ps(tmp_path, f". '{helper}'\n" + r"""
$p=[pscustomobject]@{paired=$true;reachable=$true;transport='private_lan';info=[pscustomobject]@{ok=$true;accessible=$true;capture=$false}}
$r=Resolve-ControlRepairOutcome $true $p $null $null
if($r.phase -ne 'permission_required' -or $r.ok -or $r.steps.control_link -ne 'roundtrip_verified'){throw 'Verified Wi-Fi incorrectly reported unavailable'}
$p.info.capture=$true
$r=Resolve-ControlRepairOutcome $true $p $null $null
if($r.phase -ne 'link_verified' -or $r.ok -or $r.steps.live_video -ne 'capture_active_frame_unverified'){throw 'Capture flag falsely verified'}
$w=[pscustomobject]@{verified=$true;transport='native_wss'}
$s=[pscustomobject]@{capture_authorized=$true;frame_verification=[pscustomobject]@{verified=$true;transport='private_lan';width=320;height=240}}
$r=Resolve-ControlRepairOutcome $true $p $w $s
if($r.phase -ne 'verified' -or -not $r.ok){throw 'Verified components rejected'}
$p.transport='unknown'
$r=Resolve-ControlRepairOutcome $true $p $null $s
if($r.phase -ne 'partial' -or $r.ok){throw 'Unobserved transport accepted'}
$p.transport='private_lan';$p.reachable=$false
$r=Resolve-ControlRepairOutcome $true $p $w $s
if($r.phase -ne 'partial' -or $r.ok -or $r.steps.control_link -ne 'unreachable'){throw 'Unreachable phone accepted'}
Write-Output 'OUTCOME_POLICY_VERIFIED'
""")
    assert "OUTCOME_POLICY_VERIFIED" in output
