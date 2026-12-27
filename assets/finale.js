'use strict';

// One screen-sized layer, shared by both sides. The main frame loop drives
// it only during a perfect finish. No timers or particles survive a replay.
class PerfectFinale {
  constructor(overlay,canvas,award){
    this.overlay=overlay;this.canvas=canvas;this.award=award;
    this.motion=window.matchMedia?.('(prefers-reduced-motion: reduce)');
    this.active=false;this.shells=[];
  }
  set(mode,score,maximum,level,now){
    const win=mode==='end'&&maximum>0&&score===maximum;
    this.award.hidden=!win||level===3;
    this.canvas.hidden=!win;
    this.overlay.classList.toggle('celebrating',win);
    if(!win){
      if(this.active)this.canvas.width=this.canvas.height=1;
      this.active=false;this.shells.length=0;
      return;
    }
    this.active=true;
    this.ctx=this.canvas.getContext('2d');
    this.start=now;this.last=-Infinity;this.width=0;
    this.draw(now);
  }
  layout(w,h,still){
    this.width=w;this.height=h;this.still=still;
    const dpr=Math.min(window.devicePixelRatio||1,2,Math.sqrt(3200000/(w*h)));
    this.canvas.width=Math.round(w*dpr);this.canvas.height=Math.round(h*dpr);
    this.ctx.setTransform(this.canvas.width/w,0,0,this.canvas.height/h,0,0);
    this.unit=Math.min(1.45,Math.max(.7,Math.min(w,h)/750));
    const narrow=w<650&&w<h;
    const gap=(w-this.overlay.querySelector('#dialog').offsetWidth)/2;
    const span=Math.max(30,gap);
    const radius=Math.min(h*.27,span*.54);
    // Each row is a pair of launches. In portrait, use the space above and
    // below the score card for the large blooms, plus two lateral fountains.
    const pattern=narrow?[
      [-.09,.18*w,.115*h,Math.min(w*.22,h*.115)],
      [.18,.53*span,.52*h,span*1.48],
      [.93,.16*w,.895*h,Math.min(w*.21,h*.115)],
      [1.88,.6*span,.32*h,span*1.38],
      [2.58,.22*w,.09*h,Math.min(w*.24,h*.11)],
      [3.53,.53*span,.74*h,span*1.4],
      [4.07,.23*w,.916*h,Math.min(w*.25,h*.104)]
    ]:[
      [-.09,.54*span,.31*h,radius],
      [.36,.31*span,.69*h,radius*.68],
      [1.22,.72*span,.52*h,radius*.81],
      [2.07,.32*span,.22*h,radius*.78],
      [2.88,.52*span,.66*h,radius*1.04],
      [3.94,.66*span,.27*h,radius*.83],
      [4.61,.24*span,.49*h,radius*.68]
    ];
    this.shells.length=0;
    for(const [i,[when,x,y,r]] of pattern.entries()){
      for(const side of [0,1]){
        const gold=(i+side)%2===0;
        const colors=gold?['#ffb428','#ffe998','#f5b7ff']:['#b34dff','#e2afff','#ffdf78'];
        const count=Math.max(32,Math.min(100,Math.floor(r*.56)));
        const rays=[];
        for(let j=0;j<count;j++){
          const angle=2*Math.PI*(j+.65*Math.random())/count;
          const speed=j%3===0?.38+.28*Math.random():.76+.33*Math.random();
          rays.push({dx:Math.cos(angle)*speed,dy:Math.sin(angle)*speed,
            life:1.06+Math.random()*.77,size:.72+Math.random()*1.16,
            shade:colors[j%5===0?2:j%2],glint:Math.random()*6.28,star:j%8===1});
        }
        this.shells.push({when:when+side*.045,x:side?w-x:x,y,r,dir:side?-1:1,colors,rays});
      }
    }
  }
  draw(now){
    if(!this.active)return;
    const still=!!this.motion?.matches;
    if(now-this.last<(still?.25:1/60-.001))return;
    this.last=now;
    const w=this.canvas.clientWidth,h=this.canvas.clientHeight;
    if(!w||!h)return;
    if(w!==this.width||h!==this.height||still!==this.still)this.layout(w,h,still);
    else if(still)return;
    const c=this.ctx;
    c.clearRect(0,0,w,h);c.save();
    c.globalCompositeOperation='lighter';c.lineCap='round';
    const clock=still?.68:Math.max(0,now-this.start);
    for(const s of this.shells){
      const elapsed=clock-s.when;
      const age=elapsed-Math.floor((elapsed+.72)/5.5)*5.5;
      if(age>=1.85)continue;
      if(age<0){if(!still)this.launch(s,age);continue}
      this.bloom(s,age);
    }
    c.restore();
  }
  launch(s,age){
    const c=this.ctx,u=this.unit,p=1+age/.72;
    const x0=s.dir===1?0:this.width;
    const y0=this.height*1.015;
    // The tip rises with decreasing speed and sheds a tapering trail.
    for(let j=0;j<15;j++){
      const t=p-j*.017;
      if(t<=0)break;
      const k=1-j/15;
      const x=x0+(s.x-x0)*t,y=s.y+(y0-s.y)*(1-t)**1.6;
      const b=Math.max(0,t-.017);
      c.globalAlpha=k*k*.78;c.strokeStyle=s.colors[0];c.lineWidth=(.34+1.55*k)*u;
      c.beginPath();c.moveTo(x,y);c.lineTo(x0+(s.x-x0)*b,s.y+(y0-s.y)*(1-b)**1.6);c.stroke();
      c.fillStyle=s.colors[1];
      if(!j){c.beginPath();c.arc(x,y,2.8*u,0,Math.PI*2);c.fill()}
      else c.fillRect(x+Math.sin(24*t+j)*7*u,y,u*1.4,u*1.4);
    }
  }
  bloom(s,age){
    const c=this.ctx,{x,y,r}=s,u=this.unit;
    const expansion=1-Math.exp(-3.5*age);
    const fog=r*(.3+expansion),glow=c.createRadialGradient(x,y,0,x,y,fog);
    glow.addColorStop(0,s.colors[1]);glow.addColorStop(.32,s.colors[0]+'85');glow.addColorStop(1,s.colors[0]+'00');
    c.globalAlpha=.72*Math.exp(-age*3.6);c.fillStyle=glow;
    c.fillRect(x-fog,y-fog,fog*2,fog*2);
    const drag=Math.max(0,age-.16),tail=1-Math.exp(-3.5*drag);
    const gravity=r*.34;
    for(const ray of s.rays){
      const progress=age/ray.life;
      if(progress>=1)continue;
      const alpha=Math.min(1,1.38*(1-progress))*(.82+.18*Math.cos(ray.glint+age*18));
      const px=x+r*ray.dx*expansion,py=y+r*ray.dy*expansion+gravity*age*age;
      const tx=x+r*ray.dx*tail,ty=y+r*ray.dy*tail+gravity*drag*drag;
      const size=u*ray.size*(1-.45*progress);
      c.beginPath();c.moveTo(tx,ty);c.lineTo(px,py);
      c.strokeStyle=ray.shade;c.lineWidth=size*3.4;c.globalAlpha=.105*alpha;c.stroke();
      c.lineWidth=size*.91;c.globalAlpha=.82*alpha;c.stroke();
      c.globalAlpha=alpha;c.fillStyle=s.colors[1];
      c.fillRect(px-size,py-size,size*2,size*2);
      if(ray.star){
        const d=size*(2.8+1.6*Math.cos(14*age+ray.glint));
        c.lineWidth=u;c.strokeStyle='#fff5dc';
        c.beginPath();c.moveTo(px-d,py);c.lineTo(px+d,py);
        c.moveTo(px,py-d*1.35);c.lineTo(px,py+d*1.35);c.stroke();
      }
    }
  }
}
