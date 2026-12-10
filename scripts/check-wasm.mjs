import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const path = process.argv[2] ?? 'target/wasm32-unknown-unknown/release/examples/wasm_sim.wasm';
const { instance } = await WebAssembly.instantiate(readFileSync(path));
const { memory, simulation_ptr, simulation_len } = instance.exports;
const ptr = simulation_ptr();
const actual = Buffer.from(memory.buffer, ptr, simulation_len());
assert.deepEqual(actual, readFileSync('crates/pec-core/fixtures/simulation.csv'));
console.log('WASM output matches the 18-case simulation fixture byte for byte.');
