"""Exercise an actual release archive with a temporary two-frequency calibration signal."""
import json
import math
from pathlib import Path
import os
import struct
import subprocess
import sys
import tempfile
import wave
import zipfile

def main(archive):
    with tempfile.TemporaryDirectory() as tmp:
        folder=Path(tmp)/'demo space'
        with zipfile.ZipFile(archive) as z:
            z.extractall(folder)
        base=folder/'RhythmMarket'
        app=base/('rhythm-market.exe' if os.name=='nt' else 'rhythm-market')
        app.chmod(0o755)
        def run(*args):
            return json.loads(subprocess.check_output([str(app),*args],cwd=base,timeout=90))
        assert run('doctor')['ok']
        assert run('setup','--offline')['local']['client_changed'] is False
        overlay=json.loads((base/'deepseek-local.json').read_text(encoding='utf-8'))[0]['insert'][0]['config']
        assert overlay['args'][:2]==['serve','--root'] and overlay['transport']=='stdio'
        audio=base/'tracks'/'示例 signal.wav'
        with wave.open(str(audio),'wb') as wav:
            wav.setparams((1,2,16000,0,'NONE','not compressed'))
            wav.writeframes(b''.join(struct.pack('<h',int(13000*math.sin(2*math.pi*(300 if i//6400%2 else 520)*i/16000))) for i in range(96000)))
        report=run('generate',str(audio),'--chat-zip','--iphone-project','--no-cache')
        assert report['sharing']=='未开启' and report['points']>1
        game=Path(report['game']).read_bytes()
        with zipfile.ZipFile(report['share_file']) as z:
            assert set(z.namelist())=={'README.txt','PLAY.html'} and z.read('PLAY.html')==game
        with zipfile.ZipFile(report['iphone_project_file']) as z:
            assert len(z.namelist())==8 and z.read('RhythmMarket/Game.html')==game
            if sys.platform=='darwin':
                z.extractall(folder/'iOS')
                subprocess.run(['xcodebuild','-quiet','-project','RhythmMarket.xcodeproj','-target','RhythmMarket',
                                '-sdk','iphonesimulator','-configuration','Debug','CODE_SIGNING_ALLOWED=NO','build'],
                               cwd=folder/'iOS'/'RhythmMarket',check=True,timeout=300)
        print('Release archive passed offline export checks.')

if __name__=='__main__':
    main(Path(sys.argv[1]).resolve())
