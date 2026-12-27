const test = require('node:test');
const assert = require('node:assert/strict');
const co = require('../assets/codeowners.js');

const matches = (pattern, path) => co.matches(co.compile(pattern), path);
const issues = text => co.parse(text).issues.map(({line, level}) => line + ' ' + level);
const owner = (text, path) => {
  const rule = co.ownerOf(co.parse(text).rules, path);
  return rule && rule.owners.join(' ');
};

test('patterns follow the examples in GitHub’s documentation', () => {
  for (const [pattern, yes, no] of [
    ['*', ['a', 'a/b.js'], []],
    ['*.js', ['a.js', 'x/y/a.js'], ['a.jsx', 'js']],
    ['/build/logs/', ['build/logs/a', 'build/logs/x/a'], ['x/build/logs/a', 'build/logs']],
    ['docs/*', ['docs/getting-started.md'], ['docs/build-app/troubleshooting.md', 'x/docs/a.md']],
    ['apps/', ['apps/a', 'x/apps/y/a'], ['apps', 'myapps/a']],
    ['**/logs', ['logs/a', 'build/logs', 'deeply/nested/logs/a'], ['build/logs.txt']],
    ['/apps/github', ['apps/github', 'apps/github/a'], ['apps/github.md', 'x/apps/github']],
    ['/a/**/z.md', ['a/z.md', 'a/b/c/z.md'], ['z.md', 'a/z.md5']],
    ['/file?.txt', ['file1.txt'], ['file.txt', 'file12.txt']],
    ['/release\\ notes/', ['release notes/a'], ['release/a']],
    ['Docs/', [], ['docs/a']],
    ['/', [], ['a']],
  ]) {
    for (const path of yes) assert.equal(matches(pattern, path), true, pattern + ' should match ' + path);
    for (const path of no) assert.equal(matches(pattern, path), false, pattern + ' should not match ' + path);
  }
});

test('the last match wins and an empty owner list excludes files', () => {
  const file = '* @a\n*.sql @b\n/pay/ @c @d # payments\n/pay/gen/';
  assert.equal(owner(file, 'x/y.sql'), '@b');
  assert.equal(owner(file, 'pay/y.sql'), '@c @d');
  assert.equal(owner(file, 'pay/gen/y.sql'), '');
  assert.equal(owner('/pay/ @c', 'other'), null);
});

test('lines GitHub skips are errors and never own a file', () => {
  for (const line of ['/x a', '/x @a.b', '/x @org/*', '/x @org/a/b', '[Docs] @a', '/[a-z]/ @a', '\\src\\ @a', '***/x @a', '!/x']) {
    assert.deepEqual(issues('* @z\n' + line), ['2 error'], line);
    assert.equal(owner('* @z\n' + line, 'x'), '@z', line);
  }
  for (const line of ['/x @a-b', '/x @org/team_1', '/x me@example.com', '/x @user_corp', '/a\\ b/ @a', '/x @a #! @b', '/x']) {
    assert.deepEqual(issues(line), [], line);
  }
});

test('reports only the rules a later line is certain to override', () => {
  assert.deepEqual(issues('/a @x\n/b @x\n* @y'), ['3 warning']);
  assert.deepEqual(issues('/a/ @x\n/a/ @y'), ['1 warning']);
  assert.deepEqual(issues('/a/b/c.js @x\n/a/*.md @x\n/a/ @y'), ['1 warning', '2 warning']);
  assert.deepEqual(issues('/a/ @x\n/a @y'), ['1 warning']);
  // `/a/` leaves out a file called a, `*/` leaves out top-level files, and `/ab` isn’t inside `/a`.
  assert.deepEqual(issues('/a @x\n/a/ @y'), []);
  assert.deepEqual(issues('/a @x\n*/ @y'), []);
  assert.deepEqual(issues('/ab @x\n/a @y'), []);
  assert.deepEqual(issues('*.js @x\n/a/ @y'), []);
  assert.deepEqual(issues('* @x\n/a/ @y'), []);
});

test('ugly input has defined results', () => {
  assert.deepEqual(co.parse('').rules, []);
  assert.deepEqual(co.parse(' \r\n# note\r\n').rules, []);
  assert.equal(co.parse('\uFEFF* @a\r\n/b/ @b').rules.length, 2);
  assert.deepEqual(issues('//a @x'), ['1 warning']);
  assert.deepEqual(co.readPaths(' ./a/b \r\n/c\n\n"d e.md"\n'), ['a/b', 'c', 'd e.md']);
  const started = Date.now();
  assert.equal(matches('/' + '**/*a*/'.repeat(12) + 'z', 'a/'.repeat(200) + 'y'), false);
  assert.equal(matches('*a'.repeat(30) + 'b', 'a'.repeat(4000)), false);
  assert.ok(Date.now() - started < 2000, 'hostile patterns must not freeze the page');
});
