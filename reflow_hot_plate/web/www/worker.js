// The Web Worker that runs the program.
import createModule from './reflow_hot_plate_web.js';
import { serve } from './cuprite/worker.js';
serve(createModule);
