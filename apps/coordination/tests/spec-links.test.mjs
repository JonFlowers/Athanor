import assert from 'node:assert/strict';
import { initial, normalise, specUrl, brief, newTask, specContext } from '../app/model.ts';
const old=initial();delete old.specs;const s=normalise(old);assert.equal(s.tasks.length,4);assert.equal(s.specs[0].id,'SPEC-001');
assert.equal(specUrl('specs/SPEC-001.md','main'),'https://github.com/JonFlowers/Athanor/blob/main/specs/SPEC-001.md');
assert.equal(specUrl('../secret','main'),undefined);assert.equal(specUrl('specs/SPEC-001.md','javascript:bad'),undefined);
const t={...newTask('ATH-005'),specId:'SPEC-001',criteria:'A1, A7',evidence:'A1: cargo test valid_input'};
assert.match(brief(t,s),/specs\/SPEC-001.md/);assert.match(brief(t,s),/A1, A7/);assert.match(specContext(t,s),/Not recorded/);
const unrelated={...t,specId:'SPEC-999'};assert.match(specContext(unrelated,s),/not found/);
console.log('Passed legacy data compatibility, source URL validation, criterion mapping and handoff tests.');
