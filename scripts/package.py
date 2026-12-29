"""Package the tested download and verify the exact files used by the website."""
import hashlib
import re
import shutil
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAKER = ROOT / "dist/web/RhythmMarket-Offline-Maker.html"
OUT = ROOT / "release"


def main():
    version = re.search(r'^version = "([0-9.]+)"', (ROOT / 'web/Cargo.toml').read_text(), re.M)[1]
    source = MAKER.read_bytes()
    assert b'data-offline>' in source and f'v{version}'.encode() in source
    assert b'connect-src \'none\'' in source and b'id="wasm"' in source
    assert b'id="downloadMaker"' not in source and b'id="trackFull">' not in source
    OUT.mkdir(exist_ok=True)
    copy = OUT / MAKER.name
    shutil.copyfile(MAKER, copy)
    archive = OUT / f'RhythmMarket-v{version}-Offline.zip'
    with zipfile.ZipFile(archive, 'w') as z:
        for file in [copy, ROOT/'docs/START.txt', ROOT/'LICENSE']:
            info = zipfile.ZipInfo(file.name, date_time=(2026, 1, 1, 0, 0, 0))
            info.external_attr = 0o100644 << 16
            z.writestr(info, file.read_bytes(), compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    with zipfile.ZipFile(archive) as z:
        assert z.testzip() is None
        assert z.namelist() == [copy.name, 'START.txt', 'LICENSE']
        assert z.read(copy.name) == source
    checks = ''.join(f'{hashlib.sha256(f.read_bytes()).hexdigest()}  {f.name}\n' for f in [copy, archive])
    (OUT/'SHA256SUMS.txt').write_bytes(checks.encode())
    print(checks)


if __name__ == '__main__':
    main()
