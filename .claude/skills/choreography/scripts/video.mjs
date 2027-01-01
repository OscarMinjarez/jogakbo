// Plays a YouTube video in its own player, in an invisible and muted browser. It is not downloaded.
//   node video.mjs info   ID DIR                          title, length and size
//   node video.mjs listen ID DIR                          loudness of all of it -> DIR/pulse.txt
//   node video.mjs photos ID DIR BPM FIRST [FROM COUNT]   a photo of each half beat -> DIR/hits/h_NNNN.jpg
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const [action, id, folder, ...numbers] = process.argv.slice(2);
if (!/^[\w-]{11}$/.test(id ?? '') || !folder || !['info', 'listen', 'photos'].includes(action)) {
  console.error('usage: video.mjs info|listen|photos VIDEO_ID DIR [BPM FIRST [FROM COUNT]]');
  process.exit(1);
}
const USUAL_BROWSER = {
  win32: 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  darwin: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  linux: '/usr/bin/chromium',
};
const BROWSER = process.env.BROWSER_PATH ?? USUAL_BROWSER[process.platform];
const PORT = 9377;
const dir = resolve(folder);
mkdirSync(`${dir}/hits`, { recursive: true });
const wait = ms => new Promise(done => setTimeout(done, ms));

const browser = spawn(BROWSER, [
  '--headless=new', '--mute-audio', '--no-first-run', '--window-size=1280,900',
  // so that the dock does not believe that the user is playing it
  '--disable-features=HardwareMediaKeyHandling,MediaSessionService,GlobalMediaControls',
  '--autoplay-policy=no-user-gesture-required',
  `--remote-debugging-port=${PORT}`, `--user-data-dir=${dir}/profile`, 'about:blank',
], { stdio: 'ignore' });

async function connect() {
  let page;
  for (let i = 0; i < 40 && !page; i++) {
    await wait(500);
    try {
      page = (await (await fetch(`http://127.0.0.1:${PORT}/json`)).json()).find(tab => tab.type === 'page');
    } catch {}
  }
  if (!page) throw new Error('the browser did not open');
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise(done => (socket.onopen = done));
  let last = 0;
  const waiting = new Map();
  socket.onmessage = message => {
    const data = JSON.parse(message.data);
    waiting.get(data.id)?.(data.result ?? data.error);
    waiting.delete(data.id);
  };
  const send = (method, params = {}) => new Promise(done => {
    waiting.set(++last, done);
    socket.send(JSON.stringify({ id: last, method, params }));
  });
  /** Runs a function in the page. */
  const run = async (task, ...values) => {
    const expression = `(${task})(...${JSON.stringify(values)})`;
    const reply = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (reply.exceptionDetails) throw new Error(reply.exceptionDetails.exception?.description ?? 'error in the page');
    return reply.result?.value;
  };
  return { send, run };
}

async function open({ send, run }) {
  await send('Page.enable');
  await send('Page.navigate', { url: `https://www.youtube.com/watch?v=${id}` });
  await wait(9000);
  for (let i = 0; i < 90 && await run(() => !!document.querySelector('.ad-showing')); i++) await wait(1000);
  const info = await run(async () => {
    const video = document.querySelector('video');
    const error = document.querySelector('.ytp-error')?.innerText;
    if (!video || error) return { error: error ?? 'there is no video' };
    video.muted = true;
    await video.play().catch(() => {});
    await new Promise(done => setTimeout(done, 2000));
    video.pause();
    const style = document.createElement('style');
    style.textContent = '.html5-video-player>*:not(.html5-video-container){display:none!important}';
    document.head.append(style);
    window.scrollTo(0, 0);
    return { title: document.title, seconds: video.duration, size: `${video.videoWidth}x${video.videoHeight}` };
  });
  if (info.error) throw new Error(info.error);
  console.log(JSON.stringify(info));
  return info;
}

/** Each line: second, loudness, loudness of the bass. */
async function listen({ run }, seconds) {
  await run(() => {
    const video = document.querySelector('video');
    const audio = new AudioContext();
    const source = audio.createMediaElementSource(video);
    const low = audio.createBiquadFilter();
    low.type = 'lowpass';
    low.frequency.value = 130;
    const [all, bass] = [audio.createAnalyser(), audio.createAnalyser()];
    all.fftSize = bass.fftSize = 512;
    const silence = audio.createGain();
    silence.gain.value = 0;
    source.connect(all).connect(silence);
    source.connect(low).connect(bass).connect(silence);
    silence.connect(audio.destination);
    const wave = new Float32Array(512);
    const loudness = node => {
      node.getFloatTimeDomainData(wave);
      return Math.sqrt(wave.reduce((sum, x) => sum + x * x, 0) / wave.length);
    };
    window.rows = [];
    const look = () => window.rows.push([video.currentTime, loudness(all), loudness(bass)]);
    video.muted = false;
    video.volume = 1;
    video.currentTime = 0;
    video.playbackRate = 1;
    audio.resume();
    video.play();
    setInterval(look, 8);
  });
  let [last, stuck] = [-1, 0];
  while (last < seconds - 1.5) {
    await wait(Math.min(10000, Math.max(1000, (seconds - last - 1) * 1000)));
    const [now, ended] = await run(() => {
      const video = document.querySelector('video');
      return [video.currentTime, video.ended];
    });
    // the next video would start by itself
    if (ended || now < last) break;
    console.log(`${now.toFixed(0)} s of ${seconds.toFixed(0)}`);
    stuck = now === last ? stuck + 1 : 0;
    if (stuck === 4) {
      console.log('the video does not go on: only that part was measured');
      break;
    }
    if (stuck) await run(() => { document.querySelector('video').play(); });
    last = now;
  }
  await run(() => document.querySelector('video').pause());
  const total = await run(() => window.rows.length);
  let text = '';
  for (let i = 0; i < total; i += 2000) {
    text += await run(from => window.rows.slice(from, from + 2000)
      .map(row => row.map(x => x.toFixed(4)).join(' ') + '\n').join(''), i);
  }
  writeFileSync(`${dir}/pulse.txt`, text);
  console.log(`${total} lines in pulse.txt`);
}

async function photos({ send, run }, seconds) {
  const [bpm, first, from = 0, count = Infinity] = numbers.map(Number);
  if (!(bpm > 0) || !(first >= 0)) throw new Error('photos needs BPM and FIRST');
  const last = Math.min(from + count, Math.floor((seconds - 0.5 - first) * bpm / 30));
  for (let i = from; i < last; i++) {
    const file = `${dir}/hits/h_${String(i).padStart(4, '0')}.jpg`;
    if (existsSync(file)) continue; // it can be stopped and go on later
    const box = await run(async at => {
      const video = document.querySelector('video');
      video.pause();
      await new Promise(done => {
        video.addEventListener('seeked', done, { once: true });
        setTimeout(done, 8000);
        video.currentTime = at;
      });
      await new Promise(done => setTimeout(done, 90));
      const { x, y, width, height } = video.getBoundingClientRect();
      return { x, y, width, height };
    }, first + i * 30 / bpm);
    const clip = { ...box, scale: 640 / box.width };
    const shot = await send('Page.captureScreenshot', { format: 'jpeg', quality: 80, clip });
    writeFileSync(file, Buffer.from(shot.data, 'base64'));
    if (i % 50 === 0) console.log(`${i} of ${last}`);
  }
}

let page;
try {
  page = await connect();
  const { seconds } = await open(page);
  if (action === 'listen') await listen(page, seconds);
  if (action === 'photos') await photos(page, seconds);
} catch (error) {
  console.error(String(error));
  process.exitCode = 1;
} finally {
  await Promise.race([page?.send('Browser.close'), wait(2000)]);
  await wait(500);
  browser.kill();
  process.exit();
}
