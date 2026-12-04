"""Bounded, passive Windows telemetry. No driver installation or elevation.

Only existing OS/provider measurements are published. ACPI zones are not
CPU core temperatures; battery wear is not a battery safety assessment.
"""
from __future__ import annotations

import base64
import copy
import json
import math
import re
import subprocess
import tempfile
import threading
import time
import xml.etree.ElementTree as ET
from pathlib import Path

# One process, one sample, no stress tests, no new privileged sensor drivers.
# Each record is printed separately so earlier successful providers survive
# a later provider timeout. Do not publish raw process names or battery IDs.
_QUERY = r"""
$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
function Q($key,$ns,$class,$props,$filter='') {
  try {
    $queryParams=@{Namespace=$ns;ClassName=$class;OperationTimeoutSec=2;ErrorAction='Stop'}
    if($filter){$queryParams.Filter=$filter}
    $rows=@(Get-CimInstance @queryParams | Select-Object -Property $props)
    [pscustomobject]@{key=$key;ok=$true;rows=$rows}|ConvertTo-Json -Depth 4 -Compress
    return
  } catch {
    [pscustomobject]@{key=$key;ok=$false;rows=@();error=$_.Exception.GetType().Name}|ConvertTo-Json -Compress
  }
}
Q 'full' 'root/wmi' 'BatteryFullChargedCapacity' @('InstanceName','FullChargedCapacity')
Q 'cycle' 'root/wmi' 'BatteryCycleCount' @('InstanceName','CycleCount')
Q 'status' 'root/wmi' 'BatteryStatus' @('InstanceName','Voltage','RemainingCapacity','ChargeRate','DischargeRate','Charging','Discharging','Critical')
Q 'design' 'root/wmi' 'BatteryStaticData' @('InstanceName','DesignedCapacity','Capabilities')
Q 'gpu' 'root/cimv2' 'Win32_VideoController' @('Name','DriverVersion','Status')
Q 'battery_temperature' 'root/wmi' 'BatteryTemperature' @('InstanceName','Temperature')
Q 'acpi' 'root/wmi' 'MSAcpi_ThermalZoneTemperature' @('InstanceName','CurrentTemperature','CriticalTripPoint')
Q 'hardware_temperature' 'root/LibreHardwareMonitor' 'Sensor' @('Name','Identifier','SensorType','Value') "SensorType='Temperature'"
Q 'gpu_engines' 'root/cimv2' 'Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine' @('Name','UtilizationPercentage')
try {
  $rows=@((Get-Counter -Counter '\GPU Engine(*)\Utilization Percentage' -MaxSamples 1 -ErrorAction Stop).CounterSamples |
    Select-Object InstanceName,CookedValue,Status)
  [pscustomobject]@{key='gpu_counter';ok=$true;rows=$rows}|ConvertTo-Json -Depth 4 -Compress
} catch {
  [pscustomobject]@{key='gpu_counter';ok=$false;rows=@();error=$_.Exception.GetType().Name}|ConvertTo-Json -Compress
}
"""
_KEYS = ("full", "cycle", "status", "design", "gpu", "battery_temperature",
         "acpi", "hardware_temperature", "gpu_engines", "gpu_counter")
_NO_WINDOW = getattr(subprocess, "CREATE_NO_WINDOW", 0)
_LOCK = threading.Lock()
_CACHE = None
_CACHE_AT = 0.0
_REPORT_CACHE = None
_REPORT_AT = 0.0
CACHE_SECONDS = 30
REPORT_CACHE_SECONDS = 600


def _number(value, low=0, high=4294967294):
    if isinstance(value, bool):
        return None
    try:
        n = float(value)
    except (ValueError, TypeError, OverflowError):
        return None
    return n if math.isfinite(n) and low <= n <= high else None


def _capacity(value):
    return _number(value, 1)


def _kelvin_tenths(value):
    n = _number(value, 1)
    if n is None:
        return None
    return _number(round(n / 10 - 273.15, 2), -80, 200)


def _rows(records, key):
    record = records.get(key, {})
    rows = record.get("rows", [])
    return [r for r in rows if isinstance(r, dict)] if record.get("ok") and isinstance(rows, list) else []


def parse_records(output):
    """Ignore non-JSON output and an incomplete final line after timeout."""
    if isinstance(output, bytes):
        output = output.decode("utf-8-sig", "replace")
    records = {}
    for line in (output or "").splitlines():
        try:
            row = json.loads(line.lstrip("\ufeff"))
        except (ValueError, TypeError):
            continue
        if isinstance(row, dict) and row.get("key") in _KEYS:
            records[row["key"]] = row
    return records


def parse_battery_report(xml_bytes):
    """Read installed-battery metrics only; never export serials or history."""
    root = ET.fromstring(xml_bytes)
    packs = []
    for group in root.iter():
        if group.tag.rsplit("}", 1)[-1] != "Batteries":
            continue
        for battery in group:
            if battery.tag.rsplit("}", 1)[-1] != "Battery":
                continue
            fields = {e.tag.rsplit("}", 1)[-1]: e.text for e in battery}
            packs.append({
                "design_capacity_mwh": _capacity(fields.get("DesignCapacity")),
                "full_charge_capacity_mwh": _capacity(fields.get("FullChargeCapacity")),
                "cycle_count": _number(fields.get("CycleCount"), 1),
                "source": "powercfg_batteryreport",
            })
    return packs


def _report():
    global _REPORT_CACHE, _REPORT_AT
    now = time.monotonic()
    if _REPORT_CACHE is not None and now - _REPORT_AT < REPORT_CACHE_SECONDS:
        return copy.deepcopy(_REPORT_CACHE)
    result = {"status": "unavailable", "packs": [], "sampled_at": time.time()}
    try:
        # Windows generates its existing diagnostic report in a private temp
        # directory; no report is retained or uploaded.
        with tempfile.TemporaryDirectory(prefix="asterion-health-") as tmp:
            path = Path(tmp) / "battery.xml"
            cp = subprocess.run(
                ["powercfg.exe", "/batteryreport", "/xml", "/output", str(path)],
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                timeout=3.5, check=False, creationflags=_NO_WINDOW)
            if cp.returncode == 0 and path.is_file() and path.stat().st_size <= 16_000_000:
                result["packs"] = parse_battery_report(path.read_bytes())
                result["status"] = "ok" if result["packs"] else "no_data"
            else:
                result["status"] = "query_failed"
    except subprocess.TimeoutExpired:
        result["status"] = "timeout"
    except (OSError, ValueError, ET.ParseError):
        result["status"] = "query_failed"
    _REPORT_CACHE, _REPORT_AT = result, time.monotonic()
    return copy.deepcopy(result)


def _battery_packs(records, report):
    groups = {}
    for key in ("design", "full", "cycle", "status", "battery_temperature"):
        for row in _rows(records, key):
            instance = row.get("InstanceName")
            if isinstance(instance, str) and instance:
                groups.setdefault(instance.casefold(), {})[key] = row
    packs = []
    for instance, group in sorted(groups.items()):
        design, full = group.get("design", {}), group.get("full", {})
        status = group.get("status", {})
        capabilities = _number(design.get("Capabilities"))
        # ACPI Windows batteries report absolute energy; explicitly relative
        # capacity providers must never be treated as mWh/mW.
        relative = capabilities is not None and bool(int(capabilities) & 0x40000000)
        absolute = not relative and (capabilities is not None or instance.startswith("acpi\\"))
        pack = {
            "design_capacity_mwh": _capacity(design.get("DesignedCapacity")) if absolute else None,
            "full_charge_capacity_mwh": _capacity(full.get("FullChargedCapacity")) if absolute else None,
            "remaining_capacity_mwh": _number(status.get("RemainingCapacity")) if absolute else None,
            "cycle_count": _number(group.get("cycle", {}).get("CycleCount"), 1),
            "voltage_v": _number(status.get("Voltage"), 1, 100000),
            "charge_w": _number(status.get("ChargeRate")) if absolute else None,
            "discharge_w": _number(status.get("DischargeRate")) if absolute else None,
            "temperature_celsius": _kelvin_tenths(group.get("battery_temperature", {}).get("Temperature")),
            "charging": status.get("Charging") if isinstance(status.get("Charging"), bool) else None,
            "discharging": status.get("Discharging") if isinstance(status.get("Discharging"), bool) else None,
            "critical": status.get("Critical") if isinstance(status.get("Critical"), bool) else None,
            "capacity_units": "mWh" if absolute else "unverified",
            "source": "windows_battery_wmi",
        }
        for k in ("voltage_v", "charge_w", "discharge_w"):
            if pack[k] is not None:
                pack[k] = round(pack[k] / 1000, 3)
        packs.append(pack)
    reported = report.get("packs", [])
    # Report lacks the WMI instance key. Join only an unambiguous single pack;
    # never assume that the order of multiple battery providers matches.
    if not packs:
        packs = copy.deepcopy(reported)
        for pack in packs:
            pack["report_sampled_at"] = report.get("sampled_at")
    elif len(packs) == len(reported) == 1:
        pack = packs[0]
        used = []
        for field in ("design_capacity_mwh", "full_charge_capacity_mwh", "cycle_count"):
            if pack.get(field) is None and reported[0].get(field) is not None:
                pack[field] = reported[0][field]
                used.append(field)
        if used:
            pack["report_fallback_fields"] = used
            pack["report_sampled_at"] = report.get("sampled_at")
    for index, pack in enumerate(packs):
        pack["index"] = index
        d, f = pack.get("design_capacity_mwh"), pack.get("full_charge_capacity_mwh")
        pack["health_percent"] = round(f / d * 100, 1) if d and f else None
    return packs


_ENGINE = re.compile(r"^(?:pid_\d+_)?(luid_[^ ]+?_phys_\d+_eng_\d+)(?:_engtype_.*)?$", re.I)


def _gpu_utilization(rows, source):
    engines = {}
    for row in rows:
        if source == "windows_pdh":
            if _number(row.get("Status"), 0, 1) is None:
                continue
            name, value = row.get("InstanceName"), row.get("CookedValue")
        else:
            name, value = row.get("Name"), row.get("UtilizationPercentage")
        match = _ENGINE.fullmatch(name) if isinstance(name, str) else None
        value = _number(value, 0, 100)
        if match and value is not None:
            key = match.group(1).lower()
            engines[key] = engines.get(key, 0) + value
    if not engines:
        return None
    return {"utilization_percent": round(min(100, max(engines.values())), 2),
            "utilization_method": "busiest_physical_engine",
            "utilization_source": source, "engine_count": len(engines)}


def normalize_snapshot(records, report=None, sampled_at=None):
    report = report or {"status": "not_requested", "packs": []}
    packs = _battery_packs(records, report)
    sensors = []
    for row in _rows(records, "acpi"):
        temp = _kelvin_tenths(row.get("CurrentTemperature"))
        if temp is not None:
            sensors.append({"group": "acpi_zone", "label": str(row.get("InstanceName") or "ACPI zone"),
                            "celsius": temp, "high": None,
                            "critical": _kelvin_tenths(row.get("CriticalTripPoint")),
                            "source": "windows_acpi"})
    for row in _rows(records, "hardware_temperature"):
        if row.get("SensorType") != "Temperature":
            continue
        temp = _number(row.get("Value"), -80, 200)
        identifier = str(row.get("Identifier") or "")
        if temp is not None:
            group = identifier.strip("/").split("/")[0].lower() or "hardware_sensor"
            sensors.append({"group": group, "label": str(row.get("Name") or group),
                            "celsius": temp, "high": None, "critical": None,
                            "source": "existing_librehardwaremonitor_wmi"})
    for pack in packs:
        if pack.get("temperature_celsius") is not None:
            sensors.append({"group": "battery", "label": "Battery " + str(pack["index"] + 1),
                            "celsius": pack["temperature_celsius"], "high": None, "critical": None,
                            "source": "windows_battery_wmi"})
    adapters = [{"name": str(row["Name"]), "driver_version": row.get("DriverVersion"),
                 "status": row.get("Status")} for row in _rows(records, "gpu") if row.get("Name")]
    util = (_gpu_utilization(_rows(records, "gpu_engines"), "windows_gpu_wmi")
            or _gpu_utilization(_rows(records, "gpu_counter"), "windows_pdh") or {})
    gpu_temps = [s for s in sensors if s["group"].startswith("gpu")]
    providers = {}
    for key in _KEYS:
        if key not in records:
            providers[key] = "not_sampled"
        elif not records[key].get("ok"):
            providers[key] = "query_failed"
        else:
            providers[key] = "ok" if _rows(records, key) else "no_data"
    providers["battery_report"] = report.get("status", "not_requested")
    gpu = {"available": bool(adapters or util or gpu_temps), "adapters": adapters,
           "utilization_percent": None, "utilization_available": bool(util),
           "temperatures": gpu_temps, "temperature_available": bool(gpu_temps), **util}
    if not gpu["available"]:
        gpu["reason"] = "No GPU telemetry or inventory exposed"
    return {"sampled_at": sampled_at, "battery_packs": packs,
            "battery_report_packs": report.get("packs", []) if len(report.get("packs", [])) > 1 else [],
            "thermals": {"available": bool(sensors), "sensors": sensors, "thermal_pressure": "unknown"},
            "gpu": gpu, "providers": providers}


def collect_windows_health():
    """Cache one bounded sample; return partial results instead of blocking concurrent reads."""
    global _CACHE, _CACHE_AT
    now = time.monotonic()
    if _CACHE is not None and now - _CACHE_AT < CACHE_SECONDS:
        return copy.deepcopy(_CACHE)
    if not _LOCK.acquire(blocking=False):
        result = copy.deepcopy(_CACHE) if _CACHE is not None else normalize_snapshot({})
        result["stale"] = True
        result["refresh_in_progress"] = True
        return result
    try:
        now = time.monotonic()
        if _CACHE is not None and now - _CACHE_AT < CACHE_SECONDS:
            return copy.deepcopy(_CACHE)
        sampled_at = time.time()
        encoded = base64.b64encode(_QUERY.encode("utf-16-le")).decode("ascii")
        output = b""
        state = "complete"
        try:
            cp = subprocess.run(["powershell.exe", "-NoProfile", "-NonInteractive",
                                 "-EncodedCommand", encoded],
                                capture_output=True, timeout=6, check=False,
                                creationflags=_NO_WINDOW)
            output = cp.stdout
            if cp.returncode:
                state = "partial"
        except subprocess.TimeoutExpired as exc:
            output, state = exc.stdout or b"", "timeout_partial"
        except OSError:
            state = "unavailable"
        records = parse_records(output)
        preliminary = _battery_packs(records, {})
        need_report = not preliminary or any(p.get("design_capacity_mwh") is None
                                             or p.get("full_charge_capacity_mwh") is None
                                             for p in preliminary)
        result = normalize_snapshot(records, _report() if need_report else None, sampled_at)
        result["collection_status"] = state
        _CACHE, _CACHE_AT = result, time.monotonic()
        return copy.deepcopy(result)
    finally:
        _LOCK.release()
