/* 节奏股市 • perspective stage, projected from one world-space score. */
class Landscape {
  constructor(canvas,dark=false){
    const {nodes,heightAt,lowerBound}=Market.series(Tide);
    const {PI,abs,min,max}=Math, TAU=PI*2;
    const clamp=(x,a=0,b=1)=>max(a,min(b,x));
    const ease=t=>{t=clamp(t);return t*t*(3-2*t)};
    const red='#ff403e', green='#2df280', gold='#ff992c', blue='#1986ff';
    const color=sign=>sign>0?red:sign<0?green:'#f6f8ff';
    const bulb=sign=>sign>0?gold:sign<0?blue:'#f8faff';
    const ctx=canvas.getContext('2d',{alpha:false});
    const stage=document.createElement('canvas');
    const motion=window.matchMedia?.('(prefers-reduced-motion: reduce)');
    let c=ctx,W=0,H=0,dpr=0,p,along,unit,ball,clock,time,run,home,event,age;
    let first,last,floorStart,bead,accent;
    const xy=(x,y)=>({x,y});
    const alpha=(amount,paint)=>{
      const old=c.globalAlpha;c.globalAlpha=old*clamp(amount);paint();c.globalAlpha=old;
    };
    function gradient(x1,y1,x2,y2,colors){
      const g=c.createLinearGradient(x1,y1,x2,y2);
      colors.forEach((v,i)=>g.addColorStop(i/(colors.length-1),v));return g;
    }
    function trace(list){
      c.beginPath();c.moveTo(list[0].x,list[0].y);
      for(let i=1;i<list.length;i++)c.lineTo(list[i].x,list[i].y);
    }
    function fill(list,paint,edge,width=1){
      trace(list);c.closePath();c.fillStyle=paint;c.fill();
      if(edge){c.strokeStyle=edge;c.lineWidth=width;c.stroke()}
    }
    function line(a,b,paint,width=1){
      c.beginPath();c.moveTo(a.x,a.y);c.lineTo(b.x,b.y);
      c.strokeStyle=paint;c.lineWidth=width;c.stroke();
    }
    function ellipse(a,rx,ry,paint,angle=0){
      c.beginPath();c.ellipse(a.x,a.y,rx,ry,angle,0,TAU);c.fillStyle=paint;c.fill();
    }
    function halo(a,rx,ry,paint,strength){
      if(rx<.01||ry<.01||strength<=0)return;
      c.save();c.translate(a.x,a.y);c.scale(rx,ry);c.globalAlpha*=strength;
      const g=c.createRadialGradient(0,0,0,0,0,1);
      g.addColorStop(0,paint);g.addColorStop(.36,paint+'70');g.addColorStop(1,paint+'00');
      c.fillStyle=g;c.fillRect(-1,-1,2,2);c.restore();
    }
    function laser(a,b,paint,width,shine=1){
      const old=c.globalAlpha;
      c.globalAlpha=old*shine*.038;line(a,b,paint,width*9.5);
      c.globalAlpha=old*shine*.08;line(a,b,paint,width*4.1);
      c.globalAlpha=old*shine*.21;line(a,b,paint,width*2.1);
      c.globalAlpha=old;line(a,b,paint,width);
    }
    function ring(pos,r,paint,width=1){
      c.beginPath();c.arc(pos.x,pos.y,r,0,TAU);c.lineWidth=width;c.strokeStyle=paint;c.stroke();
    }
    const slide=(a,x,y)=>xy(a.x+x,a.y+y);
    // Mount both rows in one coordinate frame on the rear wall (X = -1).
    // A single projected baseline keeps them parallel even in portrait.
    function wallText(){
      const letters=Array.from(Tide.title);
      const limit=W<600?9:16;
      if(letters.length>limit)letters.splice(limit-1,Infinity,'…');
      const u0=dark?.086:.556, u1=dark?.422:.858;
      const mid=along(-1,(u0+u1)*.5),h=dark?.938:1.15;
      const origin=p(-1,mid,h),scorePos=p(-1,mid,dark?.88:.958);
      const left=p(-1,along(-1,u0),h),right=p(-1,along(-1,u1),h);
      const slope=(right.y-left.y)/(right.x-left.x);
      const pitch=(right.x-left.x)/(letters.length-1||1);
      const cap=min(pitch*1.06,dark?min(.081*H,.089*W):min(H*.196*origin.k,W*.12*origin.k));
      const size=min(W*.078,max(16,H*(dark?.058:.072)));
      const gap=max(size*.88,scorePos.y-origin.y);
      const pulse=accent?(motion?.matches ? .55 : Tide.pulseAt(time,Tide.clip)):0;
      const ink=run.streak===2?'#ffe592':'#ebb0ff';
      c.save();
      c.transform(1,slope,0,1,origin.x,origin.y);
      c.textAlign='center';c.font='500 '+cap+'px Arial, sans-serif';
      for(let i=0;i<letters.length;i++){
        const x=(i-(letters.length-1)*.5)*pitch;
        if(accent){
          c.shadowBlur=(8+17*pulse)*unit*dpr;c.shadowColor=accent;
          c.lineWidth=max(.9,unit*1.65);c.strokeStyle=ink;
          c.strokeText(letters[i],x,0,cap*.9);
          c.fillStyle=accent;
          alpha(.56+.44*pulse,()=>c.fillText(letters[i],x,0,cap*.9));
          c.shadowBlur=0;c.fillStyle=ink;
          alpha(.1+.78*pulse,()=>c.fillText(letters[i],x,0,cap*.9));
        }else{
          c.strokeStyle='#aeb5c2a6';c.lineWidth=max(.74,unit*1.18);
          c.strokeText(letters[i],x,0,cap*.9);
        }
      }
      const value=String(run.score).padStart(4,'0');
      c.translate(0,gap);
      c.font='bold '+size+'px "Arial",sans-serif';
      const half=c.measureText(value).width*.5;
      for(const side of [-1,1]){
        const a=side*(half+size*.32),b=side*(half+size*.98);
        line(xy(a,-.35*size),xy(b,-.35*size),gradient(a,0,b,0,['#f2f5ffae','#f2f5ff04']),max(.9,unit*1.2));
      }
      c.strokeStyle='#090a0fce';c.lineWidth=2*unit;
      c.strokeText(value,0,0);
      c.fillStyle='#ffffff';c.shadowColor='#edf4ffdc';
      c.shadowBlur=clamp(size*.28,6,22)*dpr;
      c.fillText(value,0,0);c.shadowBlur=0;c.fillText(value,0,0);
      c.restore();
    }
    function background(){
      c.fillStyle=gradient(0,0,0,H,['#050507','#101114','#09090b']);c.fillRect(0,0,W,H);
      halo(xy(.34*W,.45*H),.7*W,.76*H,'#737b88',.105);
      c.setLineDash([6*unit,6*unit]);
      for(let n=1;n<=15;n++){
        const z=n*.1;
        line(p(-1,along(-1,-.01),z),p(-1,last,z),'#a9afbd46',max(.54,unit*.79));
      }
      c.setLineDash([]);
      const left=p(-1,along(-1,-.02),0),right=p(-1,last,0);
      c.save();trace([left,right,xy(W,H),xy(0,H)]);c.clip();
      c.fillStyle=gradient(0,.55*H,0,H,['#111114','#212225','#111114']);c.fillRect(0,0,W,H);
      halo(p(0,0,0),.5*W,.26*H,'#dcdee8',.16);
      halo(p(1,1,0),.4*W,.3*H,'#040506',.5);
      line(left,right,'#939aa42c',1);
      c.restore();
      const grain=document.createElement('canvas');grain.width=grain.height=150;
      const g=grain.getContext('2d'),data=g.createImageData(150,150);
      for(let j=0;j<data.data.length;j+=4){
        const v=128+Math.random()*126;
        data.data[j]=data.data[j+1]=data.data[j+2]=v;
        data.data[j+3]=Math.random()*6;
      }
      g.putImageData(data,0,0);c.fillStyle=c.createPattern(grain,'repeat');c.fillRect(0,0,W,H);
    }
    function resize(){
      const w=canvas.clientWidth,h=canvas.clientHeight;
      if(!w||!h)return false;
      const scale=min(window.devicePixelRatio||1,2.5,2450/w,1660/h);
      if(W===w&&H===h&&scale===dpr)return true;
      W=w;H=h;dpr=scale;unit=clamp(min(W/1480,H/730),.63,1.7);
      ball=clamp(min(W*.0128,H*.030),8,34);
      const camera=Market.camera(W,H,dark);p=camera.project;along=camera.along;
      first=along(0,-.1);last=along(-1,1.07);floorStart=along(1,-.04);
      canvas.width=stage.width=Math.round(W*dpr);canvas.height=stage.height=Math.round(H*dpr);
      for(const surface of [stage,canvas]){
        c=surface===canvas?ctx:stage.getContext('2d',{alpha:false});
        c.setTransform(dpr,0,0,dpr,0,0);c.lineJoin=c.lineCap='round';
        if(surface===stage)background();
      }
      return true;
    }
    // Nodes, bar endpoints, floor seam and their shadows use the same camera.
    function visible(){
      const lo=lowerBound(time+first-.15),hi=lowerBound(time+(dark?1e-9:last+.2));
      return nodes.slice(lo,hi);
    }
    function shadows(points){
      let prior=null;
      for(const n of points){
        const y=n.time-time,a=p(-1,y,n.z),b=p(0,y,n.z),w=max(.7,unit*a.k*1.75);
        if(prior)line(prior,a,'#aab1bb77',w);
        if(n.sign){
          const {half:d,upper,lower,high,low}=n.candle;
          line(p(-1,y,upper),p(-1,y,high),'#bdc8d566',w);
          line(p(-1,y,low),p(-1,y,lower),'#bdc8d566',w);
          fill([p(-1,y-d,n.z),p(-1,y+d,n.z),p(-1,y+d,n.base),p(-1,y-d,n.base)],
            '#adb4bc17','#a8afb950',.8*unit);
        }
        const r=max(1.2,ball*.31*a.k*(n.sign?1:.6));
        ellipse(a,r,r,'#92959ea6');
        line(a,b,'#bdc3d453',max(.58,.96*unit*b.k));
        prior=a;
      }
    }
    function glass(){
      const a=p(0,0,0),b=p(0,0,1),d=p(0,dark?first:last,1),e=p(0,dark?first:last,0);
      fill([a,b,d,e],gradient(a.x,0,W,0,['#c6d6ea12','#c6d6ea07','#b3cdff03']));
      laser(b,d,'#dadfeaaf',1.18*unit,.7);
      line(a,e,'#f3f6ff46',max(.65,unit));
      const foot=p(1,0,0),rear=p(-1,0,0);
      fill([rear,foot,p(1,0,1),p(-1,0,1)],
        gradient(rear.x,0,foot.x,0,['#eaf3ff0b','#b9d1f519','#eeeefc0a']));
    }
    // Exactly two continuous rails. Both run with time, at constant X,
    // even across rests and the gaps between non-adjacent notes.
    function rails(){
      if(!accent)return;
      const width=max(2.35,unit*3.2);
      for(const x of [-1,1]){
        const start=p(x,along(x,-.03),0),end=p(x,along(x,1.03),0);
        laser(start,end,accent,width,1.2);
        line(start,end,run.streak===2?'#ffe484':'#e4a1ff',width*.35);
      }
    }
    function floor(){
      const tiles=run.tiles;
      let lo=0,hi=tiles.length;
      while(lo<hi){const m=(lo+hi)>>>1;if(tiles[m].start<=time+last)lo=m+1;else hi=m}
      for(let i=lo-1;i>=0;i--){
        const zone=tiles[i];
        if(zone.end-time<floorStart)break;
        if(zone.start-time>last)continue;
        const corners=Market.floorTile(p,zone,time),[back,far,front,near]=corners;
        // Level 3 reveals the whole tile on first contact with the gate.
        // Mask white holds as well, so no upcoming direction is revealed.
        const hidden=dark && time<zone.start;
        const tint=hidden?'#949494':zone.sign>0?'#ff6306':zone.sign<0?'#006aff':'#f6f8ff';
        const rim=hidden?'#c3c3c3':zone.sign>0?'#ff962a':zone.sign<0?'#29acff':'#ffffff';
        const litAt=zone.sign?event.flashes?.[zone.index]:undefined;
        const flash=hidden||litAt==null ? 0 : clamp(1-max(0,clock-litAt-.035)/.51)**2 * (motion?.matches ? .48 : 1);
        const active=!home && zone.start<=time && time<zone.end;
        const spent=!home && time>=zone.end;
        const depth=clamp((near.k+back.k)/2,.4,1);
        const strength=(active ? 1 : spent ? (dark ? .76 : .19) : .9)*depth;
        const w=max(.82,unit*depth*1.2);
        const opacity=hidden?.37:active?(dark?.58:.36):zone.sign?.255:.33;
        alpha(strength*opacity+.47*flash,()=>fill(corners,tint));
        const center=p(0,(zone.start+zone.end)*.5-time,0);
        alpha(strength*.16+.24*flash,()=>fill(corners,
          gradient(center.x,back.y,center.x,near.y,[rim+'db',rim+'26',rim+'06',rim+'bf'])));
        alpha(strength*.86+.24*flash,()=>{
          if(!accent){
            laser(back,far,rim,w,.6);laser(near,front,rim,w*1.18,.72);
          }
          line(back,near,rim,w);
          line(far,front,rim,w);
        });
        if(active||flash){
          alpha((active ? .62 : 0)+flash,()=>{
            laser(back,near,rim,w*1.45);laser(far,front,rim,w*1.45);
          });
          if(flash)alpha(flash,()=>fill(corners,'#fff8ec33','#fff9ecda',w*1.45));
        }
      }
    }
    function passed(n,y){
      return !dark && !home && y<0 && (n.index<0 || n.index<run.index);
    }
    function projections(points){
      for(let i=points.length-1;i>=0;i--){
        const n=points[i],y=n.time-time,foot=p(0,y,0);
        if(foot.x< -ball||foot.x>W+ball||passed(n,y))continue;
        const a=p(0,y,n.z),tone=bulb(n.sign),ink=n.sign>0?'#ffce8d':n.sign<0?'#a2ddff':'#e7edff';
        const r=ball*a.k*(n.sign ? .89 : .46), width=max(.7,1.2*unit*a.k);
        const focused=!home&&n.index===run.index;
        alpha((focused ? 1 : n.sign ? .82 : .43)*clamp(a.k*1.5,.57,1),()=>{
          c.setLineDash([3.4*width,4.8*width]);
          line(a,foot,ink,width);
          c.setLineDash([]);
          halo(foot,r*2.6,r*1.14,tone,.62);
          ellipse(foot,r,r*.37,tone+'5a');
          c.strokeStyle=ink;c.lineWidth=width;c.stroke();
          ellipse(foot,max(1.5,r*.32),max(1,r*.18),'#fffaf4');
        });
      }
    }
    function barrier(){
      const a=p(-1,0,0),b=p(1,0,0),topA=p(-1,0,1),topB=p(1,0,1);
      const slope=(b.y-a.y)/(b.x-a.x);
      const left=xy(0,a.y-a.x*slope),right=xy(W,b.y+(W-b.x)*slope);
      const pulse=!home && event.sign ? 1-ease((age-.02)/.205) : 0;
      const tint=event.sign>0?'#ff830a':'#118dff';
      const hot=event.sign>0?'#ffedaf':'#b4f9ff';
      const energy=motion?.matches ? .4 : 1;
      const w=max(1.4,unit*2.15);
      // Input is independent of the melody, score, and any hit afterglow.
      // The white cursor and its short rear beam are layered above this line.
      const dir=home?0:run.direction;
      const foot=p(0,0,0),cap=p(0,0,1);
      if(dir)laser(foot,cap,color(dir),max(1.85,unit*2.65),.86);
      else line(foot,cap,'#f2f6ffaf',max(1,unit*1.35));
      // One open path keeps all three edges equally bright without a
      // fourth, colored segment along the floor. Mask glow at the foot.
      c.save();
      trace([xy(0,0),xy(W,0),right,left]);c.closePath();c.clip();
      trace([a,topA,topB,b]);
      const stroke=(color,width,opacity)=>{
        c.strokeStyle=color;c.lineWidth=width;
        alpha(opacity,()=>c.stroke());
      };
      stroke('#eef3ff',w*6,.04);
      stroke('#eef3ff',w*2.4,.15);
      stroke('#f8faff',w,1);
      if(pulse>0){
        const beam=w*(1.5+energy*(.9+.85*pulse));
        stroke(tint,beam*6.5,.055*energy*pulse);
        stroke(tint,beam*3.9,.12*energy*pulse);
        stroke(tint,beam*2.2,.27*energy*pulse);
        stroke(tint,beam*1.4,.56*pulse);
        stroke(tint,beam,min(1,1.75*pulse));
        stroke(hot,beam*.32,pulse*.96);
        for(const q of [topA,topB])halo(q,unit*35,unit*35,tint,pulse*energy*.66);
      }
      c.restore();
      // A single unbroken, neutral white timing line on top of all pulses.
      laser(left,right,'#ffffff',max(2.05,unit*2.95),.74);
    }
    // With a vertical projection axis both circular rims share exactly
    // the same screen X extrema. Shade the tube between these two tangents.
    function wick({bottom,top},hue){
      let left=0,right=0;
      for(let i=1;i<top.length;i++){
        if(top[i].x<top[left].x)left=i;
        if(top[i].x>top[right].x)right=i;
      }
      const a=top[left],b=top[right],w=b.x-a.x;
      const shine=gradient(a.x,0,b.x,0,[hue+'a0',hue,'#fff8ec',hue,hue+'8c']);
      fill([a,b,bottom[right],bottom[left]],shine);
      fill(top,hue);fill(bottom,hue);
      // Keep a fine colored silhouette on distant, subpixel cylinders.
      const mid=ring=>xy((ring[left].x+ring[right].x)/2,(ring[left].y+ring[right].y)/2);
      const from=mid(top),to=mid(bottom);
      alpha(.15,()=>line(from,to,hue,w+2.7*unit));
      if(w<1.6)line(from,to,hue,max(.94,w*.84));
    }
    function pillar(n,y,k,opacity){
      const hue=color(n.sign);
      const {top, bottom, upper, lower}=Market.projectCandle(p,y,n.candle);
      const w=clamp(1.6*k*unit,.75,2.3);
      alpha(opacity,()=>{
        wick(upper,hue);wick(lower,hue);
        const light=p(0,y,(n.z+n.base)*.5);
        halo(light,ball*1.65*k,abs(bottom[0].y-top[0].y)*.86,hue,.18);
        fill([top[0],top[3],bottom[3],bottom[0]],hue+'1c',hue+'59',w*.58);
        fill([top[0],top[1],bottom[1],bottom[0]],hue+'54',hue+'da',w);
        const fade=gradient(top[1].x,0,top[2].x,0,[hue+'65',hue+'24',hue+'5e']);
        fill([top[1],top[2],bottom[2],bottom[1]],fade,hue+'ed',w);
        fill(top,hue+'26',hue+'b0',w*.84);
        fill(bottom,hue+'21',hue+'a8',w*.84);
        line(bottom[0],bottom[1],hue,w);line(bottom[1],bottom[2],hue,w);
        line(top[3],bottom[3],hue+'8c',w*.77);
        line(top[1],bottom[1],'#ffffff87',.65*unit);
      });
    }
    function orb(a,r,sign,strength=1){
      const shade=bulb(sign);
      if(strength>0)halo(a,r*2.15,r*2.15,shade,(sign?.3:.46)*strength);
      const light=c.createRadialGradient(a.x-r*.36,a.y-r*.55,0,a.x,a.y,r);
      const palette=sign>0?['#fff68a','#ffbc12','#ff7d00','#ff640c','#ffb424','#ffef9b']:
                    sign<0?['#70faff','#00bdff','#0577ef','#1047dc','#04a6ff','#8dfcff']:
                           ['#ffffff','#ffffff','#fcfdff','#dbdfed','#f3f5ff','#ffffff'];
      [0,.32,.61,.82,.95,1].forEach((t,i)=>light.addColorStop(t,palette[i]));
      ellipse(a,r,r,light);
      ring(a,r*.98,sign<0?'#a7fbffde':'#ffffffe0',max(.65,r*.054));
      ellipse(slide(a,-.29*r,-.54*r),.39*r,.203*r,'#ffffffed',-.52);
      if(sign){
        ellipse(slide(a,.57*r,.43*r),.19*r,.054*r,'#ffffffa8',-.82);
        c.beginPath();c.arc(a.x,a.y,r*.86,.17*PI,.69*PI);c.lineWidth=r*.055;
        c.strokeStyle=sign===1?'#fff17dba':'#89eeffcf';c.stroke();
      }
    }
    function melody(points){
      const start=nodes[0],end=nodes.at(-1);
      // A short white trail shows the path already crossed by the gate.
      if(!dark && start.time-time>first){
        const origin=time<=start.time?bead:p(0,start.time-time,start.z);
        const left=p(0,first,max(.07,start.z-.24));
        const stroke=gradient(0,0,origin.x,0,['#ffffff34','#f5f6ffd9','#ffffff']);
        c.beginPath();c.moveTo(left.x,left.y);c.quadraticCurveTo(origin.x*.63,left.y-H*.022,origin.x,origin.y);
        c.strokeStyle=stroke;c.lineWidth=unit*3;c.stroke();
        if(start.time>time)laser(origin,p(0,start.time-time,start.z),color(start.sign),unit*3,.8);
      }
      if(end.time-time<last&&(!dark||time>=end.time)){
        line(p(0,max(first,end.time-time),end.z),p(0,dark?0:last,end.z),'#e9ecff97',unit*2.3);
      }
      for(let i=points.length-1;i>=0;i--){
        const n=points[i],y=n.time-time,cur=p(0,y,n.z);
        if(n.sign&&y>first-.5){
          pillar(n,y,cur.k,passed(n,y) ? .15 : 1);
        }
      }
      // A long sustained note can start outside the frustum. Join its
      // interpolated endpoint to the first visible note, leaving no gap.
      const left=time+first-.15;
      const path=points.slice();
      if(left>start.time && left<end.time){
        path.unshift({time:left,z:heightAt(left)});
      }
      if(dark && time>start.time && time<end.time && time>path.at(-1).time){
        const z=heightAt(time);
        path.push({time,z,sign:Math.sign(z-path.at(-1).z),index:-1});
      }
      for(let i=path.length-1;i>0;i--){
        const n=path[i],prev=path[i-1];
        const a=p(0,prev.time-time,prev.z),b=p(0,n.time-time,n.z);
        const completed=passed(n,n.time-time);
        const width=clamp(4.15*unit*b.k,1.5,7.5);
        if(completed)line(a,b,'#d7dbe68c',width*.74);
        else{
          laser(a,b,color(n.sign),width,1);
          line(a,b,'#ffffff61',width*.31);
        }
      }
      for(let i=points.length-1;i>=0;i--){
        const n=points[i],y=n.time-time,a=p(0,y,n.z);
        if(a.x< -ball||a.x>W+ball)continue;
        const done=passed(n,y);
        const r=ball*min(1.22,a.k)*(n.sign?.85:.49);
        if(done){
          ellipse(a,max(2,r*.33),max(2,r*.33),'#bfc3d1af');
          continue;
        }
        // Let the colored marker meet the bead without a second luminous
        // ring or flare covering the contact point.
        const separation=Math.hypot(a.x-bead.x,a.y-bead.y)/ball;
        const glow=ease((separation-1.2)/1.4);
        if(!dark&&!home&&n.index===run.index&&y<.85&&glow>0){
          const approach=clamp(1-y/.85);
          alpha(glow*ease(approach*3),()=>ring(a,r*(1.16+1.2*(1-approach)), '#fff9',1.24*unit));
        }
        orb(a,r,n.sign,glow);
      }
    }
    function cursor(center){
      const r=ball*.81;
      ellipse(center,r,r,'#ffffff');
      ring(center,r,'#12172480',max(.7,unit*.9));
    }
    function arrival(u){
      const target=p(0,0,heightAt(0)),ground=p(0,0,0),r=ball*.81;
      const pos=xy(target.x*(-.055+1.055*u),ground.y-r-(ground.y-target.y-r)*u**3);
      c.fillStyle='#030305';c.fillRect(0,0,W,H);
      if(u>.38)alpha(ease((u-.38)/.62)*.88,()=>{glass();barrier()});
      cursor(pos);
    }
    this.draw=(rt,t,player,fx,menu,remaining=0)=>{
      if(!resize())return;
      clock=rt;home=menu;run=player;event=fx;age=max(0,clock-fx.at);
      accent=run.streak===2?"#ffca32":run.streak===1?"#c05aff":null;
      if(!home&&remaining>.74){arrival(clamp((Tide.LEAD-remaining)/(Tide.LEAD-.74)));return}
      time=home?Tide.previewTime:t;
      const height=heightAt(time),beam=Market.gateBeam(p,height);
      bead=beam.center;
      const points=visible();
      c.drawImage(stage,0,0,W,H);
      shadows(points);wallText();floor();glass();projections(points);rails();
      if(dark){
        c.save();c.beginPath();c.rect(0,0,bead.x,H);c.clip();melody(points);c.restore();
      }else melody(points);
      barrier();
      line(beam.rear,beam.center,'#ffffff',clamp(unit*1.55,1.08,2.05));
      cursor(beam.center);
    };
  }
}
