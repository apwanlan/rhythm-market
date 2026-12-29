'use strict';
(() => {
  const el = id => document.getElementById(id);
  const maxBytes = 50000000, maxSeconds = 360, sampleRate = 16000;
  const fileHelp = '请选择浏览器可以解码的音频，建议使用 MP3 或 WAV。';
  const utf8 = new TextEncoder();
  const bytesFrom64 = text => {
    const raw = atob(text), view = new Uint8Array(raw.length);
    for (let i=0; i<view.length; i++) view[i] = raw.charCodeAt(i);
    return view;
  };
  const time = v => Math.floor(v/60) + ':' + String(Math.floor(v%60)).padStart(2,'0');
  let epoch = 0, stopWork, game, exportURL, resultFile, template;
  const show = (id,text='') => {
    el(id).textContent=text;
    el(id).hidden=!text;
  };
  function state(name) {
    for (const key of ['empty','busy','done']) el(key).hidden = name!==key;
    el('box').dataset.view=name;
    el('box').classList.remove('drop');
    el('note').classList.toggle('long', name==='done');
    el('note').textContent=name==='done'
      ? '文件含完整原音频和元数据，分享前请确认有传播权限。'
      : '音乐仅在本机处理，不会上传';
    show('problem');show('message');
  }
  function progress(p, label) {
    el('meter').value = p;
    el('percent').textContent = p+'%';
    if (label!==el('progressText').textContent) el('progressText').textContent=label;
  }
  function clear() {
    epoch++;
    stopWork?.();
    if (exportURL) URL.revokeObjectURL(exportURL);
    exportURL = resultFile = game = null;
    el('save').removeAttribute('href');
    el('pending').textContent=el('song').textContent=el('facts').textContent='';
    el('title').value=el('artist').value=el('files').value='';
    state('empty');
  }
  function analyze(buffer, id) {
    return new Promise((resolve, reject) => {
      const script = URL.createObjectURL(new Blob([el('worker').textContent],{type:'text/javascript'}));
      let worker, timer;
      const finish = (result,error) => {
        clearTimeout(timer);
        worker?.terminate();
        URL.revokeObjectURL(script);
        stopWork = null;
        if (error) reject(new Error(error));
        else resolve(result);
      };
      try {
        worker = new Worker(script);
        stopWork = () => finish(null,'已取消');
        timer = setTimeout(() => finish(null,'分析超时，请尝试更短的歌曲。'),240000);
        worker.onerror = () => finish(null,'此浏览器未能运行分析器，请换用新版 Safari、Chrome 或 Edge。');
        worker.onmessage = ({data}) => {
          if (epoch!==id) return;
          if (typeof data.value==='number') progress(data.value,data.value<83?'正在识别旋律':'正在生成谱面');
          else finish(data.result,data.error);
        };
        // Copy out of the browser-owned AudioBuffer before transferring ownership.
        const left = buffer.getChannelData(0).slice();
        const right = buffer.numberOfChannels>1 ? buffer.getChannelData(1).slice() : null;
        const moduleBytes = bytesFrom64(el('wasm').textContent);
        worker.postMessage({left,right,moduleBytes},[left.buffer, moduleBytes.buffer, ...(right?[right.buffer]:[])]);
      } catch (_) {finish(null,'无法启动本地分析，请检查浏览器设置或更换浏览器。');}
    });
  }
  async function decode(file) {
    const Offline = window.OfflineAudioContext || window.webkitOfflineAudioContext;
    if (!Offline || !window.WebAssembly || !window.Worker) throw new Error('需要支持 Web Audio 和 WebAssembly 的浏览器。');
    let audio;
    try {
      audio = await new Offline(2,1,sampleRate).decodeAudioData(await file.arrayBuffer());
    } catch (_) { throw new Error('无法解码这首歌。'+fileHelp); }
    if (audio.sampleRate!==sampleRate) throw new Error('浏览器不能按所需采样率解码，请使用新版浏览器。');
    if (audio.duration < 3 || audio.duration > maxSeconds) throw new Error('请选择 3 秒到 6 分钟的音频。较长的歌曲可以先剪成片段再导入。');
    if (audio.numberOfChannels>2) throw new Error('请使用单声道或立体声的音乐。');
    return audio;
  }
  function readAudio(file) {
    return new Promise((resolve, reject) => {
      const r=new FileReader();
      r.onerror=r.onabort=()=>reject(new Error('未能完整读取文件，请重新选择。'));
      r.onload=()=>resolve(r.result.slice(r.result.indexOf(',')+1));
      r.readAsDataURL(file);
    });
  }
  const clean = (s,n) => Array.from(s.replace(/[\u0000-\u001f\u007f\u202a-\u202e\u2066-\u2069]/g,' ').trim()).slice(0,n).join('');
  async function generate(file) {
    if (!file) return;
    clear();
    const id=epoch;
    try {
      if (!/\.(mp3|wav|m4a|ogg|opus|aac|flac|aiff?|webm)$/i.test(file.name) || !file.size || file.type.startsWith('video/')) throw new Error(fileHelp);
      if (file.size>maxBytes) throw new Error('文件超过 50 MB，请换用体积较小的音频。');
      state('busy');
      el('pending').textContent=file.name;
      progress(2,'正在读取音乐');
      let audio = await decode(file);
      if (id!==epoch) return;
      progress(6,'正在提取节拍');
      const work = analyze(audio,id);
      audio = null;
      const [chart,clipStart,preview] = await work;
      if (id!==epoch) return;
      progress(97,'正在打包游戏');
      const data = await readAudio(file);
      if (id!==epoch) return;
      const stem = file.name.replace(/\.[^.]+$/,'');
      const i = stem.indexOf(' - ');
      game = {data, chart, clipStart, preview,
        title:clean(i>0?stem.slice(i+3):stem,100)||'未命名曲目',
        artist:clean(i>0?stem.slice(0,i):'',60)};
      build();
      state('done');
      if(document.activeElement===el('cancel'))el('try').focus({preventScroll:true});
    } catch (err) {
      if(id!==epoch)return;
      clear();
      show('problem',err.message || '制作未完成，请重试。');
    }
  }
  const escapeHTML = s=>s.replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
  const json = obj=>JSON.stringify(obj).replace(/[<>&\u007f-\uffff]/g,s=>'\\u'+s.charCodeAt(0).toString(16).padStart(4,'0'));
  function build() {
    const {chart,clipStart,preview,data,title,artist} = game;
    const cfg = {title,artist,clipStart,preview,duration:chart.duration,lead:2.5,version:'web'};
    const tokens={NOTES:json(chart.notes),BEATS:json(chart.beats),CONFIG:json(cfg),NAME:escapeHTML(title),ARTIST:escapeHTML(artist),FULL:data};
    if (!template) template = new TextDecoder().decode(bytesFrom64(el('template').textContent));
    // One pass, not a sequence of replacements. Inserted song titles never become
    // template directives. Keep Base64 in its own Blob part for long recordings.
    const parts = template.split(/__(CONFIG|NAME|ARTIST|FULL|BEATS|NOTES)__/).map((s,i)=>i%2?tokens[s]:s);
    const slug = clean(title,44).replace(/[<>:"/\\|?*]/g,'_').replace(/^[. ]+|[. ]+$/g,'') || '音游';
    const file = new File(parts,'节奏股市-'+slug+'.html',{type:'text/html;charset=utf-8'});
    const url=URL.createObjectURL(file);
    if (exportURL) URL.revokeObjectURL(exportURL);
    exportURL=url; resultFile=file;
    el('save').download=file.name;
    el('save').href=exportURL;
    el('song').textContent=title+(artist?' · '+artist:'');
    el('song').title=el('song').textContent;
    const info = [time(Math.round(chart.duration)),chart.notes.length+' 个音符点'];
    if(chart.bpm)info.push('约 '+Math.round(chart.bpm)+' BPM');
    info.push((file.size/1e6).toFixed(1)+' MB');
    el('facts').textContent=info.map(v=>v.replaceAll(' ','\u00a0')).join(' · ');
    el('send').hidden=true;
    try {if(navigator.share && navigator.canShare?.({files:[file]}))el('send').hidden=false;} catch (_) {}
  }

  // Store-only ZIP. No remote compressor, archive service or library is used.
  const crcTable = Uint32Array.from({length:256},(_,i)=>{
    for(let j=0;j<8;j++) i=(i&1)?0xedb88320^(i>>>1):i>>>1;
    return i;
  });
  async function packet(file) {
    const entries=[], index=[];
    let offset=0, indexSize=0;
    for(const [name,blob] of [['PLAY.html',file],['README.txt',new Blob([packetGuide])]]) {
      const key=utf8.encode(name);
      let crc=0xffffffff;
      for(let pos=0;pos<blob.size;pos+=1048576) {
        const block=new Uint8Array(await blob.slice(pos,pos+1048576).arrayBuffer());
        for(let i=0;i<block.length;i++)crc=crcTable[(crc^block[i])&255]^(crc>>>8);
      }
      const base=new Uint8Array(30), v=new DataView(base.buffer);
      v.setUint32(0,0x04034b50,true);v.setUint16(4,20,true);v.setUint16(12,33,true);
      v.setUint32(14,~crc,true);v.setUint32(18,blob.size,true);v.setUint32(22,blob.size,true);v.setUint16(26,key.length,true);
      const header=new Uint8Array(46), d=new DataView(header.buffer);
      d.setUint32(0,0x02014b50,true);d.setUint16(4,20,true);header.set(base.subarray(4),6);
      d.setUint32(42,offset,true);
      entries.push(base,key,blob);index.push(header,key);
      offset+=base.length+key.length+blob.size;indexSize+=header.length+key.length;
    }
    const end=new DataView(new ArrayBuffer(22));
    end.setUint32(0,0x06054b50,true);end.setUint16(8,2,true);end.setUint16(10,2,true);
    end.setUint32(12,indexSize,true);end.setUint32(16,offset,true);
    return new File([...entries,...index,end],file.name.slice(0,-5)+'.zip',{type:'application/zip'});
  }
  el('zip').onclick=async()=>{
    const file=resultFile;
    el('zip').disabled=true;
    try {
      const zip=await packet(file);
      if(resultFile!==file)return;
      const a=document.createElement('a');
      a.download=zip.name;a.href=URL.createObjectURL(zip);
      document.body.append(a);a.click();a.remove();
      setTimeout(()=>URL.revokeObjectURL(a.href),60000);
      show('message','解压转发包后，用浏览器或本地 HTML 查看器打开 PLAY.html。');
    } catch(_){show('problem','无法打包，请直接下载 HTML 文件。');}
    finally{el('zip').disabled=false;}
  };
  el('send').onclick=async()=>{
    try{await navigator.share({files:[resultFile]});}
    catch(e){if(e.name!=='AbortError') show('problem','此设备暂不支持直接发送 HTML，试试转发 ZIP。');}
  };
  el('save').onclick=()=>show('message','保存 HTML 后即可离线玩。iPhone 上请用支持脚本和音频的 HTML 查看器打开。');
  el('try').onclick=()=>{
    const frame = document.createElement('iframe');
    frame.title='节奏股市游戏';
    frame.setAttribute('sandbox','allow-scripts');
    frame.src=exportURL;
    el('mount').replaceChildren(frame);
    el('player').showModal();
    frame.onload=()=>frame.focus();
  };
  el('player').onclose=()=>el('mount').replaceChildren();
  el('edit').onclick=()=>{
    el('title').value=game.title;el('artist').value=game.artist;
    el('rename').showModal();
  };
  el('titleForm').onsubmit=e=>{
    e.preventDefault();
    const title=clean(el('title').value,100);
    if(!title){el('title').value='';el('title').reportValidity();return;}
    game.title=title;game.artist=clean(el('artist').value,60);
    build();el('rename').close();show('message');
  };
  for (const [button,id] of [['help','guide'],['usage','terms'],['license','licenses']])
    el(button).onclick=()=>el(id).showModal();
  for(const button of document.querySelectorAll('[data-close]'))
    button.onclick=()=>button.closest('dialog').close();
  el('cancel').onclick=el('again').onclick=()=>{clear();el('choose').focus({preventScroll:true});};
  el('box').onclick=e=>{
    if(e.target!==el('files') && !el('empty').hidden) el('files').click();
  };
  el('files').onchange=e=>generate(e.target.files[0]);
  const mayDrop=()=>!document.querySelector('dialog[open]') && !el('empty').hidden;
  document.addEventListener('dragover',e=>{
    e.preventDefault();
    if(mayDrop())el('box').classList.add('drop');
  });
  document.addEventListener('dragleave',e=>{if(!e.relatedTarget)el('box').classList.remove('drop');});
  document.addEventListener('drop',e=>{
    e.preventDefault();el('box').classList.remove('drop');
    if(!mayDrop())return;
    if(e.dataTransfer.files.length!==1){show('problem','每次请选择一首音乐。');return;}
    generate(e.dataTransfer.files[0]);
  });
  if (location.protocol === 'file:' || document.documentElement.hasAttribute('data-offline')) {
    document.title = '节奏股市 · Rhythm Market — 离线制作器';
    document.querySelectorAll('nav a').forEach(a=>a.hidden=true);
    el('localBadge').hidden = false;
    el('howMaker').textContent = '这是可以反复使用的离线制作器。把它留在电脑上，下次双击就能再做一首。“下载游戏”会另存一个含这首音乐的游戏文件。';
  }
  state('empty');
})();
