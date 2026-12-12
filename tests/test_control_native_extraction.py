"""WP09 manifest contract and inert AAPT output only; no APK, SDK or signer."""
from pathlib import Path
import re
import sys
import unittest
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import control_native_delivery as delivery

ANDROID = "http://schemas.android.com/apk/res/android"


class NativeExtractionTest(unittest.TestCase):
    def test_only_native_staging_requests_the_imported_extraction_contract(self):
        dependency = ElementTree.parse(ROOT / "shared/asterion-files/native/android/AndroidManifest.xml")
        host = ElementTree.parse(ROOT / "android/app/src/main/AndroidManifest.xml")
        attr = "{" + ANDROID + "}"
        self.assertEqual(dependency.find("application").get(attr + "extractNativeLibs"), "true")
        libraries = lambda doc: {(n.get(attr + "name"), n.get(attr + "required"))
                                 for n in doc.findall("application/uses-native-library")}
        self.assertEqual(libraries(dependency), {("libcdsprpc.so", "false"), ("libadsprpc.so", "false")})
        self.assertLessEqual(libraries(dependency), libraries(host))
        # AGP, rather than a global application attribute, controls extraction.
        self.assertIsNone(host.find("application").get(attr + "extractNativeLibs"))
        gradle = (ROOT / "android/app/build.gradle").read_text()
        self.assertEqual(len(re.findall(r"\buseLegacyPackaging\s*=", gradle)), 1)
        self.assertRegex(gradle, r"jniLibs\s*\{[^{}]*if\s*\(nativeDelivery != null\)\s*"
                                 r"\{?\s*useLegacyPackaging\s*=\s*true\b")

    @staticmethod
    def tree(aapt2=False):
        ns = ANDROID if aapt2 else "android"
        yes, no = ("true", "false") if aapt2 else ("(type 0x12)0xffffffff", "(type 0x12)0x0")
        lines = [f"N: android={ANDROID}", "  E: manifest (line=1)", "    E: application (line=9)",
                 f"      A: {ns}:extractNativeLibs(0x010104ea)={yes}"]
        for name in ("libcdsprpc.so", "libadsprpc.so"):
            lines += ["      E: uses-native-library (line=10)",
                      f'        A: {ns}:name(0x01010003)="{name}" (Raw: "{name}")',
                      f"        A: {ns}:required(0x0101028e)={no}"]
        return "\n".join(lines)

    def test_aapt_and_aapt2_tree_and_arguments(self):
        for name, second in (("aapt", False), ("aapt2.exe", True)):
            args = ["dump", "xmltree", "inert.apk"] + (["--file"] if second else []) + ["AndroidManifest.xml"]
            self.assertEqual(delivery.manifest_dump_args(name, "inert.apk"), args)
            delivery.verify_native_manifest_tree(self.tree(second))

    def test_no_inference_from_missing_false_nested_or_duplicate_flags(self):
        tree = self.tree()
        flag = tree.splitlines()[3]
        for change in ("", flag.replace("0xffffffff", "0x0"), flag + "\n" + flag,
                       "      E: activity\n  " + flag,
                       flag.replace("0xffffffff", '0x0 (Raw: "true")'),
                       flag.replace("android:", "other:")):
            with self.subTest(change=change), self.assertRaises(ValueError):
                delivery.verify_native_manifest_tree(tree.replace(flag, change))

    def test_fastrpc_must_be_optional_and_directly_under_application(self):
        tree = self.tree(True)
        for changed in (tree.replace("libcdsprpc.so", "libadsprpc.so"),
                        tree.replace("=false", "=true", 1),
                        tree.replace("E: uses-native-library", "E: uses-library", 1),
                        tree.replace("E: uses-native-library", "E: activity\n        E: uses-native-library", 1)):
            with self.subTest(tree=changed), self.assertRaises(ValueError):
                delivery.verify_native_manifest_tree(changed)
