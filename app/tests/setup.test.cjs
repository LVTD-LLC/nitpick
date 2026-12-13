const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const source = require('node:fs').readFileSync(__dirname + '/../assets/setup.js', 'utf8');

function picker(size) {
  const filter = {value: '', form: {}}, all = {}, status = {};
  const labels = Array.from({length:size}, (_, i) => {
    const box = {checked:false};
    return {textContent:'Owner/repo-' + i, box, querySelector: () => box};
  });
  const nodes = {'#repo-filter':filter, '#repo-all':all, '#selection':status};
  vm.runInNewContext(source, {document:{querySelector:s => nodes[s], querySelectorAll:() => labels}});
  return {filter, all, status, labels};
}

test('select all and clear only matching repos; count includes hidden choices', () => {
  const {filter, all, status, labels} = picker(3);
  all.onclick();
  assert.ok(labels.every(l => l.box.checked));
  filter.value = ' REPO-1 ';
  filter.oninput();
  all.onclick();
  assert.deepEqual(labels.map(l => l.box.checked), [true,false,true]);
  assert.match(status.textContent, /2 of 50/);
  filter.value = 'no results';
  filter.oninput();
  assert.equal(all.disabled, true);
});

test('bulk actions never silently truncate a selection or exceed the batch limit', () => {
  const {filter, all, labels} = picker(51);
  assert.equal(all.disabled, true);
  labels[0].box.checked = true;
  filter.value = 'repo-1';
  filter.oninput();
  all.onclick();
  assert.equal(labels.filter(l => l.box.checked).length, 12);
  labels.slice(0,50).forEach(l => l.box.checked = true);
  filter.form.onchange();
  assert.equal(labels[50].box.disabled, true);
  all.onclick();
  assert.equal(labels[50].box.disabled, false);
});

test('verification progresses after a transient error and returns to Reviews when finished', async () => {
  const progress = {};
  const scheduled = [];
  let destination;
  let attempt = 0;
  vm.runInNewContext(source, {
    document: {querySelector: s => s === '#verification-progress' ? progress : null},
    setTimeout: fn => scheduled.push(fn),
    location: {replace: path => { destination = path; }},
    fetch: async path => {
      assert.equal(path, '/reviews/github/progress');
      if (++attempt === 1) throw Error('offline');
      return {ok: true, json: async () => attempt === 2 ? {verified: 22, total: 50} : null};
    },
  });
  await scheduled.shift()();
  await scheduled.shift()();
  assert.equal(progress.textContent, 'Verifying 22 of 50 repositories');
  await scheduled.shift()();
  assert.equal(destination, '/reviews');
  assert.equal(scheduled.length, 0);
});
