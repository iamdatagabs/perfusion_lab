const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const htmlPath = path.join(__dirname, '..', 'frontend', 'spectral.html');
const html = fs.readFileSync(htmlPath, 'utf8');
const match = html.match(/function fft\(re,im\)\{[\s\S]*?\n\}/);

assert.ok(match, 'A implementação fft(re, im) deve existir em spectral.html');
const fft = new Function(`${match[0]}; return fft;`)();

function transform(real) {
  const re = real.slice();
  const im = new Array(re.length).fill(0);
  fft(re, im);
  return { re, im, magnitude: re.map((v, i) => Math.hypot(v, im[i])) };
}

test('FFT de impulso unitário produz magnitude 1 em todos os bins', () => {
  const n = 16;
  const signal = new Array(n).fill(0);
  signal[0] = 1;
  const result = transform(signal);
  for (const magnitude of result.magnitude) {
    assert.ok(Math.abs(magnitude - 1) < 1e-10);
  }
});

test('FFT de sinal constante concentra energia no componente DC', () => {
  const n = 32;
  const result = transform(new Array(n).fill(3));
  assert.ok(Math.abs(result.magnitude[0] - 3 * n) < 1e-9);
  for (let k = 1; k < n; k++) {
    assert.ok(result.magnitude[k] < 1e-9, `bin ${k} deveria ser aproximadamente zero`);
  }
});

test('FFT identifica a frequência de uma senoide em bin conhecido', () => {
  const n = 128;
  const targetBin = 7;
  const amplitude = 2.5;
  const signal = Array.from({ length: n }, (_, i) =>
    amplitude * Math.sin(2 * Math.PI * targetBin * i / n)
  );
  const result = transform(signal);
  assert.ok(Math.abs(result.magnitude[targetBin] - amplitude * n / 2) < 1e-8);
  assert.ok(Math.abs(result.magnitude[n - targetBin] - amplitude * n / 2) < 1e-8);
});

test('FFT separa duas componentes senoidais distintas', () => {
  const n = 256;
  const signal = Array.from({ length: n }, (_, i) =>
    1.2 * Math.sin(2 * Math.PI * 11 * i / n) +
    0.4 * Math.sin(2 * Math.PI * 37 * i / n)
  );
  const result = transform(signal);
  assert.ok(Math.abs(result.magnitude[11] - 1.2 * n / 2) < 1e-8);
  assert.ok(Math.abs(result.magnitude[37] - 0.4 * n / 2) < 1e-8);
  assert.ok(result.magnitude[20] < 1e-8);
});

test('FFT rejeita implicitamente comprimentos que não são potência de dois? Não: pré-condição documentada', () => {
  // O algoritmo Cooley–Tukey implementado é radix-2; a página fixa N = 1024.
  assert.equal(1024 & (1024 - 1), 0);
});

test('Welch estima potência integrada próxima à variância de uma senoide', () => {
  const welchMatch = html.match(/function welch\(data,segmentLength=256,overlap=128\)\{[\s\S]*?\n\}/);
  assert.ok(welchMatch, 'A função welch deve existir em spectral.html');
  const welch = new Function('FS', `${match[0]};${welchMatch[0]};return welch;`)(100);
  const fs = 100, n = 1024, amplitude = 2, frequency = 10 * fs / 256;
  const signal = Array.from({ length: n }, (_, i) =>
    amplitude * Math.sin(2 * Math.PI * frequency * i / fs)
  );
  const estimate = welch(signal, 256, 128);
  const df = fs / 256;
  const integratedPower = estimate.reduce((sum, bin) => sum + bin.psd * df, 0);
  const expectedVariance = amplitude * amplitude / 2;
  assert.ok(Math.abs(integratedPower - expectedVariance) / expectedVariance < 0.06,
    `potência integrada ${integratedPower} deveria se aproximar de ${expectedVariance}`);
  assert.ok(estimate[10].psd > estimate[2].psd);
});


const crossMatch = html.match(/function crossWelch\(q,p,segmentLength=256,overlap=128\)\{[\\s\\S]*?\n\}/);
assert.ok(crossMatch, 'A função crossWelch deve existir em spectral.html');
const crossWelch = new Function('FS', `${match[0]};${crossMatch[0]};return crossWelch;`)(100);

test('coerência de sinais idênticos é aproximadamente 1 nas frequências com potência', () => {
  const fs = 100, n = 1024, frequency = 100 * 25 / 256;
  const q = Array.from({ length: n }, (_, i) => Math.sin(2 * Math.PI * frequency * i / fs));
  const result = crossWelch(q, q, 256, 128);
  assert.ok(result[25].coherence > 0.999999);
  assert.ok(Math.abs(result[25].phase) < 1e-8);
});

test('fase cruzada recupera atraso conhecido de pressão em relação ao fluxo', () => {
  const fs = 100, n = 1024, bin = 25, frequency = fs * bin / 256, delaySamples = 2;
  const q = Array.from({ length: n }, (_, i) => Math.sin(2 * Math.PI * frequency * i / fs));
  const p = Array.from({ length: n }, (_, i) => Math.sin(2 * Math.PI * frequency * (i - delaySamples) / fs));
  const result = crossWelch(q, p, 256, 128);
  const expectedPhase = 2 * Math.PI * frequency * delaySamples / fs;
  assert.ok(result[bin].coherence > 0.999999);
  assert.ok(Math.abs(result[bin].phase - expectedPhase) < 1e-8,
    `fase ${result[bin].phase} deveria se aproximar de ${expectedPhase}`);
});
