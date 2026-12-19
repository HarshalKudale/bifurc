"""python -m unittest scripts/test_update_manifest.py"""

import json
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "update_manifest.py")
SUMS = (
    "aa" * 32 + "  Bifurc-0.6.5-win-x64.zip\n"
    + "bb" * 32 + "  Bifurc-0.6.5-mac-arm64.dmg\n"
    + "cc" * 32 + "  Bifurc-0.6.5-UNSIGNED-for-store-upload.msix\n"
    + "dd" * 32 + "  SHA256SUMS-Linux.txt\n"
)
SIZES = {"Bifurc-0.6.5-win-x64.zip": 10, "Bifurc-0.6.5-mac-arm64.dmg": 20}


def run(*args):
    return subprocess.run([sys.executable, SCRIPT, *args], capture_output=True, text=True)


class UpdateManifest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.manifest = os.path.join(self.dir.name, "stable.json")
        self.sums = os.path.join(self.dir.name, "SHA256SUMS.txt")
        self.sizes = os.path.join(self.dir.name, "sizes.json")
        open(self.sums, "w").write(SUMS)
        json.dump(SIZES, open(self.sizes, "w"))

    def tearDown(self):
        self.dir.cleanup()

    def release(self, *extra):
        return run("release", "--manifest", self.manifest, "--version", "0.6.5", "--tag", "v0.6.5",
                   "--checksums", self.sums, "--sizes", self.sizes, "--date", "2026-11-02", *extra)

    def test_a_release_gets_github_urls_and_only_installable_files(self):
        done = self.release("--summary", "Everything is open")
        self.assertEqual(done.returncode, 0, done.stderr)
        manifest = json.load(open(self.manifest))
        self.assertEqual(manifest["schema"], 1)
        packages = manifest["releases"][0]["packages"]
        self.assertEqual(sorted(packages), ["dmg-arm64", "zip-x64"])
        self.assertEqual(
            packages["zip-x64"],
            {
                "url": "https://github.com/Bifurc/bifurc/releases/download/v0.6.5/Bifurc-0.6.5-win-x64.zip",
                "sha256": "aa" * 32,
                "size": 10,
            },
        )
        self.assertEqual(manifest["releases"][0]["notesUrl"], "https://github.com/Bifurc/bifurc/releases/tag/v0.6.5")

    def test_channels_are_recorded_only_for_a_published_release(self):
        self.assertNotEqual(run("channel", "--manifest", self.manifest, "--channel", "store", "--version", "0.6.5").returncode, 0)
        self.release()
        for channel in ("store", "winget"):
            self.assertEqual(run("channel", "--manifest", self.manifest, "--channel", channel, "--version", "0.6.5").returncode, 0)
        self.assertEqual(json.load(open(self.manifest))["channels"], {"store": "0.6.5", "winget": "0.6.5"})

    def test_a_file_without_a_size_is_refused(self):
        json.dump({}, open(self.sizes, "w"))
        self.assertNotEqual(self.release().returncode, 0)


if __name__ == "__main__":
    unittest.main()
