/* Both sources come from the file itself. Play always starts inside a user gesture. */
'use strict';
class LocalMusic {
  constructor(element,read,apple=/iPhone|iPad|iPod/.test(navigator.userAgent) ||
      (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints>1)){
    this.audio=element;this.read=read;this.dataFirst=apple;
    this.key='';this.objectURL='';this.retry=false;this.request=null;
  }
  // Only keep one Blob URL. Some local WKWebViews can play data: but not blob:,
  // and some file viewers behave the other way around.
  attach(key){
    if(key===this.key&&!this.retry&&!this.audio.error)return;
    if(key===this.key && (this.retry||this.audio.error))this.dataFirst=!this.dataFirst;
    this.cancel();
    const bytes=this.read(key).trim();
    if(!bytes)throw Error('No embedded recording');
    const previous=this.objectURL;
    this.objectURL='';this.retry=false;this.key='';
    let src='';
    if(!this.dataFirst){
      try{
        const decoded=atob(bytes),raw=new Uint8Array(decoded.length);
        for(let i=0;i<decoded.length;i++)raw[i]=decoded.charCodeAt(i);
        src=this.objectURL=URL.createObjectURL(new Blob([raw],{type:'audio/mpeg'}));
      }catch(_){this.dataFirst=true}
    }
    this.audio.src=src||'data:audio/mpeg;base64,'+bytes;
    if(previous)URL.revokeObjectURL(previous);
    this.audio.load();
    this.key=key;
  }
  cancel(){
    if(this.request)this.request(new Error('Playback interrupted'));
    this.audio.pause();
  }
  play(key,position,speed,limit=9000){
    this.attach(key);
    const a=this.audio;
    if(Math.abs(a.currentTime-position)>.001)a.currentTime=position;
    a.preservesPitch=true;
    a.playbackRate=speed;
    return new Promise((resolve,reject)=>{
      let done=false;
      const finish=err=>{
        if(done)return;
        done=true;clearTimeout(timer);
        a.removeEventListener('error',failed);this.request=null;
        if(err){a.pause();reject(err)}else resolve();
      };
      const failed=err=>{
        if(done)return;
        // A permission denial needs a fresh gesture, not a different decoder.
        this.retry=err?.name!=='NotAllowedError' && err?.name!=='AbortError';
        finish(err instanceof Error?err:new Error('Audio unavailable'));
      };
      this.request=finish;
      const timer=setTimeout(()=>failed(new Error('Playback timed out')),limit);
      a.addEventListener('error',failed);
      try{
        // No awaits, preflight requests or decoding promises before play().
        Promise.resolve(a.play()).then(()=>finish(),failed);
      }catch(err){failed(err)}
    });
  }
}
