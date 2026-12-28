// A fresh worker owns the Wasm heap for one song. Terminating it cancels
// analysis and allows the browser to reclaim the entire heap immediately.
'use strict';
self.onmessage = async function ({data: {moduleBytes, left, right}}) {
  try {
    const {instance} = await WebAssembly.instantiate(moduleBytes, {env:{progress: value => postMessage({value})}});
    const wasm = instance.exports;
    const ptr = wasm.reserve(left.length);
    if (!ptr) throw new Error('invalid sample count');
    const samples = new Float32Array(wasm.memory.buffer, ptr, 2 * left.length);
    for (let i = 0; i < left.length; i++) {
      samples[i*2] = left[i];
      samples[i*2+1] = right ? right[i] : left[i];
    }
    const out = wasm.analyze();
    // analyze() may grow memory, so obtain a fresh view.
    const data = new Uint8Array(wasm.memory.buffer, out, wasm.result_len());
    const result = JSON.parse(new TextDecoder().decode(data));
    postMessage(typeof result === 'string' ? {error:result} : {result});
  } catch (_) {
    postMessage({error:'这台设备无法完成分析，请试试更短的音乐，或更新浏览器。'});
  }
};
