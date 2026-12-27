'use strict';
(()=>{
const $ = id=>document.getElementById(id),track=$('song');
const {Run,Wheel,Directions,levels,directionKey,streakGoal,rating}=Tide;
const directions=new Directions(),swipePad=$('swipePad');
const verdict=new Verdict($('flash'),$('sparks'));
const finale=new PerfectFinale($('overlay'),$('fireworks'),$('perfectAward'));
const pad=n=>String(n).padStart(2,'0'), wall=()=>performance.now()/1000;
let {chart,DURATION,LEAD}=Tide;
let world,run=new Run(),wheel=new Wheel(),drag=null,mode='home',t=0,fx={at:-5,sign:0,flashes:[]},home=true,last=0,
    active=false,loadID=0,rate=1,practiceRate=1,level=1,preparing=false,lead=0,clip=false;
let entered=false,initialized=false,resumeAt=0;
const intro=$('intro'),check=$('consent'),notice=$('notice'),enter=$('enter');
const cfg=Tide.config;
const clock=seconds=>{const t=Math.round(seconds);return pad(Math.floor(t/60))+':'+pad(t%60)};
$('clip').disabled=cfg.clipStart===null;
$('clip').title=cfg.clipStart===null?'短曲仅提供全曲':clock(cfg.clipStart)+' 至 '+clock(cfg.clipStart+25);
$('clipFooter').classList.toggle('single',cfg.clipStart===null);
$('artist').hidden=!cfg.artist;
$('songName').title=cfg.title;
function syncGate(){
  enter.disabled=!check.checked;
  $('consentState').textContent=check.checked?'已勾选，可以开始':'请先勾选用户需知';
}
function cover(){
  entered=false;check.checked=false;syncGate();
  document.body.classList.add('onCover');
  $('arena').inert=true;intro.hidden=false;
  $('arena').setAttribute('aria-hidden','true');
}
check.addEventListener('change',syncGate);
$('noticeLink').onclick=()=>{notice.showModal();notice.querySelector('.legalBody').scrollTop=0};
$('closeNotice').onclick=()=>notice.close();
$('backToIntro').onclick=()=>{if(home&&!preparing)cover()};
enter.onclick=()=>{
  if(!check.checked||notice.open||entered)return;
  $('arena').inert=false;intro.hidden=true;
  $('arena').removeAttribute('aria-hidden');
  document.body.classList.remove('onCover');entered=true;
  if(!initialized){prepare(false,1);initialized=true;}
  teach();
};
cover();
window.addEventListener('pageshow',ev=>{if(!entered){check.checked=false;syncGate()}});

const rateButtons=[],music=new LocalMusic(track,key=>$(key).textContent);
// The tutorial uses its own practice state. No live song plays or scores change here.
const lesson=$('lesson');
let stage=0,advancing=false,transition=0,slideY=null;
function lessonPage(number){
  stage=number;advancing=false;slideY=null;
  lesson.dataset.step=String(number);
  $('stepNo').textContent='0'+number+' / 03';
  $('lessonTitle').textContent=['','橙色选上升','蓝色选下降','准备好了吗？'][number];
  $('lessonHint').textContent=['','红线向上，白线已进入橙格。试着选上升。','绿线向下，白线已进入蓝格。试着选下降。','记住这四条就可以开始了。'][number];
  $('practice').hidden=number===3;
  $('lessonRules').hidden=$('finishLesson').hidden=number!==3;
  $('skipLesson').hidden=number===3;
  $('learnFeedback').textContent=number===1?'点上升、上滑、向上滚轮或按 W / A / ↑ / ←':'点下降、下滑、向下滚轮或按 S / D / ↓ / →';
  $('learnFeedback').className='';
  for(const id of ['learnUp','learnDown'])$(id).classList.remove('won');
  if(number===3)$('finishLesson').focus({preventScroll:true});
  lesson.querySelector('.lessonContent').scrollTop=0;
}
function teach(){
  if(!entered||!check.checked||lesson.open)return;
  lessonPage(1);lesson.showModal();$('learnUp').focus({preventScroll:true});
}
function learned(sign){
  if(!lesson.open||advancing||stage===3)return;
  const right=sign===(stage===1?1:-1);
  $('learnFeedback').className=right?'won':'hint';
  $('learnFeedback').textContent=right?'RIGHT　·　选对了':stage===1?'看橙格，试试左边的上升。':'看蓝格，试试右边的下降。';
  if(!right)return;
  advancing=true;
  $(sign===1?'learnUp':'learnDown').classList.add('won');
  transition=setTimeout(()=>{if(lesson.open)lessonPage(stage+1)},650);
}
$('learnUp').onclick=()=>learned(1);
$('learnDown').onclick=()=>learned(-1);
$('repeatLesson').onclick=()=>{menu();teach()};
$('skipLesson').onclick=$('finishLesson').onclick=()=>lesson.close();
lesson.addEventListener('close',()=>{
  clearTimeout(transition);slideY=null;advancing=false;
  if(entered)$('start').focus({preventScroll:true});
});
lesson.addEventListener('wheel',e=>{
  if(stage<3&&Math.abs(e.deltaY)>=4){e.preventDefault();learned(-Math.sign(e.deltaY))}
},{passive:false});
$('studyArt').onpointerdown=e=>{slideY=e.clientY;$('studyArt').setPointerCapture(e.pointerId)};
$('studyArt').onpointermove=e=>{
  if(slideY!==null&&Math.abs(slideY-e.clientY)>14){learned(Math.sign(slideY-e.clientY));slideY=null}
};
$('studyArt').onpointercancel=$('studyArt').onpointerup=()=>{slideY=null};

const musicKey=()=>clip?'trackClip':'trackFull';
function attachMusic(){music.attach(musicKey())}
function selectRate(value){
  if(level===1 && levels[1].speeds.includes(value))practiceRate=value;
  rate=levels[level].fixed||practiceRate;
  for(const {button,speed} of rateButtons){
    button.setAttribute('aria-pressed',String(speed===rate&&level===1));
    button.disabled=preparing||level!==1;
  }
  $('homeRates').hidden=level!==1;
  $('pauseRates').hidden=level!==1||mode!=='pause';
  $('fixedRate').hidden=level===1;
  $('fixedText').textContent=rate+'× · '+levels[level].label;
  $('speedLabel').textContent=level===1?'播放倍速':'固定倍速';
  $('liveRate').textContent=levels[level].name+' · '+rate+'×';
  if(mode==='pause')$('line').textContent=summary();
}
for(const id of ['homeRates','pauseRates']){
  for(const speed of levels[1].speeds){
    const button=document.createElement('button');
    button.textContent=speed+'×';
    button.onclick=event=>{
      if(level===1 && (mode==='home'||mode==='pause')&&!preparing)selectRate(speed);
      if(event?.detail)button.blur();
    };
    $(id).append(button);rateButtons.push({button,speed});
  }
}
function busy(state){
  preparing=state;
  for(const id of ['start','preview','about','go','again','home','try','level1','level2','level3','full','clip'])$(id).disabled=state;
  $('clip').disabled=state||cfg.clipStart===null;
  for(const {button} of rateButtons)button.disabled=state||level!==1;
  if(home)$('start').querySelector('span').textContent=state?'准备中':'开始游戏';
  if(mode==='pause')$('go').textContent=state?'准备中':'继续游戏';
}
function prepare(part,difficulty){
  if(mode!=='home'||preparing)return;
  clip=part && cfg.clipStart!==null;level=difficulty;
  document.body.dataset.level=String(level);
  Tide.selectPart(clip);({chart,DURATION,LEAD}=Tide);
  for(const n of [1,2,3])$('level'+n).setAttribute('aria-pressed',String(level===n));
  $('clip').setAttribute('aria-pressed',String(clip));$('full').setAttribute('aria-pressed',String(!clip));
  $('duration').textContent=clock(DURATION);
  $('total').textContent=Tide.points.length.toLocaleString('en-US')+' 音符点';
  $('ruleSong').textContent='《'+cfg.title+'》'+(clip?'片段 '+$('clip').title:'全曲')+'共 '+Tide.points.length+' 个音符点。'+Tide.manualCount+' 格需要操作，'+(chart.length-Tide.manualCount)+' 格自动通过，另有 '+(Tide.tiles.length-chart.length)+' 个同音白格。';
  $('autoRule').textContent='音差不超过全曲音域的 1/10（'+(Tide.span/10)+' 个半音）时自动通过。未选对方向也得分，但屏障不闪。白格可自由通过，不计分也不断连。';
  $('ruleScore').textContent='本段满分 '+Tide.maximum+' 分。自动格和手动格都计分。';
  world=new Landscape($('view'),level===3);
  selectRate(practiceRate);reset();$('error').textContent='';
  try{attachMusic()}catch(e){$('error').textContent='请完整保存文件，再用支持本地音乐播放的查看器导入。'}
}
for(const n of [1,2,3])$('level'+n).onclick=e=>{prepare(clip,n);e.currentTarget.blur()};
$('full').onclick=e=>{prepare(false,level);e.currentTarget.blur()};
$('clip').onclick=e=>{prepare(true,level);e.currentTarget.blur()};
function summary(){return levels[level].name+' · '+rate+'× · '+(clip?'精选片段':'全曲')}
function showScore(end,pause){
  $('tally').hidden=!end&&!pause;
  const judged=end&&level!==3;
  $('stats').hidden=!judged;
  $('starResult').hidden=!judged;
  $('maxScore').hidden=level===3;
  if(!end&&!pause)return;
  $('totalScore').textContent=String(run.score);
  $('maxScore').textContent='/ '+Tide.maximum;
  $('tallyLabel').textContent=run.demo?'演示得分':pause?'当前得分':'本次得分';
  if(!judged)return;
  const stars=rating(run.score,Tide.maximum,level);
  $('starResult').setAttribute('aria-label',stars+' 星');
  $('starText').textContent=stars+' 星';
  for(const [i,icon] of [...$('starIcons').children].entries())icon.classList.toggle('lit',i<stars);
  $('hitCount').textContent=run.hits;
  $('best').textContent=run.best;
  $('missCount').textContent=run.misses;
}
function setMode(next){
  if(next!=='play')endSwipe();
  mode=next;document.body.dataset.mode=next;
  const dialog=['pause','help','end'].includes(next);
  $('overlay').hidden=!dialog;
  finale.set(mode,run.score,Tide.maximum,level,wall());
  if(mode==='end')verdict.reset();
  for(const el of [document.querySelector('header'),$('welcome'),$('flight')])el.inert=dialog;
  if(dialog){
    const guide=mode==='help',end=mode==='end',pause=mode==='pause';
    $('heading').textContent=guide?'玩法说明':pause?'已暂停':run.demo?'演示结束':level===3?'演奏结束':run.misses?'演奏完成':'全连通关';
    $('rules').hidden=$('sourceHelp').hidden=!guide;
    $('line').textContent=guide?'':summary();
    showScore(end,pause);
    $('go').textContent=guide?'知道了':pause?'继续游戏':run.demo?'我来试试':'再来一次';
    $('again').hidden=!pause;$('home').hidden=guide;$('pauseRates').hidden=!pause||level!==1;
    $('go').focus({preventScroll:true});$('dialog').scrollTop=0;
  }
}
function reset(){
  run=new Run();t=0;lead=0;wheel=new Wheel();directions.clear();fx={at:-5,sign:0,flashes:[]};
  verdict.reset();$('played').style.width='0';
  for(const key of [$('rise'),$('fall')])key.setAttribute('aria-pressed','false');
}
function menu(){
  loadID++;active=false;music.cancel();resumeAt=0;home=true;
  reset();setMode('home');document.body.classList.remove('demo');
  busy(false);$('error').textContent='';
}
function hud(){
  $('count').textContent=run.index+' / '+chart.length;
  $('played').style.width=(run.index/chart.length*100)+'%';
  $('combo').textContent=pad(run.combo);
  $('comboLabel').textContent=run.demo?'演示中':run.combo>=streakGoal?'连对':'连击';
  $('score').hidden=run.combo===0&&!run.demo;
}
async function start(demo=false,resume=false){
  if(!entered||!check.checked||preparing||notice.open||lesson.open||mode==='help')return;
  const id=++loadID;
  active=false;music.cancel();$('error').textContent='';busy(true);
  try{
    if(!resume){reset();run=new Run(demo);lead=LEAD;resumeAt=0}
    await music.play(musicKey(),resumeAt,lead>0?1:rate);
    if(id!==loadID)return;
    track.playbackRate=lead>0?1:rate;
    busy(false);home=false;active=true;
    document.activeElement?.blur?.();
    document.body.classList.toggle('demo',run.demo);
    setMode('play');hud();syncControls();
    if(document.hidden)pause();
  }catch(e){
    if(id!==loadID)return;
    const message=e?.name==='NotAllowedError'?'请允许本地音频播放，再轻点重试。':'音乐未能播放，轻点重试。若仍无声，请换用支持音频的本地查看器。';
    if(resume){busy(false);setMode('pause');$('line').textContent=message}
    else{menu();$('error').textContent=message}
  }
}
function pause(){
  // iOS can suspend the app while play() is still pending.
  if(preparing){
    loadID++;music.cancel();busy(false);
    if(home){menu();return}
    setMode('pause');return;
  }
  if(!active)return;
  active=false;
  // Keep a snapshot even when the host unloads the media while in the background.
  resumeAt=Math.max(track.currentTime||0,lead>0?LEAD-lead:t+LEAD);
  music.cancel();directions.clear();run.direction=0;
  wheel=new Wheel();verdict.reset();setMode('pause');
}
function update(input){
  if(!active)return;
  const pos=track.currentTime-LEAD;
  if(lead>0){
    lead=Math.max(0,-pos);
    if(lead>0){
      if(input!==undefined&&!run.demo)run.direction=input;
      return;
    }
    track.playbackRate=rate;
  }
  if(track.seeking){
    if(input!==undefined&&!run.demo)run.direction=input;
    return;
  }
  const stamp=track.ended?DURATION:Math.min(DURATION,Math.max(0,pos));
  const data=run.step(stamp,input,rate);t=data.t;
  for(const ev of data.events){
    if(ev.kind==='light'){
      fx.flashes[ev.index]=wall();
    }else if(ev.kind==='hit'){
      // Only a committed, correctly played direction may light the gate.
      // An automatic pass without matching input still earns its points.
      fx.sign=ev.flash?ev.sign:0;
      fx.at=ev.flash?wall()-Math.max(0,t-chart[ev.index].end)/rate:-5;
      verdict.emit(ev,wall());hud();
    }else if(ev.kind==='invalid'){
      fx.sign=0;fx.at=-5;fx.flashes[ev.index]=undefined;
      if(verdict.label==='PERFECT')verdict.reset();
      hud();
    }else if(ev.kind==='miss'){
      fx.at=-5;fx.sign=0;fx.flashes[ev.index]=undefined;
      verdict.emit(ev,wall());
      hud();
    }
  }
  if(t>=DURATION-1e-7 && !run.next){
    active=false;directions.clear();track.pause();setMode('end');
  }
}
function syncControls(){
 const current=run.direction,tier=String(run.streak);
 if($('score').dataset.streak!==tier)$('score').dataset.streak=tier;
 if(swipePad.dataset.direction!==String(current))swipePad.dataset.direction=String(current);
 for(const [key,v] of [[$('rise'),1],[$('fall'),-1]]){
   const pressed=String(current===v);
   if(key.getAttribute('aria-pressed')!==pressed)key.setAttribute('aria-pressed',pressed);
 }
}
function choose(sign){
  if(!active||run.demo||run.direction===sign)return;
  update(sign);syncControls();
}
function tick(ms){
 requestAnimationFrame(tick);
 if(!entered||!initialized||lesson.open)return;
 if(active){
   if(track.paused&&!track.ended){pause();return}
   update();syncControls();
   if(active)verdict.draw(wall(),run.streakSince===null?0:run.elapsed-run.streakSince);
 }
 if(finale.active)finale.draw(ms/1000);
 if(!active&&ms-last<(mode==='home'?34:120))return;
 last=ms;world.draw(ms/1000,t,run,fx,home,lead);
}
$('start').onclick=()=>start();$('preview').onclick=()=>start(true);
$('try').onclick=()=>start();$('pauseBtn').onclick=pause;
$('about').onclick=()=>setMode('help');
$('sound').onclick=e=>{
  track.muted=!track.muted;$('sound').querySelector('use').setAttribute('href',track.muted?'#mute':'#vol');
  const text=track.muted?'开声音':'静音';
  $('sound').setAttribute('aria-label',text);$('sound').title=text;e.currentTarget.blur();
};
$('again').onclick=()=>start(run.demo);
$('home').onclick=menu;
$('go').onclick=()=>{
 if(mode==='help')menu();
 else if(mode==='pause')start(run.demo,true);
 else if(mode==='end')start();
};
for(const [id,sign] of [['rise',1],['fall',-1]]){
 const select=()=>{if(active&&!run.demo)choose(directions.select(sign))};
 $(id).addEventListener('pointerdown',e=>{if(e.button===0){e.preventDefault();select()}});
 $(id).addEventListener('click',e=>{if(e.detail===0)select()});
}
// Treat the pad like a relative wheel. After a turn, measure the next one
// from the furthest point reached, never from the original touch position.
function endSwipe(e){
  if(!drag || (e && e.pointerId!==drag.id))return;
  drag=null;swipePad.dataset.dragging='false';
}
function slide(e){
  if(!drag || e.pointerId!==drag.id || !active || run.demo)return;
  const dx=e.clientX-drag.x,dy=drag.y-e.clientY,sign=Math.sign(dy);
  if(!sign)return;
  if(sign!==drag.sign){
    if(Math.abs(dy)<9)return;
    if(!drag.sign && Math.abs(dx)>Math.abs(dy)*1.25){
      drag.x=e.clientX;drag.y=e.clientY;return;
    }
    drag.sign=sign;
    choose(directions.select(sign));
  }
  if(drag){drag.x=e.clientX;drag.y=e.clientY}
}
swipePad.addEventListener('pointerdown',e=>{
  if(!active || run.demo || drag || e.button!==0)return;
  e.preventDefault();
  swipePad.setPointerCapture(e.pointerId);
  drag={id:e.pointerId,x:e.clientX,y:e.clientY,sign:0};
  swipePad.dataset.dragging='true';
});
swipePad.addEventListener('pointermove',slide);
swipePad.addEventListener('pointerup',e=>{slide(e);endSwipe(e)});
swipePad.addEventListener('pointercancel',endSwipe);
swipePad.addEventListener('lostpointercapture',endSwipe);
swipePad.addEventListener('contextmenu',e=>e.preventDefault());
window.addEventListener('wheel',e=>{
 if(!active||run.demo||e.ctrlKey||e.metaKey||Math.abs(e.deltaX)>Math.abs(e.deltaY))return;
 e.preventDefault();
 const sign=wheel.read(e.deltaY,e.deltaMode,performance.now());
 if(sign)choose(directions.select(sign));
},{passive:false});
window.addEventListener('keyup',e=>{
 if(!active||run.demo||!directionKey[e.code])return;
 e.preventDefault();choose(directions.up(e.code));
});
window.addEventListener('keydown',e=>{
 if(!entered||!check.checked||e.ctrlKey||e.metaKey||e.altKey)return;
 const dir=directionKey[e.code];
 if(lesson.open){
   if(dir&&stage!==3){e.preventDefault();if(!e.repeat)learned(dir)}
   return;
 }
 if(dir&&active){e.preventDefault();if(!run.demo&&!e.repeat)choose(directions.down(e.code,dir));return}
 if(e.repeat)return;
 if(e.code==='Escape'||e.code==='Space'){
   if(e.code==='Space'&&e.target.tagName==='BUTTON'&&!active)return;
   e.preventDefault();
   if(mode==='help')menu();
   else if(mode==='pause')start(run.demo,true);
   else if(active)pause();
   else if(mode==='end'&&e.code==='Escape')menu();
   else if(mode==='home'&&!$('start').disabled&&e.code==='Space')start();
 }
 if(e.code==='Enter'&&mode==='home'&&!$('start').disabled&&!['BUTTON','A'].includes(e.target.tagName))start();
});
document.addEventListener('visibilitychange',()=>{if(document.hidden)pause()});
window.addEventListener('pagehide',pause);
track.addEventListener('pause',()=>{
  if(active && track.paused && !track.ended)pause();
});
track.addEventListener('error',()=>{
  if(!active)return;
  pause();$('line').textContent='音乐中断了，点“继续游戏”从原处重试。';
});
window.addEventListener('blur',()=>{endSwipe();pause()});
requestAnimationFrame(ms=>{
  tick(ms);
  $('openHelp').hidden=true;
});
})();
