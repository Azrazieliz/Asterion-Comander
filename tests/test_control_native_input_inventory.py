"""Native input pinning must bind all owned executable templates and learned assets."""
import importlib.util
import pathlib
import subprocess
import tempfile
import unittest
ROOT=pathlib.Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location("identity",ROOT/"scripts/verify_control_native_identity.py")
identity=importlib.util.module_from_spec(spec);spec.loader.exec_module(identity)
class NativeOwnedInventoryTest(unittest.TestCase):
    def test_exact_inventory_includes_runtime_templates_and_native_language_assets(self):
        r=identity.source_identity(ROOT);paths={x["path"] for x in r["inputs"]}
        for rel in [
            "native/control-intelligence/src/cognition/engineering/graph_workspace.js",
            "native/control-intelligence/src/cognition/engineering/graph_workspace.css",
            "native/control-intelligence/src/cognition/engineering/graph_recurrence_session.py",
            "native/control-intelligence/assets/visual/original-narrative-encoder.f32",
            "native/control-language-structure/src/lib.rs",
        ]:
            self.assertIn(rel,paths)
        self.assertTrue(any(x.startswith("native/control-language-structure/assets/") for x in paths))
        self.assertEqual(r["controlNativeInputs"]["schema"],"asterion.control.native-inputs/2")
    def test_mutation_of_embedded_non_rust_input_changes_hash(self):
        with tempfile.TemporaryDirectory() as name:
            root=pathlib.Path(name)
            files=[
                "native/control-intelligence/src/fixture.rs","native/control-intelligence/src/fixture.js","native/control-intelligence/assets/model.f32",
                "native/control-intelligence/build.rs","native/control-intelligence/Cargo.toml","native/control-intelligence/Cargo.lock","native/control-intelligence/wp09-integration.json",
                "native/control-language-structure/src/lib.rs","native/control-language-structure/assets/model.bin","native/control-language-structure/Cargo.toml","native/control-language-structure/Cargo.lock",
                "docs/control-native-intelligence/OWNER_REQUIREMENTS.md","docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md","shared/asterion-files/source"
            ]
            for name in files:
                f=root/name;f.parent.mkdir(parents=True,exist_ok=True);f.write_bytes(b"original")
            subprocess.run(["git","init","-q",str(root)],check=True)
            subprocess.run(["git","-C",str(root),"add","."],check=True)
            subprocess.run(["git","-C",str(root),"-c","user.name=Test","-c","user.email=test@example.invalid","commit","-qm","fixture"],check=True)
            before=identity.source_identity(root)["controlNativeInputs"]["sha256"]
            for name in [files[1],files[2],files[8]]:
                f=root/name;f.write_bytes(b"changed")
                self.assertNotEqual(before,identity.source_identity(root)["controlNativeInputs"]["sha256"])
                f.write_bytes(b"original")
                self.assertEqual(before,identity.source_identity(root)["controlNativeInputs"]["sha256"])
if __name__=="__main__":unittest.main()
