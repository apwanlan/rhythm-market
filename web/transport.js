// Browser-made games embed one original recording, not two transcoded tracks.
// This transport presents the same time axis as the native player's padded MP3s.
'use strict';
class BrowserTrack extends EventTarget {
  constructor() {
    super();
    this.muted = false;
    this.paused = true;
    this.ended = false;
    this.speed = 1;
    this.position = 0;
    this.generation = 0;
  }
  get currentTime() {
    if (this.paused) return this.position;
    const elapsed = this.ctx.currentTime - this.startAt;
    return Math.min(this.end, this.origin + (elapsed < 0 ? elapsed : elapsed * this.speed));
  }
  set playbackRate(value) {
    if (!this.paused && this.source && this.speed !== value) {
      if (this.ctx.currentTime >= this.startAt) {
        this.origin = this.currentTime;
        this.startAt = this.ctx.currentTime;
      }
      this.source.playbackRate.value = value;
    }
    this.speed = value;
  }
  set muted(value) {
    this.silent = value;
    if (this.volume) this.volume.gain.value = value ? 0 : 1;
  }
  get muted() { return this.silent; }
  pause() {
    ++this.generation;
    if (!this.paused) this.position = this.currentTime;
    this.paused = true;
    if (this.source) {
      this.source.onended = null;
      this.source.stop();
      this.source.disconnect();
      this.source = null;
    }
  }
  async start(read, part, position, rate) {
    this.pause();
    const id = this.generation;
    if (!this.ctx) {
      this.ctx = new (window.AudioContext || window.webkitAudioContext)();
      this.volume = this.ctx.createGain();
      this.volume.connect(this.ctx.destination);
      this.muted = this.silent;
      this.ctx.onstatechange = () => {
        if (!this.paused && this.ctx.state !== 'running') {
          this.pause();
          this.dispatchEvent(new Event('pause'));
        }
      };
    }
    // Unlock Web Audio synchronously from the Play gesture, even on first decode.
    const ready = this.ctx.resume();
    if (!this.decoding) {
      const text = read('trackFull').trim();
      const bytes = new Uint8Array(Math.floor(text.length * 3 / 4) - (text.endsWith('==') ? 2 : text.endsWith('=') ? 1 : 0));
      for (let i=0, j=0; i<text.length; i+=65536) {
        const piece = atob(text.slice(i, i + 65536));
        for (let k=0; k<piece.length; k++) bytes[j++] = piece.charCodeAt(k);
      }
      this.decoding = this.ctx.decodeAudioData(bytes.buffer).catch(error => {
        this.decoding = null;
        throw error;
      });
    }
    const [, buffer] = await Promise.all([ready, this.decoding]);
    if (id !== this.generation) throw new Error('Interrupted');
    const start = part === 'trackClip' ? Tide.config.clipStart : 0;
    const src = this.ctx.createBufferSource();
    src.buffer = buffer;
    src.connect(this.volume);
    this.origin = Math.max(position, Tide.LEAD);
    this.end = Tide.LEAD + Tide.DURATION;
    this.startAt = this.ctx.currentTime + Math.max(0, Tide.LEAD - position);
    this.speed = src.playbackRate.value = rate;
    this.source = src;
    this.paused = this.ended = false;
    src.onended = () => {
      if (id !== this.generation) return;
      this.position = this.end;
      this.paused = this.ended = true;
    };
    src.start(this.startAt, start + this.origin - Tide.LEAD, Math.max(0, this.end - this.origin));
  }
}

class LocalMusic {
  constructor(track, read) { this.track = track; this.read = read; }
  attach() {} // Keep the file encoded until the player explicitly starts.
  cancel() { this.track.pause(); }
  async play(key, position, rate) {
    let timer;
    try {
      await Promise.race([this.track.start(this.read, key, position, rate),
        new Promise((_, reject) => {timer = setTimeout(() => reject(new Error('Timeout')), 30000);})]);
    } finally { clearTimeout(timer); }
  }
}
