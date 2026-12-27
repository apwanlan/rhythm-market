/* 离线谱面与判定。所有时间以原曲秒数为准。 */
'use strict';
(() => {
  const EPS=1e-8, streakGoal=6, goldDelay=5;
  const config=JSON.parse(document.getElementById('gameConfig').textContent);
  const beats=JSON.parse(document.getElementById('beats').textContent);
  function pulseAt(t,clip=false){
    // Sample relative to the recording, so pause, resuming and tempo
    // changes never let the wall pulse drift from the music.
    const ms=(t+(clip?config.clipStart:0))*1000;
    let a=0,b=beats.length;
    while(a<b){const m=(a+b)>>>1;if(beats[m][0]<=ms)a=m+1;else b=m}
    let pulse=0;
    for(const j of [a-1,a]){
      if(!beats[j])continue;
      const [at,strength]=beats[j],delta=ms-at;
      const w=delta<0?56:163;
      pulse=Math.max(pulse,(.64+.0036*strength)*Math.exp(-((delta/w)**2)));
    }
    return pulse;
  }
  const pointsFor=combo=>combo>=streakGoal?2:1;
  function maximumScore(count){
    const rightCount=Math.min(count,streakGoal-1);
    return rightCount*pointsFor(1)+(count-rightCount)*pointsFor(streakGoal);
  }
  function rating(score,maximum,level){
    if(level===3)return null;
    // Integer comparisons keep all three boundary values inclusive.
    if(2*score<=maximum)return 0;
    if(5*score<=3*maximum)return 1;
    return 10*score<=9*maximum?2:3;
  }
  const data=JSON.parse(document.getElementById('notes').textContent);
  // Both modes use the complete recording's range. Compare in tenths of
  // the span, including exact equality and without rounding up to a note.
  const pitches=data.map(row=>row[1]);
  const lowest=Math.min(...pitches), highest=Math.max(...pitches);
  const span=highest-lowest, maxChanges=1;
  const directionKey=Object.freeze({
    KeyW:1,ArrowUp:1,KeyA:1,ArrowLeft:1,
    KeyS:-1,ArrowDown:-1,KeyD:-1,ArrowRight:-1
  });
  const levels={
    1:{name:'一级',label:'原版',speeds:[.25,.5,1],fixed:0},
    2:{name:'二级',label:'竞速',speeds:[],fixed:1.5},
    3:{name:'三级',label:'过线点亮',speeds:[],fixed:1}
  };
  function selectPart(clip=false){
    clip=Boolean(clip && config.clipStart!==null);
    const begin=clip?Math.round(config.clipStart*100):0, finish=clip?begin+2500:config.duration*100;
    const DURATION=(finish-begin)/100, chart=[], points=[], tiles=[];
    // All timestamps in the source are centiseconds. Evaluate each shared
    // boundary once from the full recording, then trim it to the excerpt.
    // A→B→C gives A+(B−A)/4 through B+(C−B)/4, including any white hold.
    const boundary=(a,b)=>Math.max(0,Math.min(DURATION,(3*a+b-4*begin)/400));
    for(let i=0;i<data.length;i++){
      const [cs,pitch]=data[i]; if(cs<begin || cs>=finish)continue;
      const prev=data[i-1], hasLine=!!prev;
      const interval=hasLine?pitch-prev[1]:0;
      const sign=Math.sign(interval);
      const time=(cs-begin)/100, index=sign?chart.length:-1;
      const n={time,pitch,index,sign,previous:hasLine?prev[1]:pitch,auto:!!sign&&10*Math.abs(interval)<=span};
      points.push(n);
      if(!hasLine)continue;
      const from=(prev[0]-begin)/100;
      const start=tiles.length?tiles.at(-1).end:boundary(prev[0],cs);
      // With no following interval, leave a quarter of the last interval
      // after the final note for the same response time, bounded by audio.
      const end=boundary(cs,data[i+1]?.[0]??(cs+(cs-prev[0])));
      const zone={...n,from,start,end};
      // White holds are visible, but never enter the score or break a streak.
      tiles.push(zone);
      if(sign)chart.push(zone);
    }
    const manualCount=chart.reduce((sum,n)=>sum+Number(!n.auto),0);
    Object.assign(globalThis.Tide,{points,tiles,chart,manualCount,maximum:maximumScore(chart.length),DURATION,clip,LEAD:config.lead,
      previewTime:Math.max(0,config.preview-begin/100)});
  }
  // A physical key persists to keyup. A wheel or touch selection persists until changed.
  class Directions {
    constructor(){this.keys=new Map();this.sticky=0}
    get value(){return this.sticky||[...this.keys.values()].at(-1)||0}
    down(code,sign){
      if(this.keys.has(code))return this.value;
      this.keys.set(code,sign);this.sticky=0;return sign;
    }
    up(code){this.keys.delete(code);return this.value}
    select(sign){this.sticky=sign;return this.value}
    clear(){this.keys.clear();this.sticky=0}
  }
  class Wheel {
    constructor(){this.accum=0;this.prev=-Infinity}
    read(delta,mode,ms){
      if(!delta)return 0;
      if(ms-this.prev>120||this.accum*delta<0)this.accum=0;
      this.prev=ms;this.accum+=delta*(mode===1?18:mode===2?240:1);
      if(Math.abs(this.accum)<5)return 0;
      const direction=-Math.sign(this.accum);this.accum=0;return direction;
    }
  }
  class Run {
    constructor(demo=false){
      this.zones=globalThis.Tide.chart;
      this.tiles=globalThis.Tide.tiles;this.tileIndex=0;
      this.demo=demo;this.index=0;this.combo=0;this.best=0;this.direction=0;
      this.score=0;this.hits=0;this.misses=0;this.pending=null;
      this.elapsed=0;this.songTime=0;this.streakSince=null;
    }
    get next(){return this.zones[this.index]}
    get currentTile(){
      const tile=this.tiles[this.tileIndex];
      return tile&&this.songTime+EPS>=tile.start?tile:null;
    }
    get streak(){
      if(this.streakSince===null)return 0;
      return this.elapsed-this.streakSince>goldDelay+EPS?2:1;
    }
    clearStreak(){this.combo=0;this.streakSince=null}
    step(now,input,speed=1){
      const t=Math.max(now,this.songTime),events=[];
      // Only time spent actually playing advances the five-second timer.
      // t already includes the audio speed, so undo that once here.
      this.elapsed+=(t-this.songTime)/speed;
      this.songTime=t;
      while(this.tileIndex<this.tiles.length && this.tiles[this.tileIndex].end<=t+EPS)this.tileIndex++;
      const light=()=>{
        if(this.pending.matched||this.pending.invalid)return;
        this.pending.matched=true;
        events.push({kind:'light',index:this.index,sign:this.next.sign});
      };
      // Half-open bounds let one input at a shared edge affect exactly
      // one rectangle, even if the current frame crossed several edges.
      while(this.next && t+EPS>=this.next.start){
        const n=this.next, exited=t+EPS>=n.end;
        if(!this.pending){
          const held=!this.demo && this.direction===n.sign && (input===undefined || input===n.sign || t>n.start+EPS);
          this.pending={matched:false,played:held,invalid:false,changes:0,last:this.direction};
          if(!n.auto && held)light();
        }
        const s=this.pending;
        if(this.demo){
          this.direction=n.sign;s.played=true;light();
        }else if(n.auto){
          // Score an automatic interval regardless of input, but only a
          // real matching selection earns the colored frame pulse.
          if(!exited && input===n.sign)s.played=true;
          if(t+EPS>=n.time||exited)light();
        }else if(!s.invalid && !exited && input!==undefined && input!==this.direction){
          // Empty -> selected counts once. A release does not select a
          // direction and a second press of the same direction is free.
          if(input && input!==s.last){s.changes++;s.last=input}
          if(s.changes>maxChanges){
            s.invalid=true;s.matched=false;this.clearStreak();
            events.push({kind:'invalid',index:this.index});
          }else if(input===n.sign){s.played=true;light()}
        }
        if(!exited)break;
        const index=this.index++;
        this.pending=null;
        if(s.matched && !s.invalid){
          this.hits++;this.combo++;this.best=Math.max(this.best,this.combo);
          if(this.combo===streakGoal)this.streakSince=this.elapsed-(t-n.end)/speed;
          const gain=pointsFor(this.combo);
          this.score+=gain;
          events.push({kind:'hit',index,sign:n.sign,gain,auto:n.auto,combo:this.combo,flash:s.played});
        }else{
          this.misses++;this.clearStreak();
          events.push({kind:'miss',index,gain:0,reason:s.invalid?'multiple':this.direction?'wrong':'empty'});
        }
      }
      if(!this.demo&&input!==undefined)this.direction=input;
      if(this.demo && (this.currentTile?.sign===0 || !this.next))this.direction=0;
      return {t,events};
    }
  }
  globalThis.Tide={title:config.title,config,levels,Run,Directions,Wheel,selectPart,
    directionKey,maxChanges,lowest,highest,span,streakGoal,goldDelay,maximumScore,rating,pulseAt};
  selectPart();
})();
