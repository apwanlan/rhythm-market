'use strict';

// The dock reports final judgements only. A result starts a new impulse
// even when the previous word is identical. Streak color has its own clock.
class Verdict {
  constructor(word,canvas){
    this.word=word;this.canvas=canvas;
    this.caption=word.firstElementChild;this.count=word.lastElementChild;
    this.ctx=canvas.getContext('2d');
    this.motion=window.matchMedia?.('(prefers-reduced-motion: reduce)');
    this.dirty=true;this.bursts=[];
    this.invalidate=()=>{this.dirty=true};
    if(window.ResizeObserver){
      this.observer=new ResizeObserver(this.invalidate);this.observer.observe(canvas);
    }else window.addEventListener('resize',this.invalidate);
    this.reset();
  }
  reset(){
    this.label='';this.last=-Infinity;this.bursts.length=0;
    this.caption.textContent='';this.count.textContent='';this.ink='';
    this.ctx.clearRect(0,0,this.canvas.width,this.canvas.height);
  }
  static color(label,age){
    if(label==='MISS')return '#43adff';
    if(label==='RIGHT')return '#ff922e';
    // 0 s purple, 1 s gold, 2 s purple. Ease into each saturated endpoint.
    const blend=.5-.5*Math.cos(Math.PI*age);
    const v=blend*blend*(3-2*blend);
    const mix=(a,b)=>Math.round(a+(b-a)*v);
    return 'rgb('+mix(193,255)+','+mix(113,207)+','+mix(255,53)+')';
  }
  emit(ev,now){
    if(ev.kind!=='hit'&&ev.kind!=='miss')return;
    this.label=ev.kind==='miss'?'MISS':ev.combo>=Tide.streakGoal?'PERFECT':'RIGHT';
    this.last=now;
    // The engine's committed count continues across the RIGHT → PERFECT change.
    const suffix=ev.kind==='hit'?' ×'+ev.combo:'';
    if(this.caption.textContent!==this.label||this.count.textContent.length!==suffix.length)this.measure=true;
    this.caption.textContent=this.label;
    this.count.textContent=suffix;
    // Two compact firework centers flank the word. Each burst owns its
    // sparks and can finish while the next note is already bursting.
    const rays=[],perSide=this.motion?.matches?6:19;
    for(const side of [-1,1]){
      for(let i=0;i<perSide;i++){
        const a=((i+Math.random()*.8)/perSide-.5)*Math.PI*1.42;
        const speed=.52+Math.random()*.51;
        rays.push({side,dx:side*Math.cos(a)*speed,dy:Math.sin(a)*speed,
          life:.27+Math.random()*.28,weight:.75+Math.random()*.9,star:i%5===0});
      }
    }
    this.bursts.push({at:now,rays});
  }
  fit(){
    const c=this.canvas,w=c.clientWidth,h=c.clientHeight;
    if(!w||!h)return false;
    const dpr=Math.min(2.5,window.devicePixelRatio||1);
    c.width=Math.round(w*dpr);c.height=Math.round(h*dpr);
    this.ctx.setTransform(c.width/w,0,0,c.height/h,0,0);
    this.w=w;this.h=h;this.dirty=false;this.measure=true;
    return true;
  }
  draw(now,streakAge){
    if(!this.label)return;
    const age=Math.max(0,now-this.last),perfect=this.label==='PERFECT';
    if(age>=.58&&!perfect){this.reset();return}
    if(this.dirty&&!this.fit())return;
    if(this.measure){
      // Leave clearance for the largest letter shape during each pulse.
      const margin=Math.min(13,this.w*.04),width=this.word.offsetWidth;
      this.fitScale=Math.min(1,this.w*.64/Math.max(1,width));
      this.sparkOffset=.563*width*this.fitScale+margin;
      this.measure=false;
    }
    const reduced=!!this.motion?.matches;
    const ink=Verdict.color(this.label,streakAge);
    // Keep the slow purple/gold cycle uninterrupted by rapid note attacks.
    const pulse=Math.exp(-age*20);
    const linger=perfect?.91+.09*Math.cos(2*Math.PI*streakAge):Math.min(1,(.58-age)/.21);
    const alpha=Math.min(1,linger*(.83+.26*pulse));
    if(ink!==this.ink){this.word.style.color=ink;this.ink=ink}
    this.word.style.opacity=alpha.toFixed(3);
    const size=this.fitScale*(reduced?1:.97+.155*pulse);
    this.word.style.transform='skewX(-9deg) scale('+size.toFixed(3)+')';
    this.word.style.setProperty('--flare',(.16+.43*pulse).toFixed(3)+'em');
    const c=this.ctx,w=this.w,h=this.h;
    c.clearRect(0,0,w,h);
    while(this.bursts.length&&now-this.bursts[0].at>.56)this.bursts.shift();
    if(!this.bursts.length)return;
    const scale=Math.max(.68,Math.min(w/292,h/90,1.55));
    const offset=this.sparkOffset;
    const reach=(w*.485-offset)*(reduced?.56:1);
    const inward=Math.min(.36,offset*.11/reach);
    c.save();c.strokeStyle=c.fillStyle=ink;c.lineCap='round';
    for(const burst of this.bursts){
      const dt=Math.max(0,now-burst.at);
      for(const s of burst.rays){
        const t=dt/s.life;if(t>=1)continue;
        // Drag rapidly slows each spark, then gravity bends its tail.
        // Start with visible spokes, including the first frame of a fast note.
        const r=1-Math.exp(-4.4*(t+.127)),prev=Math.max(0,t-.044);
        const r0=1-Math.exp(-4.4*(prev+.025));
        const x0=w/2+s.side*offset,vx=s.dx*reach*(s.dx*s.side<0?inward:1);
        const y0=h*.48,vy=s.dy*Math.min(h*.45,reach*1.15),g=h*(reduced?.18:.33);
        const x=x0+vx*r,y=y0+vy*r+g*t*t;
        const weight=scale*s.weight;
        c.globalAlpha=(1-t)**1.18*(reduced?.57:1);
        c.lineWidth=weight*(1.11-t*.69);
        c.beginPath();c.moveTo(x0+vx*r0,y0+vy*r0+g*prev*prev);
        c.lineTo(x,y);c.stroke();
        if(s.star){
          const d=weight*(2.25-1.75*t);
          c.beginPath();c.moveTo(x-d,y);c.lineTo(x+d,y);
          c.moveTo(x,y-d*1.32);c.lineTo(x,y+d*1.32);c.stroke();
        }else{
          c.beginPath();c.arc(x,y,weight*(1.22-.8*t),0,Math.PI*2);c.fill();
        }
      }
    }
    c.restore();
  }
}
