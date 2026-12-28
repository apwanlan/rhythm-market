"""Build a single self-contained maker for static hosting or offline use."""
import base64
import html
import json
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
ASSETS = ROOT / 'assets'
OUT = ROOT / 'dist' / 'web'


def b64(raw):
    return base64.b64encode(raw).decode('ascii')


def read(path):
    return path.read_text(encoding='utf-8')


def asset(name):
    return read(ASSETS / name)


def player():
    parts = [asset(name + '.js') for name in ('engine', 'market', 'scene', 'verdict', 'finale')]
    play = asset('play.js')
    assert play.count("track=$('song')") == 1
    parts.extend([read(HERE/'transport.js'), play.replace("track=$('song')", "track=new BrowserTrack()")])
    code = '\n'.join('<script>\n'+s+'\n</script>' for s in parts)
    css = asset('style.css').replace('__COVER__', 'data:image/png;base64,'+b64((ASSETS/'splash.png').read_bytes()))
    tmpl = asset('index.html').replace('market.svg', 'data:image/svg+xml;base64,'+b64((ASSETS/'market.svg').read_bytes()))
    tmpl = tmpl.replace('__LICENSE__', html.escape(asset('engine-license.txt')))
    tmpl = tmpl.replace('__CSS__',css).replace('__SCRIPTS__',code).replace('__CLIP__','')
    assert set(re.findall(r'__([A-Z]+)__', tmpl)) == {'NOTES','BEATS','CONFIG','NAME','ARTIST','FULL'}
    return tmpl


def notices():
    # Reuse the notices already audited for the desktop release, by exact version.
    text = read(ROOT/'THIRD_PARTY_NOTICES.txt')
    locked = re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"',read(HERE/'Cargo.lock'))
    sections = re.split(r'(?m)(?=^--- [^\n]+ v\d)',text)
    result = [read(ROOT/'LICENSE')]
    for name, version in locked:
        if name in ('rhythm-market-web', 'autocfg'):  # autocfg only runs on the build host
            continue
        key = f'--- {name} v{version} ---'
        matches = [s.strip() for s in sections if s.startswith(key)]
        if len(matches) != 1:
            raise ValueError(f'Review the notice for {key}')
        result.extend(matches)
    return '\n\n'.join(result)


def main():
    target = 'wasm32-unknown-unknown'
    cmd = ['cargo','build','--locked','--release','--target',target,'--manifest-path',str(HERE/'Cargo.toml'),
           '--target-dir',str(HERE/'target')]
    subprocess.run(cmd, cwd=ROOT, check=True)
    wasm = (HERE/'target'/target/'release'/'rhythm_market_web.wasm').read_bytes()
    data = dict(WASM=b64(wasm), PLAYER=b64(player().encode()), ICON=b64((ASSETS/'market.svg').read_bytes()),
                WORKER=read(HERE/'worker.js'), STYLE=read(HERE/'style.css'), ART=read(HERE/'art.js'),
                MAIN=read(HERE/'main.js'), NOTICES=html.escape(notices()),
                GUIDE=json.dumps(asset('packet-guide.txt'),ensure_ascii=False).replace('<',r'\u003c'))
    index = re.sub(r'@@([A-Z]+)@@',lambda m:data[m[1]],read(HERE/'index.html.in'))
    OUT.mkdir(parents=True,exist_ok=True)
    path = OUT/'index.html'
    path.write_bytes(index.encode())
    (OUT/'.nojekyll').write_bytes(b'')
    print(f'{path.name}   {path.stat().st_size:,} bytes   WebAssembly {len(wasm):,} bytes')


if __name__ == '__main__':
    main()
