// Finds the beats per minute and the first beat, from what "video.mjs listen" measured.
//   node tempo.mjs DIR [BPM]      with BPM, only close to it
import { readFileSync } from 'node:fs';

const [dir, near] = process.argv.slice(2);
const rows = readFileSync(`${dir}/pulse.txt`, 'utf8').trim().split('\n').map(line => line.split(' ').map(Number));
const RATE = 100; // looks in each second
const seconds = rows.at(-1)[0];
const length = Math.ceil(seconds * RATE) + 1;

/** How much louder the bass gets at each look. */
const bass = new Float64Array(length).fill(-1);
for (const [at, , low] of rows) bass[Math.round(at * RATE)] = Math.max(bass[Math.round(at * RATE)], low);
for (let i = 0; i < length; i++) if (bass[i] < 0) bass[i] = bass[i - 1] ?? 0;
const hits = bass.map((level, i) => (i < 3 ? 0 : Math.max(0, level - bass[i - 3])));

function score(period, first, from = 0, to = seconds) {
  let [sum, count] = [0, 0];
  for (let at = first + Math.ceil((from - first) / period) * period; at < to; at += period) {
    sum += hits[Math.round(at * RATE)] ?? 0;
    count++;
  }
  return sum / Math.max(count, 1);
}

function bestFirst(period, from, to) {
  let best = { score: -1 };
  for (let first = 0; first < period; first += 1 / RATE) {
    const value = score(period, first, from, to);
    if (value > best.score) best = { score: value, first };
  }
  return best;
}

const [low, high] = near ? [near - 3, +near + 3] : [70, 200];
const found = [];
for (let bpm = low; bpm <= high; bpm += near ? 0.01 : 0.04) found.push({ bpm, ...bestFirst(60 / bpm) });
found.sort((a, b) => b.score - a.score);
const different = [];
for (const one of found) {
  if (different.length < 5 && different.every(other => Math.abs(other.bpm - one.bpm) > 1)) different.push(one);
}
console.log('candidates (the half and the double of the real one also score high):');
for (const { bpm, first, score } of different) {
  console.log(`  ${bpm.toFixed(2)} BPM, first beat at ${first.toFixed(2)} s, score ${score.toFixed(4)}`);
}

const { bpm, first } = different[0];
const period = 60 / bpm;
console.log(`\nfirst beat every 15 s with ${bpm.toFixed(2)} BPM (if it drifts, the tempo is not exact or changes):`);
for (let from = 0; from + 15 <= seconds; from += 15) {
  const part = bestFirst(period, from, from + 15);
  console.log(`  ${String(from).padStart(3)} s: ${part.first.toFixed(2)}  (${part.score.toFixed(4)})`);
}
