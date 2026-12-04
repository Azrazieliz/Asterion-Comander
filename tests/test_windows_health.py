"""Native Windows health normalization tests; no hardware or driver required."""
import unittest
from unittest.mock import patch
from asterion_remote import windows_health as health


def record(*rows):
    return {"ok": True, "rows": list(rows)}


class WindowsHealthTest(unittest.TestCase):
    def test_observed_acpi_battery_and_report_fallback(self):
        instance = "ACPI\\PNP0C0A\\0_0"
        records = {
            "design": {"ok": False, "rows": []},
            "full": record({"InstanceName": instance, "FullChargedCapacity": 38610}),
            "cycle": record({"InstanceName": instance, "CycleCount": 294}),
            "status": record({"InstanceName": instance, "Voltage": 15382,
                "RemainingCapacity": 24480, "ChargeRate": 0, "DischargeRate": 10859,
                "Charging": False, "Discharging": True}),
            "battery_temperature": record(),
        }
        report = {"status": "ok", "sampled_at": 123.0, "packs": [{
            "design_capacity_mwh": 46000, "full_charge_capacity_mwh": 38610,
            "cycle_count": 294, "source": "powercfg_batteryreport"}]}
        result = health.normalize_snapshot(records, report, 456.0)
        pack = result["battery_packs"][0]
        self.assertEqual(pack["health_percent"], 83.9)
        self.assertEqual(pack["cycle_count"], 294)
        self.assertEqual(pack["voltage_v"], 15.382)
        self.assertEqual(pack["discharge_w"], 10.859)
        self.assertEqual(pack["charge_w"], 0)
        self.assertEqual(pack["report_fallback_fields"], ["design_capacity_mwh"])
        self.assertEqual(pack["report_sampled_at"], 123.0)
        self.assertIsNone(pack["temperature_celsius"])
        self.assertFalse(result["thermals"]["available"])
        self.assertNotIn("InstanceName", pack)

    def test_acpi_is_not_cpu_temperature(self):
        result = health.normalize_snapshot({
            "acpi": record({"InstanceName": "TZ01", "CurrentTemperature": 3132,
                            "CriticalTripPoint": 3732}),
            "hardware_temperature": record(
                {"Name": "Core", "Identifier": "/intelcpu/0/temperature/0",
                 "SensorType": "Temperature", "Value": 45.0},
                {"Name": "GPU", "Identifier": "/gpu-intel/0/temperature/0",
                 "SensorType": "Temperature", "Value": 51.0},
                {"Name": "Missing", "Identifier": "/gpu-intel/0/temperature/1",
                 "SensorType": "Temperature", "Value": None}),
        })
        sensors = result["thermals"]["sensors"]
        self.assertEqual(sensors[0]["group"], "acpi_zone")
        self.assertAlmostEqual(sensors[0]["celsius"], 40.05)
        self.assertEqual(result["thermals"]["thermal_pressure"], "unknown")
        self.assertEqual(len(result["gpu"]["temperatures"]), 1)
        self.assertEqual(result["gpu"]["temperatures"][0]["celsius"], 51.0)

    def test_gpu_fallback_aggregates_physical_engines_not_all_processes(self):
        def row(pid, engine, kind, value, status=0):
            return {"InstanceName": f"pid_{pid}_luid_0x0_0x1_phys_0_eng_{engine}_engtype_{kind}",
                    "CookedValue": value, "Status": status}
        result = health.normalize_snapshot({
            "gpu": record({"Name": "Intel UHD Graphics", "Status": "OK"}),
            "gpu_engines": {"ok": False, "rows": []},
            "gpu_counter": record(row(1, 0, "3d", 30), row(2, 0, "3d", 45),
                                  row(2, 1, "", 50), row(3, 0, "3d", 99, 99)),
        })
        self.assertEqual(result["gpu"]["utilization_percent"], 75)
        self.assertEqual(result["gpu"]["engine_count"], 2)
        self.assertEqual(result["gpu"]["utilization_source"], "windows_pdh")
        self.assertFalse(result["gpu"]["temperature_available"])

    def test_zero_counter_and_unavailable_counter_are_different(self):
        idle = {"Name": "pid_1_luid_0x0_0x1_phys_0_eng_0_engtype_3D",
                "UtilizationPercentage": 0}
        self.assertEqual(health.normalize_snapshot({"gpu_engines": record(idle)})["gpu"]["utilization_percent"], 0)
        missing = health.normalize_snapshot({"gpu": record({"Name": "Intel"})})
        self.assertIsNone(missing["gpu"]["utilization_percent"])
        self.assertFalse(missing["gpu"]["utilization_available"])

    def test_relative_unknown_capacities_not_mislabeled(self):
        instance = "ACPI\\TEST"
        result = health.normalize_snapshot({
            "design": record({"InstanceName": instance, "Capabilities": 0x40000000,
                              "DesignedCapacity": 100}),
            "full": record({"InstanceName": instance, "FullChargedCapacity": 80}),
            "cycle": record({"InstanceName": instance, "CycleCount": 0}),
            "status": record({"InstanceName": instance, "Voltage": 4294967295,
                              "ChargeRate": 4294967295}),
        })
        pack = result["battery_packs"][0]
        self.assertIsNone(pack["design_capacity_mwh"])
        self.assertIsNone(pack["full_charge_capacity_mwh"])
        self.assertIsNone(pack["cycle_count"])
        self.assertIsNone(pack["voltage_v"])
        self.assertIsNone(pack["health_percent"])

    def test_report_only_parses_installed_battery_fields(self):
        xml = b'''<BatteryReport xmlns="urn:example"><Batteries><Battery>
        <Id>private</Id><DesignCapacity>46000</DesignCapacity>
        <FullChargeCapacity>38610</FullChargeCapacity><CycleCount>294</CycleCount>
        </Battery></Batteries><History><FullChargeCapacity>99999</FullChargeCapacity>
        </History></BatteryReport>'''
        packs = health.parse_battery_report(xml)
        self.assertEqual(packs[0]["design_capacity_mwh"], 46000)
        self.assertNotIn("Id", packs[0])
        self.assertEqual(len(packs), 1)
        self.assertEqual(health.normalize_snapshot({}, {"status": "ok", "packs": packs})
                         ["battery_packs"][0]["health_percent"], 83.9)

    def test_multiple_battery_sources_not_joined_by_position(self):
        records = {"full": record({"InstanceName": "ACPI\\A", "FullChargedCapacity": 10000},
                                  {"InstanceName": "ACPI\\B", "FullChargedCapacity": 20000})}
        report = {"status": "ok", "packs": [{"design_capacity_mwh": 30000},
                                            {"design_capacity_mwh": 25000}]}
        result = health.normalize_snapshot(records, report)
        self.assertEqual(len(result["battery_packs"]), 2)
        self.assertTrue(all(p["health_percent"] is None for p in result["battery_packs"]))
        self.assertEqual(len(result["battery_report_packs"]), 2)

    def test_partial_json_keeps_successful_rows(self):
        records = health.parse_records(b'{"key":"full","ok":true,"rows":[]}\nnot JSON\n{"key":')
        self.assertEqual(set(records), {"full"})
        result = health.normalize_snapshot(records)
        self.assertEqual(result["providers"]["full"], "no_data")
        self.assertEqual(result["providers"]["acpi"], "not_sampled")

    def test_cached_reads_do_not_launch_new_sensor_process(self):
        saved = {"sampled_at": 1.0, "gpu": {"available": False}}
        with patch.object(health, "_CACHE", saved), patch.object(health, "_CACHE_AT", 10), \
             patch.object(health.time, "monotonic", return_value=11), \
             patch.object(health.subprocess, "run") as process:
            result = health.collect_windows_health()
            process.assert_not_called()
            self.assertEqual(result, saved)
            result["gpu"]["available"] = True
            self.assertFalse(saved["gpu"]["available"])


if __name__ == "__main__":
    unittest.main()
