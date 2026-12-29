// The page: passes the controls to the simulation, and draws what comes back.
import { CosimClient, ensureCrossOriginIsolated } from './cuprite/client.js';
import { parseStep } from './step.js';

const $ = (id) => document.getElementById(id);
const css = (name) => getComputedStyle(document.documentElement).getPropertyValue(name);
const sliders = { capacity: 'J/K', lag: 's' };
const faults = [...document.querySelectorAll('input[name=fault]')];

/** The control loop runs ten times a second, and the plate is read as often. */
const RATE = 10;
const PROFILE_SECONDS = 360;

/** What is known of each tenth of a second: what the firmware printed, and `plate`. */
let rows = [];
let paused = false;
/** The index of the row under the pointer. */
let hovered = null;
/** Wall and simulated times of the last seconds, to calculate the speed. */
let pace = [];
let dirty = true;

function row(time) {
  return (rows[Math.round(time * RATE)] ??= { time });
}

const client = new CosimClient({
  createWorker: () => new Worker('./worker.js', { type: 'module' }),
  onSample(time, reads) {
    row(time).plate = reads.plate;
  },
  onFrame({ time }) {
    const now = performance.now() / 1000;
    pace.push({ now, time });
    pace = pace.filter((point) => now - point.now < 2);
    dirty = true;
  },
  onPrint(text, error) {
    const step = parseStep(text);
    if (step) Object.assign(row(step.time), step);
    else console[error ? 'warn' : 'log'](text);
    dirty = true;
  },
  onEnd({ status, error, stderr }) {
    $('pause').disabled = true;
    message(status === 0 ? 'The simulation has reached its end.' : `The simulation failed.\n${error ?? stderr.join('\n')}`);
  },
});

function message(text) {
  $('message').hidden = !text;
  $('message').textContent = text;
}

const speed = () => (paused ? 0 : Number($('speed').value));

function changeSpeed() {
  client.setSpeed(speed());
  $('pause').textContent = paused ? 'Continue' : 'Pause';
  pace = [];
  dirty = true;
}

function start() {
  rows = [];
  pace = [];
  hovered = null;
  paused = false;
  message('');
  $('table').querySelector('tbody').replaceChildren();
  // A restart is a whole plate again, of the size that is set.
  for (const fault of faults) fault.checked = false;
  const values = Object.fromEntries(Object.keys(sliders).map((name) => [name, Number($(name).value)]));
  for (const fault of faults) values[fault.value] = 0;
  client.start({ values, speed: speed() });
  $('pause').disabled = false;
  $('pause').textContent = 'Pause';
  dirty = true;
}

function showSlider(name) {
  $(`${name}-value`).textContent = `${$(name).value} ${sliders[name]}`;
}

for (const name of Object.keys(sliders)) {
  showSlider(name);
  $(name).addEventListener('input', () => {
    showSlider(name);
    client.set(name, Number($(name).value));
  });
}
for (const fault of faults) fault.addEventListener('change', () => client.set(fault.value, fault.checked ? 1 : 0));
$('restart').addEventListener('click', start);
$('speed').addEventListener('change', changeSpeed);
$('pause').addEventListener('click', () => {
  paused = !paused;
  changeSpeed();
});

// The charts

const MARGIN = { left: 40, right: 8, top: 8, bottom: 22 };

/** The end of the time axis: that of the profile, and more in steps of a minute when it goes on. */
const endTime = () => Math.max(PROFILE_SECONDS, Math.ceil(rows.length / RATE / 60) * 60);

/** Draws `series`, each with a function of the row that gives its value. */
function draw(chart, series, top, step) {
  const canvas = chart.querySelector('canvas');
  const { clientWidth: width, clientHeight: height } = canvas;
  const ratio = devicePixelRatio;
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  const g = canvas.getContext('2d');
  g.scale(ratio, ratio);
  g.font = '12px system-ui, sans-serif';
  const end = endTime();
  const x = (time) => MARGIN.left + (time / end) * (width - MARGIN.left - MARGIN.right);
  const y = (value) => height - MARGIN.bottom - (value / top) * (height - MARGIN.top - MARGIN.bottom);

  g.strokeStyle = css('--grid');
  g.fillStyle = css('--secondary');
  g.textAlign = 'right';
  g.textBaseline = 'middle';
  for (let value = 0; value <= top; value += step) {
    line(g, [[MARGIN.left, y(value)], [width - MARGIN.right, y(value)]]);
    g.fillText(value, MARGIN.left - 6, y(value));
  }
  g.textBaseline = 'top';
  const minutes = [1, 2, 5, 10, 20].find((n) => ((width - MARGIN.left) / end) * 60 * n > 45) ?? 20;
  for (let time = 0; time <= end; time += 60 * minutes) {
    g.textAlign = time === 0 ? 'left' : time === end ? 'right' : 'center';
    g.fillText(`${time} s`, x(time), height - MARGIN.bottom + 6);
  }

  if (hovered !== null) line(g, [[x(hovered / RATE), MARGIN.top], [x(hovered / RATE), height - MARGIN.bottom]]);

  g.lineWidth = 2;
  g.lineJoin = 'round';
  for (const { value, color, dash = [] } of series) {
    g.strokeStyle = css(color);
    g.setLineDash(dash);
    line(g, rows.filter((row) => value(row) !== undefined).map((row) => [x(row.time), y(value(row))]));
  }
}

function line(g, points) {
  g.beginPath();
  for (const [x, y] of points) g.lineTo(x, y);
  g.stroke();
}

const celsius = (value) => (value === undefined ? '–' : `${value.toFixed(1)} °C`);
const percent = (value) => (value === undefined ? '–' : `${(100 * value).toFixed(0)} %`);

/** The target is 0 when the firmware does not heat, and at its first step. */
const target = (row) => row.target || undefined;

function drawAll() {
  const highest = rows.reduce((top, row) => Math.max(top, row.shown ?? 0, row.plate ?? 0), 0);
  const temperatures = [
    { value: target, color: '--secondary', dash: [6, 4] },
    { value: (row) => row.shown, color: '--shown' },
    { value: (row) => row.plate, color: '--plate' },
  ];
  draw($('temperature'), temperatures, Math.max(250, Math.ceil(highest / 50) * 50), 50);
  draw($('heater'), [{ value: (row) => row.duty && 100 * row.duty, color: '--shown' }], 100, 50);

  const last = rows.findLast((row) => row?.state) ?? {};
  $('state').textContent = { Precheck: 'Checking', Heating: 'Heating', Done: 'Done', Error: '⚠\u00a0Stopped' }[last.state] ?? '–';
  $('time').textContent = last.time === undefined ? '–' : `${last.time.toFixed(0)} s`;
  $('target').textContent = celsius(target(last));
  $('shown').textContent = celsius(last.shown);
  $('plate').textContent = celsius(rows.findLast((row) => row?.plate !== undefined)?.plate);
  $('duty').textContent = percent(last.duty);
  const [first, now] = [pace[0], pace.at(-1)];
  $('reached').textContent = now?.now - first?.now > 0.5 ? `${((now.time - first.time) / (now.now - first.now)).toFixed(1)}×` : '–';
  drawTooltip();
  if ($('table').open) drawTable();
}

function drawTooltip() {
  const tooltip = $('temperature').querySelector('.tooltip');
  const row = hovered === null ? undefined : rows[hovered];
  tooltip.hidden = !row;
  if (!row) return;
  const lines = [
    ['', `${row.time.toFixed(1)} s`, ''],
    ['target', celsius(target(row)), 'Target'],
    ['shown', celsius(row.shown), 'Shown by the firmware'],
    ['plate', celsius(row.plate), 'Plate'],
    ['', percent(row.duty), 'Heater, by the firmware'],
  ];
  tooltip.replaceChildren(
    ...lines.map(([key, value, label]) => {
      const line = document.createElement('div');
      if (key) line.append(Object.assign(document.createElement('i'), { className: `key ${key}` }));
      line.append(Object.assign(document.createElement('strong'), { textContent: value }), label);
      return line;
    }),
  );
  const { width } = $('temperature').getBoundingClientRect();
  const at = MARGIN.left + (row.time / endTime()) * (width - MARGIN.left - MARGIN.right);
  const left = at + 12 + tooltip.offsetWidth > width ? at - 12 - tooltip.offsetWidth : at + 12;
  tooltip.style.left = `${Math.max(0, left)}px`;
}

function drawTable() {
  const body = $('table').querySelector('tbody');
  const shown = rows.filter((row, index) => index % (10 * RATE) === 0 && row.state && row.plate !== undefined);
  // Only the new ones: `start` empties the table.
  for (const row of shown.slice(body.rows.length)) {
    const cells = [
      row.time.toFixed(0),
      target(row) ?? '–',
      row.rtd.toFixed(1),
      row.thermocouple.toFixed(1),
      row.shown.toFixed(1),
      row.plate.toFixed(1),
      (100 * row.duty).toFixed(0),
      row.state,
    ];
    const line = body.insertRow();
    for (const cell of cells) line.insertCell().textContent = cell;
  }
}

for (const chart of [$('temperature'), $('heater')]) {
  chart.addEventListener('pointermove', (event) => {
    const { left, width } = chart.getBoundingClientRect();
    const time = ((event.clientX - left - MARGIN.left) / (width - MARGIN.left - MARGIN.right)) * endTime();
    const index = Math.round(time * RATE);
    hovered = index >= 0 && index < rows.length ? index : null;
    dirty = true;
  });
  chart.addEventListener('pointerleave', () => {
    hovered = null;
    dirty = true;
  });
}
$('table').addEventListener('toggle', () => (dirty = true));
addEventListener('resize', () => (dirty = true));
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => (dirty = true));

function frame() {
  if (dirty) {
    dirty = false;
    drawAll();
  }
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);

if (await ensureCrossOriginIsolated('./coi-sw.js')) {
  $('restart').disabled = false;
  start();
} else {
  message('This browser does not let the page share memory with the simulation, which it needs. Private windows often do not.');
}
