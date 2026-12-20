import importlib.util
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location("build_package", Path(__file__).with_name("build.py"))
build = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(build)


class PackageContract(unittest.TestCase):
    def test_destination_policy_rejects_legacy_engine_and_global_configuration(self):
        self.assertTrue(build.approved_file("usr/share/borno/guide/fonts/Bornomala-Regular.ttf"))
        self.assertTrue(build.approved_file(build.MODULE))
        self.assertTrue(build.approved_file("usr/share/doc/borno-ibus/corresponding-source.zip"))
        for forbidden in sorted(build.LEGACY_PATHS | {
            "DEBIAN/preinst", "DEBIAN/postinst", "DEBIAN/prerm", "etc/profile.d/borno.sh",
            "usr/share/glib-2.0/schemas/borno.gschema.override",
            "usr/share/fonts/truetype/Bornomala-Regular.ttf", "usr/bin/ibus",
            "usr/lib/x86_64-linux-gnu/gtk-4.0/4.0.0/immodules/giomodule.cache",
        }):
            with self.subTest(forbidden=forbidden):
                self.assertFalse(build.approved_file(forbidden))

    def test_direct_module_has_exported_gio_symbols_and_no_ibus_link(self):
        from subprocess import CompletedProcess
        head = b"  Type:                              DYN (Shared object file)\n"
        linked = b"(NEEDED) Shared library: [libgtk-4.so.1]\n"
        exports = (
            b"   26: 0000000000003660    88 FUNC    GLOBAL DEFAULT   12 g_io_module_load\n"
            b"   27: 00000000000036c0     1 FUNC    GLOBAL DEFAULT   12 g_io_module_unload\n"
            b"   28: 00000000000036d0    42 FUNC    GLOBAL DEFAULT   12 g_io_module_query\n"
        )
        for needed, symbols, error in (
            (linked, exports, None),
            (linked + b"(NEEDED) Shared library: [libibus-1.0.so.5]\n", exports, "must not link to IBus"),
            (linked, exports.replace(b" 12 g_io_module_query", b"UND g_io_module_query"), "g_io_module_query"),
            (b"", exports, "native GTK4 shared library"),
        ):
            answers = [CompletedProcess([], 0, data) for data in (head, needed, symbols)]
            with patch.object(build, "validate_elf"), patch.object(build, "run", side_effect=answers):
                if error:
                    with self.assertRaisesRegex(ValueError, error):
                        build.validate_module(Path("fixture.so"))
                else:
                    build.validate_module(Path("fixture.so"))

    def test_source_archive_rejects_private_and_escaping_paths(self):
        for member in ["crates/borno-core/src/lib.rs", "companion/style.css", "LICENSE"]:
            self.assertTrue(build.safe_git_member(member))
        for member in ["/etc/passwd", "../../unsafe", ".git/config", "build/app", "target/release/borno", ".env", "data/.env.local"]:
            self.assertFalse(build.safe_git_member(member))

    def test_missing_or_known_incompatible_terms_block_combined_packaging(self):
        with tempfile.TemporaryDirectory() as tmp:
            source = Path(tmp)
            with self.assertRaisesRegex(ValueError, "Missing verified root LICENSE"):
                build.license_policy(source)
            build.write(source / "LICENSE", "GNU GENERAL PUBLIC LICENSE\nVersion 3")
            for legacy in build.LEGACY_AVRO_FILES:
                build.write(source / legacy, "fixture")
                with self.assertRaisesRegex(ValueError, "Retired Avro rule material"):
                    build.license_policy(source)
                (source / legacy).unlink()
            (source / build.LEGACY_IBUS_SOURCE).mkdir(parents=True)
            with self.assertRaisesRegex(ValueError, "retired IBus runtime"):
                build.license_policy(source)
            (source / build.LEGACY_IBUS_SOURCE).rmdir()
            with self.assertRaisesRegex(ValueError, "Pinned MIT Avro source or license"):
                build.license_policy(source)
            repo = Path(__file__).resolve().parents[2]
            for rel in [Path(build.AVRO_DATA) / name for name in build.AVRO_ASSETS] + [Path(build.AVRO_TABLE)]:
                build.write(source / rel, (repo / rel).read_bytes())
            self.assertEqual(build.license_policy(source), source / "LICENSE")
            extra = source / build.AVRO_DATA / "unreviewed.bin"
            build.write(extra, b"fixture")
            with self.assertRaisesRegex(ValueError, "only approved MIT files"):
                build.license_policy(source)
            extra.unlink()
            with (source / build.AVRO_TABLE).open("ab") as handle:
                handle.write(b"modified")
            with self.assertRaisesRegex(ValueError, "Generated Avro table"):
                build.license_policy(source)
            build.write(source / build.AVRO_TABLE, (repo / build.AVRO_TABLE).read_bytes())
            with (source / build.AVRO_DATA / "rules_source.go").open("ab") as handle:
                handle.write(b"modified")
            with self.assertRaisesRegex(ValueError, "rules_source.go"):
                build.license_policy(source)

    def test_package_keeps_upgrade_identity_and_never_depends_on_ibus(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build.write(root / build.MODULE, "fixture GTK4 shared library")
            build.write(root / build.GUIDE, "fixture Guide")
            build.controls(root, "0.2.0~preview4")
            self.assertEqual(sorted(f.name for f in (root / "DEBIAN").iterdir()), ["control", "md5sums"])
            control = (root / "DEBIAN/control").read_text()
            for text in ["Package: borno-ibus", "Architecture: amd64", "libgtk-4-1", "gir1.2-gtk-4.0", "Version: 0.2.0~preview4"]:
                self.assertIn(text, control)
            deps = next(line for line in control.splitlines() if line.startswith("Depends:"))
            self.assertNotIn("ibus", deps)
            rows = (root / "DEBIAN/md5sums").read_text().splitlines()
            self.assertEqual([r.split("  ", 1)[1] for r in rows], sorted((build.MODULE, build.GUIDE)))


if __name__ == "__main__":
    unittest.main()
