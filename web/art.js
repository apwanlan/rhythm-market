// Decorative projection only. The export uses the game's unmodified renderer.
(() => {
  'use strict';
  const canvas=document.getElementById('trackArt'), ctx=canvas.getContext('2d');
  if (!ctx) return;
  const motion=matchMedia('(prefers-reduced-motion: reduce)');
  const band=[3,3,4,5,3,5,6,9,7,6,8,11,10,12,9,8,9,6,7,8,11,10,8,7,9,10];
  const orange='#ff9948', blue='#3aaaff', aqua='#51ffce', coral='#ff694d';
  const arc=2*Math.PI;
  const rgba=(hex,a)=>hex+Math.max(0,Math.min(255,Math.round(255*a))).toString(16).padStart(2,'0');
  const path=(v,stroke,width=1,fill=null)=>{
    ctx.beginPath();ctx.moveTo(...v[0]);
    for(let i=1;i<v.length;i++) ctx.lineTo(...v[i]);
    if(fill){ctx.closePath();ctx.fillStyle=fill;ctx.fill();}
    if(stroke){ctx.lineWidth=width;ctx.strokeStyle=stroke;ctx.stroke();}
  };
  function glow(x,y,r,col,power=1) {
    const g=ctx.createRadialGradient(x,y,0,x,y,r);
    g.addColorStop(0,rgba(col,power));g.addColorStop(.23,rgba(col,power*.48));
    g.addColorStop(1,rgba(col,0));ctx.fillStyle=g;ctx.fillRect(x-r,y-r,r*2,r*2);
  }
  function dot(x,y,r,c) {
    ctx.fillStyle=c;ctx.beginPath();ctx.arc(x,y,r,0,arc);ctx.fill();
  }
  function gradient(a,b,stops){
    const g=ctx.createLinearGradient(...a,...b);
    for(let i=0; i<stops.length; i++)g.addColorStop(i/(stops.length-1),stops[i]);
    return g;
  }
  // Oblique projection onto the moving grid. Each candle has a square footprint.
  const at=(u,d=0,h=0)=>[12+u*44+d*52,395-7.9*u+d*38-h];
  const price=u=>35+band[u]*17;
  const coords=i=>at(i,0,price(i));
  let pixels,displayWidth,displayHeight;
  function scene(x) {
    const c=ctx;
    c.lineJoin=c.lineCap='round';
    const to=Math.floor(x),q=x-to, y=price(to)*(1-q)+price(to+1)*q;
    const [cx,cy]=at(x,0,y);
    glow(525,230,310,'#0c7c75',.13);glow(315,300,260,'#264588',.18);
    for(let i=-2;i<22;i++){
      path([at(i,-1,-16),at(i,-1,342)],'#a3dfff0d',.8);
    }
    for(let h=0;h<=350;h+=40) {
      c.setLineDash([4,8]);path([at(-2,-1,h),at(23,-1,h)],'#b3e7ff20',.85);c.setLineDash([]);
    }
    for(let i=0;i<90;i++){
      const f=Math.abs(Math.sin(567*i))*1.18;
      dot((i*483.38)%830,(i*173.48)%471,f,'#a8f4ff41');
    }
    // A second, distant candlestick series gives the back wall a faint skyline.
    for(let i=0;i<54;i++){
      const u=i*.38,h=128+60*Math.sin(i*.21)+30*Math.sin(i*3.27);
      const [a,b]=at(u,-1.3,h),color=i%5<2?coral:aqua;
      path([[a,b-32],[a,b+34]],rgba(color,.1),1);
      c.fillStyle=rgba(color,.065);c.fillRect(a-3,b-12,6,15+i%7*3);
    }
    for(let i=-2;i<24;i++){
      const u=i+.25,v=u+1,col=band[i+1]>band[i]?orange:blue;
      const a=at(u,-1),b=at(v,-1),d=at(u,1),e=at(v,1);
      const grad=gradient(a,d,[rgba(col,.06),rgba(col,.28),rgba(col,.13)]);
      path([a,b,e,d],rgba(col,.65),1,grad);
      path([a,b],rgba(col,.9),2);path([d,e],rgba(col,.95),2);
      path([d,e,[e[0],e[1]+9],[d[0],d[1]+9]],rgba(col,.18),.8,rgba(col,.11));
      path([at(i,0,0),at(i,0,-86)],rgba(col,.07));
    }
    for(let j=-2;j<3;j++)path([at(-2,j*.29),at(23,j*.29)],'#c1ecff12',.7);
    const pane=[at(x,-1),at(x,-1,289),at(x,1,289),at(x,1)];
    path(pane,null,0,gradient(pane[1],pane[3],['#94ffe52a','#77efff0a','#40ebed2a']));
    c.shadowColor=aqua;c.shadowBlur=10;
    path(pane.slice(0,3),'#8fffe5',2);
    path([pane[1],pane[0]],'#92f6e6',2);
    c.shadowBlur=0;
    const w=.178;
    for(let i=1;i<band.length-1;i++){
      const top=price(i),bottom=price(i-1), hi=Math.max(top,bottom),lo=Math.min(top,bottom);
      const col=top>bottom?coral:aqua;
      const [ax,ay]=at(i),[bx,by]=at(i,0,top);
      c.setLineDash([2.5,5.5]);path([[ax,ay],[bx,by]],rgba(col,.53),1.2);c.setLineDash([]);
      c.beginPath();c.ellipse(ax,ay,7.2,3.5,-.15,0,arc);c.strokeStyle=rgba(col,.82);c.lineWidth=1.15;c.stroke();
      glow(ax,ay,18,col,.48);dot(ax,ay,2,'#ecffff');
      const z=hi+17+13*Math.sin(i*45)**2;
      path([at(i,0,lo-23),at(i,0,z)],rgba(col,.96),2);
      glow(...at(i,0,(hi+lo)/2),54,col,.22);
      const pt=(a,b,h)=>at(i+a*w,b*w,h);
      const a=pt(-1,1,hi),b=pt(1,1,hi),d=pt(-1,-1,hi),e=pt(1,-1,hi);
      const l=pt(-1,1,lo),r=pt(1,1,lo);
      path([d,a,l,pt(-1,-1,lo)],rgba(col,.98),.88,rgba(col,.50));
      path([a,b,r,l],rgba(col,.97),1,gradient(a,l,[rgba(col,.93),rgba(col,.54),rgba(col,.8)]));
      path([a,b,e,d],'#ffffff99',.9,rgba(col,.96));
      path([a,l],'#ffffffa6',1);
    }
    c.globalCompositeOperation='lighter';
    for(let i=1;i<band.length-1;i++){
      const up=band[i+1]>band[i], color=up?'#ff5132':'#19deb2';
      const a=coords(i), b=coords(i+1);
      path([a,b],rgba(color,.12),11);path([a,b],rgba(color,.33),5);
      path([a,b],rgba(color,.91),2);
      const [u,v]=a;
      glow(u,v,20,color,.58);dot(u,v,5.3,'#ffffffa0');dot(u,v,3.9,color);
    }
    c.globalCompositeOperation='source-over';
    path([at(x,0,0),at(x,0,289)],'#d3fff4aa',1.5);
    path([at(x,-1,y),at(x,0,y)],'#f5ffff',1.6);
    c.shadowColor=aqua;c.shadowBlur=14;
    path(pane.slice(2),'#6dfdd2',3);
    path([pane[3],pane[0]],'#ffffff',3.7);
    c.shadowBlur=0;
    glow(cx,cy,67,aqua,.6);glow(cx,cy,23,'#ffffff',.95);
    dot(cx,cy,8.4,'#ffffff');
    c.globalCompositeOperation='destination-in';
    c.fillStyle=gradient([0,0],[840,0],['#fff0','#ffff','#ffff','#ffff','#ffff','#fff0']);
    c.fillRect(0,0,840,480);
    c.fillStyle=gradient([0,0],[0,480],['#fff0','#ffff','#ffff','#ffff','#ffff','#ffff','#ffff','#ffff','#ffff','#fff0']);
    c.fillRect(0,0,840,480);
    c.globalCompositeOperation='source-over';
  }
  function measure(){
    const box=canvas.getBoundingClientRect();
    pixels=Math.min(2,window.devicePixelRatio||1);
    displayWidth=canvas.width=Math.round(box.width*pixels);
    displayHeight=canvas.height=Math.round(box.height*pixels);
    draw();
  }
  let last=0;
  function draw(ms=0){
    if(!displayWidth||!displayHeight)return;
    ctx.setTransform(1,0,0,1,0,0);
    ctx.clearRect(0,0,displayWidth,displayHeight);
    ctx.setTransform(displayWidth/840,0,0,displayHeight/510,0,displayHeight*.05);
    scene(motion.matches?9.42:9.42+2.52*Math.sin(ms*.00061));
  }
  function frame(ms){
    if(!motion.matches&&!document.hidden&&!document.querySelector('dialog[open]')&&ms-last>42){
      last=ms; draw(ms);
    }
    if(!motion.matches)requestAnimationFrame(frame);
  }
  new ResizeObserver(measure).observe(canvas);
  measure();frame(0);
  motion.addEventListener('change',()=>{if(motion.matches)draw();else frame(0);});
})();
