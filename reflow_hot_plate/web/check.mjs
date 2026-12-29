// Runs the program of the built page in Node, without the page itself: node check.mjs <directory of the page>
//
// The values are checked by the tests in ../tests/closed_loop.rs. This is about the module: that it runs, takes the controls
// while it does, and is fast enough.
import assert from 'node:assert/strict';
import { cp, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { Worker } from 'node:worker_threads';

// A copy, with what Node needs to take the files as modules.
const directory = await mkdtemp(join(tmpdir(), 'reflow-web-'));
await cp(process.argv[2], directory, { recursive: true });
await writeFile(join(directory, 'package.json'), '{ "type": "module" }');
const url = (file) => pathToFileURL(join(directory, file));
const { CosimClient } = await import(url('cuprite/client.js'));
const { parseStep } = await import(url('step.js'));

/** Runs until `seconds`, as fast as it can. `control(time, set)` is called at each reading. */
function simulate(name, seconds, control = () => {}) {
  return new Promise((resolve, reject) => {
    const steps = [];
    const plate = [];
    const began = performance.now();
    const client = new CosimClient({
      createWorker: () => new Worker(url('worker.js')),
      onPrint(text) {
        const step = parseStep(text);
        if (step) steps.push(step);
        else console.log(`${name}: ${text}`);
      },
      onSample(time, reads) {
        plate.push(reads.plate);
        control(time, (control, value) => client.set(control, value));
        if (time < seconds) return;
        client.stop();
        const wall = (performance.now() - began) / 1000;
        console.log(`${name}: ${seconds} s in ${wall.toFixed(1)} s, ${(seconds / wall).toFixed(1)} times real time`);
        resolve({ steps, plate });
      },
      onEnd: ({ status, error, stderr }) => reject(new Error(`${name}: ended with ${status}: ${error ?? stderr.join('\n')}`)),
    });
    client.start({ speed: Infinity });
  });
}

const once = (at, control, value) => {
  let done = false;
  return (time, set) => {
    if (!done && time >= at) set(control, value);
    done ||= time >= at;
  };
};

try {
  const [normal, open, shorted, changing] = await Promise.all([
    simulate('no fault', 100),
    simulate('open thermocouple', 60, once(20, 'thermocouple_open', 1)),
    simulate('shorted MOSFET', 100, once(20, 'mosfet_short', 1)),
    // A slider that is moved all the time.
    simulate('changing plate', 60, (time, set) => {
      set('capacity', 40 + 20 * Math.sin(time));
      set('lag', 3 + Math.cos(time));
    }),
  ]);
  for (const { time, shown, target, state } of normal.steps.filter((step) => step.time >= 10)) {
    assert.ok(Math.abs(shown - target) < 5, `${time} s: ${shown} for ${target}`);
    assert.equal(state, 'Heating');
  }
  assert.ok(normal.steps.length >= 990);
  assert.equal(open.steps.at(-1).state, 'Error');
  assert.equal(open.steps.at(-1).duty, 0);
  assert.ok(shorted.plate.at(-1) > normal.plate.at(-1) + 50, `${shorted.plate.at(-1)}`);
  assert.ok(changing.steps.some((step) => step.duty > 0));
  console.log('ok');
} finally {
  await rm(directory, { recursive: true });
}
