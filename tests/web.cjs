// Run after python3 web/build.py. Uses only Node.js 18+ and a calibration signal.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const html = fs.readFileSync(path.resolve(__dirname,'../dist/web/index.html'),'utf8');
const item = id => html.match(new RegExp('id="'+id+'">([\\s\\S]*?)</script>'))[1];
for (const tag of html.matchAll(/<script>([\s\S]*?)<\/script>/g)) new vm.Script(tag[1]);
new vm.Script(item('worker'));
const template = Buffer.from(item('template'),'base64').toString('utf8');
assert(!/<(?:link|script|img)[^>]+(?:src|href)="https?:/i.test(html));
assert(html.includes("connect-src 'none'") && template.includes("connect-src 'none'"));
assert(template.includes('id="trackFull">__FULL__</script>'));
assert(template.includes('id="consent"'));
for (const tag of template.matchAll(/<script>([\s\S]*?)<\/script>/g)) new vm.Script(tag[1]);
const mod = new WebAssembly.Module(Buffer.from(item('wasm'),'base64'));
assert.deepEqual(WebAssembly.Module.imports(mod).map(x=>x.name), ['progress']);
function measure(signal) {
  const progress=[];
  const wasm = new WebAssembly.Instance(mod,{env:{progress:v=>progress.push(v)}}).exports;
  assert.equal(wasm.reserve(1),0);
  assert.equal(wasm.reserve(16000*721),0);
  const offset = wasm.reserve(signal.length/2);
  assert(offset);
  new Float32Array(wasm.memory.buffer, offset,signal.length).set(signal);
  const p = wasm.analyze();
  return {progress,result:JSON.parse(new TextDecoder().decode(new Uint8Array(wasm.memory.buffer,p,wasm.result_len())))};
}
const input = new Float32Array(16000*28*2);
assert.match(measure(input).result,/静音/);
for(let i=0; i<input.length/2; i++){
  const hz = Math.floor(i/6400)%2?300:520;
  input[i*2] = input[i*2+1] = .4 * Math.sin(2*Math.PI*hz*i/16000);
}
const {progress,result:[chart,clip,preview]} = measure(input);
assert.equal(chart.duration,28);
assert(chart.notes.length>40 && chart.beats.length>0);
assert(progress.length>10 && progress.every((v,i)=>i===0||v>=progress[i-1]));
assert(clip>=0 && clip<=3 && preview>=clip && preview<clip+25);
const engine=fs.readFileSync(path.join(__dirname,'../assets/engine.js'),'utf8');
const fields={gameConfig:{clipStart:clip,duration:28,lead:2.5,preview},notes:chart.notes,beats:chart.beats};
const ctx={document:{getElementById:id=>({textContent:JSON.stringify(fields[id])})}};
vm.runInNewContext(engine,ctx);
for(const part of [false,true]){
  const game=ctx.Tide;
  game.selectPart(part);
  const demo=new game.Run(true);
  demo.step(game.DURATION);
  assert(game.maximum>0 && demo.score===game.maximum);
}
console.log('Offline maker passed Wasm, silence, progress, timing and engine checks.');
