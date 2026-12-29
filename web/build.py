"""Build a single self-contained maker for static hosting or offline use."""
import base64
import html
import json
import os
import shlex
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
    # Require a notice matching each exact dependency version.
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


def build_env():
    # Remap local build directories in Rust panic messages embedded in Wasm.
    env = os.environ.copy()
    if 'CARGO_ENCODED_RUSTFLAGS' in env:
        flags = env['CARGO_ENCODED_RUSTFLAGS'].split(chr(31))
    else:
        flags = shlex.split(env.pop('RUSTFLAGS', ''))
    dirs = [(Path(env.get('CARGO_HOME', Path.home()/'.cargo')), 'cargo'),
            (Path(env.get('RUSTUP_HOME', Path.home()/'.rustup')), 'rustup'),
            (ROOT, 'rhythm-market')]
    flags.extend(f'--remap-path-prefix={base.resolve()}={alias}' for base, alias in dirs)
    env['CARGO_ENCODED_RUSTFLAGS'] = chr(31).join(flags)
    return env


def main():
    target = 'wasm32-unknown-unknown'
    cmd = ['cargo','build','--locked','--release','--target',target,'--manifest-path',str(HERE/'Cargo.toml'),
           '--target-dir',str(HERE/'target')]
    subprocess.run(cmd, cwd=ROOT, env=build_env(), check=True)
    wasm = (HERE/'target'/target/'release'/'rhythm_market_web.wasm').read_bytes()
    version = re.search(r'^version = "([0-9.]+)"', read(HERE/'Cargo.toml'), re.M)[1]
    data = dict(VERSION=version, WASM=b64(wasm), PLAYER=b64(player().encode()), ICON=b64((ASSETS/'market.svg').read_bytes()),
                WORKER=read(HERE/'worker.js'), STYLE=read(HERE/'style.css'), ART=read(HERE/'art.js'),
                MAIN=read(HERE/'main.js'), NOTICES=html.escape(notices()),
                GUIDE=json.dumps(asset('packet-guide.txt'),ensure_ascii=False).replace('<',r'\u003c'))
    template = read(HERE/'index.html.in')
    OUT.mkdir(parents=True, exist_ok=True)
    for local, name in ((False, 'index.html'), (True, 'RhythmMarket-Offline-Maker.html')):
        page = dict(data,
                    LINKS='' if local else read(HERE/'online-links.html'),
                    MODE=' data-offline' if local else '',
                    LABEL='离线制作器' if local else '音游制作器')
        index = re.sub(r'@@([A-Z]+)@@', lambda m: page[m[1]], template)
        path = OUT/name
        path.write_bytes(index.encode())
        print(f'{name}   {path.stat().st_size:,} bytes   WebAssembly {len(wasm):,} bytes')
    (OUT/'.nojekyll').write_bytes(b'')


if __name__ == '__main__':
    main()
