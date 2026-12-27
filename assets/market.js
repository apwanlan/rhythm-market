/* World axes: X runs from the rear wall (-1) to the front (+1),
   Y is elapsed song time and Z is the common height on both vertical planes. */
const Market=(()=>{
  function camera(w,h,dark=false){
    const compact=Math.min(1,Math.max(0,(1.45-w/h)/.82));
    const gate=dark?2/3:.265-.049*compact;
    const depth=dark?.108:.15-.015*compact, width=dark?.106-.032*compact:.145-.035*compact;
    const focal=1.54, pace=dark?.285+.15*compact:.356+.188*compact;
    // Raise the eye and shift the horizon together, keeping the near gate
    // corner anchored above the controls. Portrait gets a little more floor.
    const lift=.15+.03*compact;
    const horizon=.52-lift, eye=.39+lift*(1-depth);
    function project(x,y,z){
      const k=1/(1-depth*x+pace*y);
      return {x:w*(gate+width*x+focal*pace*y)*k,y:h*(horizon+(eye-.8*z)*k),k};
    }
    // Intersect a screen column with a plane at constant X.
    const along=(x,u)=>(u*(1-depth*x)-gate-width*x)/(pace*(focal-u));
    return {project,along,gate,focal};
  }
  // Constant Y edges run all the way from the back wall to the front edge
  // of the floor. At time === start or end the edge coincides with the gate's foot.
  function floorTile(p,zone,time){
    const a=zone.start-time,b=zone.end-time;
    return [p(-1,a,0),p(-1,b,0),p(1,b,0),p(1,a,0)];
  }
  // Plane of the gate is Y=0. The white guide stops at the bead;
  // perspective makes the X-axis look slightly tilted away from eye level.
  function gateBeam(p,z){
    return {rear:p(-1,0,z),center:p(0,0,z)};
  }
  // All lengths are in stage coordinates. The square body spans the actual
  // pitch change. The two decorative wicks are excluded from the chart.
  const half=.027, radius=half*.12;
  const square=[[-half,-half],[half,-half],[half,half],[-half,half]];
  const circle=Array.from({length:12},(_,i)=>{
    const angle=i*Math.PI/6;
    return [radius*Math.cos(angle),radius*Math.sin(angle)];
  });
  function candle(node){
    const low=Math.min(node.base,node.z),high=Math.max(node.base,node.z);
    const length=Math.min(.132,.061+.18*(high-low));
    const upper=Math.min(.96,high+length*(node.sign>0?1:.76));
    const lower=Math.max(.04,low-length*(node.sign<0?1:.76));
    return {low,high,upper,lower,half};
  }
  function projectCandle(p,y,body){
    const slice=(shape,z)=>shape.map(([x,dy])=>p(x,y+dy,z));
    const wick=(a,b)=>({bottom:slice(circle,a),top:slice(circle,b)});
    return {bottom:slice(square,body.low),top:slice(square,body.high),
      lower:wick(body.lower,body.low),upper:wick(body.high,body.upper)};
  }
  function series(song){
    const z=pitch=>.21+(pitch-song.lowest)*.602/(song.span||1);
    const nodes=song.points.map(({time,index,pitch,sign,previous})=>{
      const n={time,index,sign,z:z(pitch),base:z(previous)};
      if(sign)n.candle=candle(n);
      return n;
    });
    function lowerBound(t){
      let lo=0,hi=nodes.length;
      while(lo<hi){
        const m=(lo+hi)>>>1;
        if(nodes[m].time<t)lo=m+1;else hi=m;
      }
      return lo;
    }
    function heightAt(t){
      const i=lowerBound(t);
      if(i===0&&nodes[0].time===0)return nodes[0].z;
      if(i===0)return nodes[0].base+(nodes[0].z-nodes[0].base)*Math.min(1,Math.max(0,t/nodes[0].time));
      if(i===nodes.length)return nodes.at(-1).z;
      const a=nodes[i-1],b=nodes[i];
      return a.z+(b.z-a.z)*(t-a.time)/(b.time-a.time);
    }
    return {nodes,heightAt,lowerBound};
  }
  return {camera,series,floorTile,gateBeam,projectCandle};
})();
if(typeof module!=='undefined')module.exports=Market;
