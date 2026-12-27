// Deterministic simulated media events. A real-device test is still needed for iOS.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const {join} = require('node:path');
const LocalMusic = vm.runInNewContext(
  fs.readFileSync(join(__dirname, '../assets/local-music.js'), 'utf8')+'\nLocalMusic',
  {Blob,URL,Error,atob,setTimeout,clearTimeout}
);
class Track extends EventTarget {
  constructor(){super();this.load();this.calls=0}
  load(){this.paused=true;this.currentTime=0;this.error=null}
  pause(){this.paused=true}
  play(){
    this.calls++;
    if(this.reason)return Promise.reject(new DOMException('unavailable',this.reason));
    if(this.stalled)return new Promise(r=>{this.done=r});
    this.paused=false;
    return Promise.resolve();
  }
}
async function test(){
  const a=new Track(),music=new LocalMusic(a,k=>k==='clip'?'Ag==':'AQ==',true);
  music.attach('full');
  assert.equal(a.src,'data:audio/mpeg;base64,AQ==');assert.equal(a.calls,0);
  const task=music.play('full',0,1);
  assert.equal(a.calls,1);await task;
  music.cancel();assert(a.paused);
  a.reason='NotAllowedError';
  await assert.rejects(music.play('full',7.5,1.5));
  assert.equal(music.retry,false);
  a.reason='NotSupportedError';
  await assert.rejects(music.play('full',7.5,1.5));
  a.reason=null;await music.play('full',7.5,1.5);
  assert.match(a.src,/^blob:/);assert.equal(a.currentTime,7.5);assert.equal(a.playbackRate,1.5);
  music.cancel();a.stalled=true;
  await assert.rejects(music.play('clip',0,1,10),/timed out/);
  a.done();assert(a.paused);
  let waiting=music.play('clip',0,1);
  assert.equal(a.src,'data:audio/mpeg;base64,Ag==');
  music.cancel();await assert.rejects(waiting,/interrupted/);a.done();
  waiting=music.play('clip',2,1);
  a.dispatchEvent(new Event('error'));await assert.rejects(waiting);
  a.stalled=false;await music.play('clip',2,.5);assert.equal(a.currentTime,2);
  assert.equal(a.playbackRate,.5);music.cancel();
  URL.revokeObjectURL(a.src);
  console.log('Local playback, tap, interrupted startup, retry, timeout, clip and seek tests passed.');
}
test().catch(e=>{console.error(e);process.exitCode=1});
