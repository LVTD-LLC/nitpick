// CODEOWNERS checker for /tools/codeowners-validator. Everything runs in the page: the file
// and the paths are never sent, stored or logged. Rules follow GitHub's documentation and the
// errors its API reports; see the tests for the cases.
(() => {
  const MAX_BYTES = 3 * 1024 * 1024, MAX_SHOWN = 200;
  const OWNER = /^(?:@[a-z\d][a-z\d_-]*(?:\/[a-z\d_][a-z\d_-]*)?|[^\s@]+@[a-z\d.-]+\.[a-z]{2,})$/i;
  const count = (n, one, many = one + 's') => n.toLocaleString('en-US') + ' ' + (n === 1 ? one : many);

  // One path segment as a list of characters, where {any: '*'} and {any: '?'} are wildcards.
  function compile(pattern) {
    const segs = [[]];
    for (let i = 0; i < pattern.length; i++) {
      const c = pattern[i], seg = segs[segs.length - 1];
      if (c === '\\') seg.push(pattern[++i]);
      else if (c === '/') segs.push([]);
      else if (c === '*' || c === '?') seg.push({any: c});
      else seg.push(c);
    }
    const stars = seg => seg.length > 0 && seg.every(c => c.any === '*');
    let list = segs.map(seg => stars(seg) && seg.length === 2 ? '**' : stars(seg) && seg.length === 1 ? '*' : seg);
    if (pattern === '/') return null;
    const empty = seg => seg.length === 0;
    // A slash at the start or in the middle ties the pattern to the top folder.
    if (empty(list[0])) list.shift();
    else if ((list.length === 1 || (list.length === 2 && empty(list[1]))) && list[0] !== '**') list.unshift('**');
    // A slash at the end means everything inside the folder.
    if (list.length > 1 && empty(list[list.length - 1])) list[list.length - 1] = '**';
    return list.some(empty) ? null : list;
  }

  function matchSegment(seg, text) {
    let s = 0, t = 0, star = -1, mark = 0;
    while (t < text.length) {
      if (s < seg.length && (seg[s] === text[t] || seg[s].any === '?')) { s++; t++; }
      else if (s < seg.length && seg[s].any === '*') { star = s++; mark = t; }
      else if (star >= 0) { s = star + 1; t = ++mark; }
      else return false;
    }
    while (s < seg.length && seg[s].any === '*') s++;
    return s === seg.length;
  }

  function matches(segs, path) {
    if (!segs) return false;
    const parts = path.split('/'), last = segs.length - 1, failed = new Set();
    const walk = (s, p) => {
      const key = s * (parts.length + 1) + p;
      if (failed.has(key)) return false;
      let ok = false;
      if (segs[s] === '**') {
        // At the end it needs something inside the folder; elsewhere it spans any depth.
        if (s === last) ok = p < parts.length;
        else for (let next = p; next < parts.length && !ok; next++) ok = walk(s + 1, next);
      } else if (p < parts.length) {
        const hit = segs[s] === '*' ? parts[p] !== '' : matchSegment(segs[s], parts[p]);
        if (hit) {
          if (s < last) ok = walk(s + 1, p + 1);
          // `docs/*` stops at that level. A name such as `/docs` also covers what is inside it.
          else ok = segs[s] !== '*' || p === parts.length - 1;
        }
      }
      if (!ok) failed.add(key);
      return ok;
    };
    return walk(0, 0);
  }

  function patternProblem(pattern) {
    if (/^\^?\[[^\]]+\]/.test(pattern)) return 'This looks like a GitLab section. GitHub has no sections and skips this line.';
    if (pattern[0] === '!') return 'GitHub has no “!” patterns, so this excludes nothing. To exclude files, add their path with no owner below the broader rule. GitHub’s own error list may not mention this line.';
    const bare = pattern.replace(/\\[\\\t #[\]]/g, '');
    if (bare.includes('\\')) return 'GitHub skips this line. Use “/” between folders. A “\\” may only come before a space, tab, #, [, ] or another “\\”.';
    if (/[[\]]/.test(bare)) return 'GitHub skips this line. It doesn’t support ranges such as [a-z]. Write each path out, or put “\\” before a bracket that is part of the name.';
    if (bare.includes('***')) return 'GitHub skips this line. Use “**”, not three or more asterisks.';
    return '';
  }

  function parse(text) {
    const rules = [], issues = [], owners = new Set();
    text.replace(/^\uFEFF/, '').split(/\r\n|\n|\r/).forEach((raw, index) => {
      const line = index + 1, source = raw.trim();
      if (!source || source[0] === '#') return;
      const pattern = source.match(/^(?:\\[^]|[^\s#\\]|\\$)*/)[0];
      const rest = source.slice(pattern.length).split('#')[0].trim();
      const names = rest ? rest.split(/\s+/) : [];
      const problem = patternProblem(pattern);
      if (problem) return void issues.push({line, level: 'error', text: problem});
      const bad = names.filter(name => !OWNER.test(name));
      if (bad.length) {
        const hint = bad.some(name => /^[a-z\d][a-z\d-]*$/i.test(name)) ? ' Did you forget the “@”?' : '';
        return void issues.push({line, level: 'error', text: 'GitHub skips this line because ' + bad.map(name => '“' + name + '”').join(', ') +
          (bad.length === 1 ? ' isn’t' : ' aren’t') + ' written as @user, @org/team or an email address.' + hint});
      }
      const segs = compile(pattern);
      if (!segs) issues.push({line, level: 'warning', text: 'This pattern can’t match any file.'});
      names.forEach(name => owners.add(name));
      rules.push({line, pattern, owners: names, segs});
    });
    unused(rules).forEach(issue => issues.push(issue));
    issues.sort((a, b) => a.line - b.line);
    return {rules, issues, owners: [...owners]};
  }

  // Rules that a later line always overrides. Only reports what is certain from the text.
  function unused(rules) {
    const issues = [], same = new Map(), folders = new Map();
    const literal = seg => Array.isArray(seg) && seg.every(c => typeof c === 'string');
    for (let i = rules.length - 1; i >= 0; i--) {
      const {segs, line, owners} = rules[i];
      if (!segs) continue;
      if (segs[0] === '**' && segs.every((seg, at) => seg === '**' || (seg === '*' && at === segs.length - 1))) {
        if (i > 0) issues.push({line, level: 'warning', text: 'This matches every file and the last match wins, so ' +
          (i === 1 ? 'the rule above it is' : 'the ' + count(i, 'rule') + ' above it are') + ' never used. Move it to the top.'});
        break;
      }
      const key = JSON.stringify(segs), names = [];
      let cover = same.get(key);
      const repeated = cover !== undefined;
      for (const seg of segs) {
        if (cover !== undefined || !literal(seg)) break;
        names.push(seg.join(''));
        if (names.length < segs.length) cover = folders.get(names.join('/'));
      }
      if (cover !== undefined) issues.push({line, level: 'warning', text: 'Never used. Line ' + cover +
        (repeated ? ' has the same pattern, and the last match wins.' + (owners.length ? ' To name several owners, put them on one line.' : '')
          : ' covers everything here, and the last match wins. Put the broader rule first.')});
      if (!same.has(key)) same.set(key, line);
      // `/docs` and `/docs/` both cover everything inside docs.
      const folder = segs[segs.length - 1] === '**' ? segs.slice(0, -1) : segs;
      if (folder.length && folder.every(literal)) {
        const name = folder.map(seg => seg.join('')).join('/');
        if (!folders.has(name)) folders.set(name, line);
      }
    }
    return issues;
  }

  function ownerOf(rules, path) {
    for (let i = rules.length - 1; i >= 0; i--) if (matches(rules[i].segs, path)) return rules[i];
    return null;
  }

  // Accepts lines from `git diff --name-only`, including the quotes Git adds to unusual names.
  function readPaths(text) {
    return text.split(/\r\n|\n|\r/).map(line => line.trim().replace(/^"(.*)"$/, '$1').replace(/^(?:\.?\/)+/, '')).filter(Boolean);
  }

  const api = {parse, matches, compile, ownerOf, readPaths};
  if (typeof module === 'object' && module.exports) { module.exports = api; return; }

  const file = document.querySelector('#codeowners-file'), paths = document.querySelector('#codeowners-paths');
  const summary = document.querySelector('#codeowners-summary'), problems = document.querySelector('#codeowners-issues');
  const results = document.querySelector('#codeowners-results'), note = document.querySelector('#codeowners-note');
  const example = [file.value, paths.value];

  function node(tag, className, ...children) {
    const element = document.createElement(tag);
    if (className) element.className = className;
    element.append(...children);
    return element;
  }

  function select(line) {
    const lines = file.value.split('\n'), start = lines.slice(0, line - 1).join('\n').length + (line > 1 ? 1 : 0);
    file.focus();
    file.setSelectionRange(start, start + lines[line - 1].length);
  }

  function render() {
    problems.replaceChildren();
    results.replaceChildren();
    note.textContent = '';
    if (!file.value.trim()) {
      summary.textContent = 'Paste a CODEOWNERS file to check it.';
      return;
    }
    if (new Blob([file.value]).size >= MAX_BYTES) {
      summary.textContent = 'This file is 3 MB or larger. GitHub doesn’t load a CODEOWNERS file that big, so no owners are requested. We didn’t check it.';
      return;
    }
    const {rules, issues, owners} = parse(file.value);
    if (!rules.length && !issues.length) {
      summary.textContent = 'No rules found. This file has only comments or blank lines.';
      return;
    }
    const errors = issues.filter(issue => issue.level === 'error').length, warnings = issues.length - errors;
    summary.textContent = count(rules.length, 'rule') + ' read. ' + (issues.length
      ? [errors && count(errors, 'line') + ' GitHub won’t use', warnings && count(warnings, 'warning')].filter(Boolean).join(', ') + '.'
      : 'No syntax problems found.') + (owners.length ? ' ' + count(owners.length, 'owner') + ' not checked: see below.' : '');
    for (const {line, level, text} of issues.slice(0, MAX_SHOWN)) {
      const jump = node('button', 'link-button', 'Line ' + line);
      jump.type = 'button';
      jump.addEventListener('click', () => select(line));
      problems.append(node('li', level, jump, ' ' + text));
    }
    const all = readPaths(paths.value);
    for (const path of all.slice(0, MAX_SHOWN)) {
      let answer;
      if (path.endsWith('/')) answer = 'That’s a folder. Add a file name.';
      else {
        const rule = ownerOf(rules, path);
        answer = !rule ? 'No owner. No rule matches.'
          : (rule.owners.length ? rule.owners.join(' ') : 'No owner, on purpose') + ' · line ' + rule.line + ': ' + rule.pattern;
      }
      results.append(node('li', '', node('code', '', path), node('span', '', answer)));
    }
    if (issues.length > MAX_SHOWN || all.length > MAX_SHOWN) note.textContent = 'Showing the first ' + MAX_SHOWN + ' of each list.';
  }

  let timer;
  const later = () => { clearTimeout(timer); timer = setTimeout(render, 150); };
  file.addEventListener('input', later);
  paths.addEventListener('input', later);
  document.querySelector('#codeowners-clear').addEventListener('click', () => { file.value = paths.value = ''; render(); file.focus(); });
  document.querySelector('#codeowners-example').addEventListener('click', () => { [file.value, paths.value] = example; render(); });
  render();
})();
