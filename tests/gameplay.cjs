/** Dependency-free regression tests. Times and values below are arbitrary game fixtures. */
const fs = require('node:fs'), path=require('node:path'), vm=require('node:vm');
const assert=require('node:assert/strict');
const base=path.join(__dirname,'..','assets');
for(const file of fs.readdirSync(base).filter(x=>x.endsWith('.js'))){
  new vm.Script(fs.readFileSync(path.join(base,file),'utf8'),{filename:file});
}
const chart=[[0,50],[40,60],[60,48],[80,48],[100,49],[115,55],[128,50],[160,55],[200,51]];
function boot(data=chart,config={title:'Test',duration:3,lead:2.5,clipStart:null,preview:0},beats=[]){
  let fields={gameConfig:config,notes:data,beats};
  const ctx={document:{getElementById:key=>({textContent:JSON.stringify(fields[key])})}};
  vm.runInNewContext(fs.readFileSync(path.join(base,'engine.js'),'utf8'),ctx);
  return ctx.Tide;
}
const t=boot(),M=require('../assets/market.js');
assert.equal(t.tiles[0].start,.1);assert.equal(t.tiles[0].end,.45);
assert.equal(t.tiles[1].start,.45);assert.equal(t.tiles[2].sign,0);assert.equal(t.tiles[3].auto,true);
assert.equal(t.chart.length,7);assert.equal(t.maximum,9);assert.equal(t.manualCount,6);
assert.equal(t.rating(50,100,1),0);assert.equal(t.rating(60,100,2),1);
assert.equal(t.rating(90,100,2),2);assert.equal(t.rating(91,100,2),3);
assert.equal(t.rating(100,100,3),null);
assert.deepEqual([...t.levels[1].speeds],[.25,.5,1]);
assert.equal(t.levels[2].fixed,1.5);assert.equal(t.levels[3].fixed,1);
assert.equal(M.camera(400,700,true).gate,2/3);
assert(Number.isFinite(M.series(t).heightAt(0)));
let run=new t.Run();
run.step(.11,1);run.step(.20,1);run.step(.45);
assert.equal(run.hits,1);assert.equal(run.score,1);
run=new t.Run();run.step(.11,1);run.step(.28,-1);run.step(.45);
assert.equal(run.misses,1);assert.equal(run.score,0);
run=new t.Run(true);const hits=run.step(3).events.filter(e=>e.kind==='hit');
assert.equal(hits[4].gain,1);assert.equal(hits[5].gain,2);assert.equal(run.score,9);
const keys=new t.Directions();assert.equal(keys.down('KeyA',1),1);assert.equal(keys.up('KeyA'),0);
assert.equal(keys.select(-1),-1);
for(const file of process.argv.slice(2)){
  const text=fs.readFileSync(file,'utf8');
  const from=id=>JSON.parse(text.match(new RegExp('id="'+id+'">([^<]+)</script>'))[1]);
  const cfg=from('gameConfig'),game=boot(from('notes'),cfg,from('beats'));
  for(const part of (cfg.clipStart==null?[false]:[false,true])){
    game.selectPart(part);
    assert(game.chart.length>0);
    const demo=new game.Run(true);demo.step(game.DURATION);
    assert.equal(demo.index,game.chart.length);assert.equal(demo.score,game.maximum);
    let angle=M.series(game).heightAt(0);assert(Number.isFinite(angle));
    for(let i=0;i<game.tiles.length;i++){
      const z=game.tiles[i];assert(z.start>=0&&z.start<=z.end&&z.end<=game.DURATION);
      if(i>0)assert.equal(z.start,game.tiles[i-1].end);
    }
    const idle=new game.Run();idle.step(game.DURATION);assert.equal(idle.misses,game.manualCount);
  }
}
console.log('Game engine, input, scoring, 90% boundary and full-play regression passed.');
