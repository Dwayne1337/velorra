import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class DebugLaunch(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "uses executable shell fixtures")
    def test_launch_uses_the_checked_file_even_when_path_has_a_namesake(self):
        tool = Path(__file__).resolve().parents[1] / "tools" / "velorra-debug.py"
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            (root / "bin").mkdir()
            for folder, name in [(root, "local"), (root / "bin", "other")]:
                app = folder / "app"
                app.write_text(
                    "#!/bin/sh\n"
                    f'''echo '{{"pid":1,"name":"{name}"}}' > "$VELORRA_DEBUG_DIR/state.json"\n'''
                )
                app.chmod(0o700)
            result = subprocess.run(
                [sys.executable, str(tool), "launch", "--bin", "./app", "--dir", "state"],
                cwd=work, env={**os.environ, "PATH": str(root / "bin")},
                text=True, capture_output=True, check=True,
            )
            self.assertEqual(json.loads(result.stdout)["state"]["name"], "local")
