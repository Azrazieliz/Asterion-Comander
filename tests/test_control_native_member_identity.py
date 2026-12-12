"""Metadata only: no ZIP, payload, Android tooling or signature is created."""
from pathlib import Path
import sys
from types import SimpleNamespace
import unittest
from unittest.mock import Mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import control_native_delivery as delivery


class NativeMemberIdentityTest(unittest.TestCase):
    note = "assets/notes/readme.txt"

    def metadata(self, *names):
        archive = Mock(spec_set=["infolist", "namelist", "open"])
        archive.infolist.return_value = [SimpleNamespace(filename=n, orig_filename=n) for n in names]
        archive.namelist.return_value = list(names)
        archive.open.side_effect = AssertionError("stop before payload access")
        return archive

    def rejected(self, archive):
        with self.assertRaises(ValueError):
            delivery.verify_native_members(archive, [{"path": self.note}])
        archive.open.assert_not_called()

    def test_duplicates_anywhere_are_rejected_before_member_reads(self):
        for names in ((self.note, self.note), (self.note, "notes.txt", "notes.txt"),
                      ("assets/", "assets/", self.note)):
            with self.subTest(names=names):
                self.rejected(self.metadata(*names))

    def test_aliases_and_file_directory_conflicts_are_not_unique_inputs(self):
        for names in ((self.note, "assets/./notes/readme.txt"), (self.note, "assets//notes/readme.txt"),
                      (self.note, "assets\\notes\\readme.txt"), (self.note, "assets/notes"),
                      (self.note, "notes", "notes/"), (self.note, "C:/notes.txt")):
            for order in (names, names[::-1]):
                with self.subTest(order=order):
                    self.rejected(self.metadata(*order))
        archive = self.metadata(self.note)
        archive.infolist.return_value[0].orig_filename = "different.txt"
        self.rejected(archive)

    def test_missing_expected_record_is_not_a_name_lookup(self):
        self.rejected(self.metadata("assets/notes/other.txt"))

    def test_unambiguous_metadata_selects_the_exact_checked_record(self):
        archive = self.metadata("assets/", self.note, "assets/notes/", "notes.txt")
        with self.assertRaisesRegex(AssertionError, "stop before payload"):
            delivery.verify_native_members(archive, [{"path": self.note}])
        self.assertIs(archive.open.call_args.args[0], archive.infolist.return_value[1])
