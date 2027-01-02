// The patterns and mistakes follow what GitHub did in a private test repository on January 2, 2027.
const test = require('node:test');
const assert = require('node:assert/strict');
const tr = require('../assets/triggers.js');

const on = (...lines) => ['on:', '  pull_request:', ...lines.map(line => '    ' + line), 'jobs:', '  a:', '    steps: []'].join('\n');
const check = (text, files = ['a.txt'], activity = 'opened', branch = 'main') => tr.evaluate(text, {activity, branch, files}).results[0];
const runs = (...args) => { const result = check(...args); return result ? result.run : 'not listening'; };
const invalid = text => { try { tr.evaluate(text, {activity: 'opened', branch: 'main', files: []}); } catch (e) { return [e.line, e.invalid]; } return null; };

test('path patterns match what GitHub matched', () => {
  for (const [pattern, yes, no] of [
    ['*', ['app.js', '.env'], ['src/app.js']],
    ['**', ['app.js', '.github/x.txt'], []],
    ['*.js', ['app.js'], ['src/app.js', 'app.jsx']],
    ['**.js', ['app.js', 'src/js/app.js'], ['app.jsx']],
    ['*.jsx?', ['app.js', 'app.jsx'], []],
    ['docs', ['docs'], ['docs/guide.md']],
    ['docs/', [], ['docs', 'docs/guide.md']],
    ['docs/*', ['docs/guide.md'], ['docs/a/deep.md']],
    ['docs/**', ['docs/guide.md', 'docs/a/deep.md'], ['docs', 'x/docs/n.md']],
    ['/docs/**', [], ['docs/guide.md']],
    ['./docs/**', [], ['docs/guide.md']],
    ['**/docs/**', ['docs/x.md', 'x/docs/n.md', 'mydocs/x.txt'], ['docs', 'docsite/x.md']],
    ['**/test.yml', ['test.yml', 'latest.yml', 'ci/latest.yml'], ['test.yaml']],
    ['a/**/b.txt', ['a/b.txt', 'a/q/b.txt'], ['ab.txt', 'ax/b.txt']],
    ['*.{js,ts}', ['app.{js,ts}'], ['app.js']],
    ['file?.txt', ['file.txt'], ['file1.txt']],
    ['file[0-9]+.txt', ['file1.txt', 'file10.txt'], ['file.txt', 'fileA.txt']],
    ['[Rr]EADME.md', ['README.md'], ['readme.md']],
    ['a\\*b', ['a*b'], ['acb']],
  ]) {
    for (const path of yes) assert.equal(tr.matches(tr.compile(pattern), path), true, pattern + ' should match ' + path);
    for (const path of no) assert.equal(tr.matches(tr.compile(pattern), path), false, pattern + ' should not match ' + path);
  }
});

test('two lines match an exact name in any folder', () => {
  const text = on("paths: ['test.yml', '**/*/test.yml']");
  for (const path of ['test.yml', 'ci/test.yml', 'a/b/test.yml']) assert.equal(runs(text, [path]), true, path);
  for (const path of ['latest.yml', 'ci/latest.yml']) assert.equal(runs(text, [path]), false, path);
});

test('the last matching path line decides, and one file is enough', () => {
  const text = on('paths:', "  - '**'", "  - '!docs/**'", "  - 'docs/guide.md'");
  assert.equal(runs(text, ['docs/a.md']), false);
  assert.equal(runs(text, ['docs/a.md', 'docs/guide.md']), true);
  assert.equal(check(text, ['docs/a.md']).files[0].rule.line, 5);
  assert.equal(runs(on("paths-ignore: ['**.md']"), ['a.md', 'b/c.md']), false);
  assert.equal(runs(on("paths-ignore: ['**.md']"), ['a.md', 'b.js']), true);
  assert.equal(runs(on("paths: ['!docs/**']"), ['a.js']), false);
});

test('branches and paths both have to match', () => {
  const text = on("branches: ['rel/**']", "paths: ['docs/**']");
  assert.equal(runs(text, ['docs/a'], 'opened', 'rel/2.0/x'), true);
  assert.equal(runs(text, ['docs/a'], 'opened', 'main'), false);
  assert.equal(runs(text, ['a'], 'opened', 'rel/2.0/x'), false);
  assert.equal(runs(text, [], 'opened', 'rel/2.0/x'), null);
});

test('mistakes GitHub accepts without an error', () => {
  assert.equal(runs(on('path: ["docs/**"]')), true);
  assert.equal(check(on('path: ["docs/**"]')).warnings.length, 1);
  assert.equal(runs(on('types: [updated]')), false);
  assert.equal(runs(on('types: [opened, updated]')), true);
  assert.equal(runs(on('types: [Opened]')), false);
  assert.equal(runs(on('tags: ["v*"]')), false);
  assert.equal(runs(on('tags: ["v*"]', 'branches: ["**"]')), true);
  assert.equal(runs('on:\n  Pull_Request:\n'), 'not listening');
  assert.equal(runs('on:\n  push:\n    types: [opened]\n', [], 'push'), false);
  for (const empty of ['types:', 'types: []', 'paths:', 'paths: []', 'branches:']) assert.equal(runs(on(empty)), true, empty);
});

test('mistakes that make GitHub reject the file', () => {
  assert.deepEqual(invalid(on('paths:', '  - **/README.md')), [4, true]);
  assert.deepEqual(invalid(on('paths: ["**"]', 'paths-ignore: ["z"]')), [4, true]);
  assert.deepEqual(invalid(on('branches: ["**"]', 'branches-ignore: ["z"]')), [4, true]);
  assert.deepEqual(invalid(on('paths: ["**"]', 'paths: ["**"]')), [4, true]);
  assert.deepEqual(invalid('on:\n  pull_requests:\n'), [2, true]);
  for (const pattern of ['docs/***', '*?.txt', 'a[b', 'file[!0-9].txt', 'file[._].txt']) assert.deepEqual(invalid(on("paths: ['" + pattern + "']")), [3, true], pattern);
  // GitHub runs these in ways we can’t explain, so the checker says it can’t tell.
  for (const pattern of ['?x', '+x', 'app/[user-id]/**']) assert.deepEqual(invalid(on("paths: ['" + pattern + "']")), [3, false], pattern);
});

test('a mistake under another event also rejects the file', () => {
  for (const [push, line] of [['    branches: [a]\n    branches-ignore: [b]', 5], ["    paths: ['docs/***']", 4]])
    assert.deepEqual(invalid('on:\n  pull_request:\n  push:\n' + push + '\n'), [line, true]);
  assert.equal(runs("on:\n  pull_request:\n  push:\n    paths: ['?x']\n"), true);
});

test('activity types default to opened, synchronize and reopened', () => {
  const plain = 'on: [push, pull_request]';
  for (const type of ['opened', 'synchronize', 'reopened']) assert.equal(runs(plain, [], type), true, type);
  for (const type of ['ready_for_review', 'labeled', 'edited', 'closed']) assert.equal(runs(plain, [], type), false, type);
  assert.equal(runs(on('types: [ready_for_review]'), [], 'ready_for_review'), true);
});

test('reads the ways people write “on”', () => {
  for (const text of ['on: pull_request', 'on:\n  pull_request', '"on":\n  pull_request:', 'on:\n  pull_request: ~', 'on:\n- pull_request', "on: {pull_request: {types: [opened]}}", '\uFEFFname: x # note\r\non:\r\n  pull_request: # note\r\n'])
    assert.equal(runs(text), true, JSON.stringify(text));
  const shared = 'on:\n  push:\n    paths: &p\n      - "docs/**"\n  pull_request:\n    paths: *p\n';
  assert.equal(runs(shared, ['docs/a']), true);
  assert.equal(runs(shared, ['a']), false);
});

test('suggests the pattern that was probably meant', () => {
  const near = (pattern, file) => { const found = check(on("paths: ['" + pattern + "']"), [file]).files[0].near; return found && found.better; };
  assert.equal(near('/docs/**', 'docs/a/b.md'), 'docs/**');
  assert.equal(near('docs', 'docs/a.md'), 'docs/**');
  assert.equal(near('src/*.js', 'src/a/b.js'), 'src/**/*.js');
  assert.ok(!near('src/*.js', 'README.md'));
});

test('says when a file matches only because the slash is optional', () => {
  const loose = (pattern, file) => check(on("paths-ignore: ['" + pattern + "']"), [file]).files[0].loose;
  assert.equal(loose('**/test.yml', 'ci/latest.yml'), true);
  assert.equal(loose('**/test.yml', 'ci/test.yml'), false);
});

test('lists jobs with their own condition', () => {
  const text = 'on: pull_request\njobs:\n  a:\n    if: github.actor != \'x\'\n    steps:\n      - if: always()\n        run: x\n  b:\n    steps: []\n';
  assert.deepEqual(tr.evaluate(text, {activity: 'opened', branch: 'main', files: []}).jobs, [{job: 'a', line: 4}]);
});

test('reads paths from git output', () => {
  assert.deepEqual(tr.readPaths('a.js\r\n\n "sp ace.js" \n./b.js\n/c.js'), ['a.js', 'sp ace.js', 'b.js', 'c.js']);
  assert.deepEqual(tr.readPaths('"docs/\\303\\251 \\"a\\".md"'), ['docs/é "a".md']);
});
