/** Reads a line that the program prints for each run of the control loop (`print_step` in `main.rs`), or gives null. */
export function parseStep(text) {
  const [word, ...fields] = text.split(' ');
  if (word !== 'step') return null;
  const [time, rtd, thermocouple, shown, target, duty] = fields.map(Number);
  return { time, rtd, thermocouple, shown, target, duty, state: fields[6] };
}
