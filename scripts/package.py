#!/usr/bin/env python3
"""Deterministic packaging with a reviewed source allowlist. Python 3.9+."""
import argparse
import hashlib
from pathlib import Path
import re
import stat
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parent.parent
DEST = ROOT / 'dist'
VERSION = re.search(r'(?m)^version = "([^"]+)"', (ROOT/'Cargo.toml').read_text(encoding='utf-8'))[1]
TARGETS = ('linux-x64', 'linux-arm64', 'macos-x64', 'macos-arm64', 'windows-x64')
DOCS = ['LICENSE', 'README.md', 'README.en.md', 'THIRD_PARTY_NOTICES.txt', 'AGENTS.md',
        '.agents/skills/rhythm-market/SKILL.md', 'docs/接口.md', 'docs/USAGE.md', 'docs/GITHUB.md', 'docs/readme-preview.png', 'CONTRIBUTING.md',
        'tracks/.gitkeep', 'tools/.gitkeep']
PREFIX = 'RhythmMarket-v'+VERSION+'-'

def require(value, reason):
    if not value:
        raise SystemExit(reason)

def source_paths():
    paths = (ROOT/'scripts/sources.txt').read_text(encoding='utf-8').splitlines()
    require(len(paths)==len(set(paths)) and set(DOCS).issubset(paths), 'Check scripts/sources.txt')
    for entry in paths:
        name=Path(entry)
        path=ROOT/name
        require(not name.is_absolute() and '..' not in name.parts and path.is_file()
                and not path.is_symlink() and path.resolve()==path, 'Bad source path '+entry)
        if name.suffix.lower() in ('.html','.json'):
            require(entry in ('assets/index.html','assets/share.html','src/ffmpeg-pins.json') or
                    (entry.startswith('ios/Assets.xcassets/') and name.name=='Contents.json'),entry)
        require(name.suffix.lower() not in {'.wav','.ogg','.mp3','.flac','.aac','.m4a','.webm','.aiff','.aif','.mp4',
                '.opus','.exe','.dll','.dylib','.zip','.mobileprovision','.p12','.ipa','.pem','.key','.env','.whl'},entry)
        if name.parts[0] in ('tools','tracks'):
            require(name.name=='.gitkeep',entry)
        if name.suffix!='.png':
            data=path.read_bytes()
            require(b'\x00' not in data and b'/workspace/' + b'scratch/' not in data and b'/home/' + b'agent/' not in data,entry)
            require(not re.search(rb'-----BEGIN (?:RSA |OPENSSH |EC )?PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9]{36,}',data),entry)
    for file in ('install.ps1','install.sh','README.md','README.en.md','先读我.txt','THIRD_PARTY_NOTICES.txt'):
        require(VERSION in (ROOT/file).read_text(encoding='utf-8'), 'Version mismatch in '+file)
    return paths

def check(staged=False):
    listed=set(source_paths())
    if staged:
        tracked=subprocess.check_output(['git','ls-files','-z'],cwd=ROOT).decode('utf-8')
        actual=set(tracked.rstrip('\0').split('\0'))
        require(actual==listed,'Review tracked files vs. allowlist: '+str(sorted(actual^listed)))
    print('Checked',len(listed),'source entries for v'+VERSION)

def portable(name,data):
    if name.endswith(('.cmd','.ps1')):
        return data.replace(b'\r\n',b'\n').replace(b'\n',b'\r\n')
    return data

def make(target, binary):
    files=source_paths()
    top='rhythm-market' if target=='Source' else 'RhythmMarket'
    if target=='Source':
        entries={name:ROOT/name for name in files}
    else:
        win=target=='windows-x64'
        name='rhythm-market.exe' if win else 'rhythm-market'
        extras=(['install.ps1','先读我.txt']+[n for n in files if n.endswith('.cmd')]) if win else ['install.sh']
        entries={n:ROOT/n for n in DOCS+extras}
        entries[name]=binary or ROOT/'target'/'release'/name
        data=entries[name].read_bytes()
        if win:
            require(data[:2]==b'MZ' and data[int.from_bytes(data[60:64],'little'):][:6]==b'PE\0\0\x64\x86','Expected x64 PE')
        elif target.startswith('linux'):
            require(data[:5]==b'\x7fELF\x02' and int.from_bytes(data[18:20],'little')==(183 if target.endswith('arm64') else 62),'Expected matching ELF')
        else:
            require(data[:4]==bytes.fromhex('cffaedfe') and int.from_bytes(data[4:8],'little')==(0x100000c if target.endswith('arm64') else 0x1000007),'Expected matching Mach-O')
        require(b'__FULL__' in data and b'__NOTES__' in data and VERSION.encode() in data,'Wrong executable')
    DEST.mkdir(exist_ok=True)
    output=DEST/(PREFIX+target+'.zip')
    with zipfile.ZipFile(output,'w') as z:
        for name,path in sorted(entries.items()):
            meta=zipfile.ZipInfo(top+'/'+name,(2026,1,1,0,0,0))
            meta.create_system=3
            mode=0o755 if name in ('install.sh','rhythm-market','rhythm-market.exe') else 0o644
            meta.external_attr=(stat.S_IFREG|mode)<<16
            z.writestr(meta,portable(name,path.read_bytes()),compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
    with zipfile.ZipFile(output) as z:
        require(z.testzip() is None and len(z.namelist())==len(entries),'Archive failure')
    print(output.name,output.stat().st_size)

def checksums():
    names=[PREFIX+target+'.zip' for target in (*TARGETS,'Source')]
    lines=[]
    for name in sorted(names):
        path=DEST/name
        require(path.is_file() and not path.is_symlink(),'Missing asset '+name)
        with zipfile.ZipFile(path) as z:
            require(z.testzip() is None,name)
        lines.append(hashlib.sha256(path.read_bytes()).hexdigest()+'  '+name)
    (DEST/'SHA256SUMS.txt').write_bytes(('\n'.join(lines)+'\n').encode('ascii'))
    print('Verified',len(names),'release ZIPs')

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('command',choices=['check','source','checksums',*TARGETS])
    p.add_argument('--tracked',action='store_true',help='Compare the Git index with the release manifest.')
    p.add_argument('--binary',type=Path)
    a=p.parse_args()
    if a.command=='check':check(a.tracked)
    elif a.command=='checksums':checksums()
    else:make('Source' if a.command=='source' else a.command,a.binary)
