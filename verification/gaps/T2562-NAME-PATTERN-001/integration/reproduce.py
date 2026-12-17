"""Offline synthetic interaction controls through the unchanged public native API."""
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parent
subprocess.run(
    ["c++", "-std=c++17", str(root.parent / "native.cpp"),
     *subprocess.check_output(["pkg-config", "--cflags", "--libs", "modsecurity"], text=True).split(),
     "-o", "/tmp/t2562-integration-native"], check=True)
uri = "/garden?garden_pear=1&bed=Moss&garden_plum=2&bed=Fern&garden_pear=3"
parts = (
    '--garden\r\nContent-Disposition: form-data; name="garden_rose"\r\n\r\n4\r\n'
    '--garden\r\nContent-Disposition: form-data; name="garden_lily"\r\n\r\n5\r\n'
    '--garden\r\nContent-Disposition: form-data; name="garden_rose"\r\n\r\n6\r\n'
    '--garden--\r\n'
)
for label, content_type, body in [
    ("form", "application/x-www-form-urlencoded", "garden_rose=4&garden_lily=5&garden_rose=6"),
    ("multipart", "multipart/form-data; boundary=garden", parts),
]:
    result = subprocess.run(
        ["/tmp/t2562-integration-native", str(root / "garden.conf"), uri, content_type, body],
        capture_output=True, text=True, check=True)
    if result.stderr:
        raise RuntimeError("Unexpected reference stderr; inspect locally before retaining")
    (root / f"{label}.native.txt").write_text(result.stdout)

result = subprocess.run(
    ["/tmp/t2562-integration-native", str(root / "minimal.conf"), "/garden",
     "application/x-www-form-urlencoded", "garden_rose=4&garden_lily=5&garden_rose=6"],
    capture_output=True, text=True, check=True)
if result.stderr:
    raise RuntimeError("Unexpected reference stderr; inspect locally before retaining")
(root / "minimal.native.txt").write_text(result.stdout)
