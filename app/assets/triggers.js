// Trigger checker for /tools/github-actions-trigger-checker. Everything runs in the page: the
// workflow and the file names are never sent, stored or logged. Rules follow GitHub's workflow
// syntax reference; see the tests for the cases.
(() => {
  const MAX_SHOWN = 200;
  const DEFAULT_TYPES = ['opened', 'synchronize', 'reopened'];
  const TYPES = ['assigned', 'unassigned', 'labeled', 'unlabeled', 'opened', 'edited', 'closed', 'reopened', 'synchronize',
    'converted_to_draft', 'locked', 'unlocked', 'enqueued', 'dequeued', 'milestoned', 'demilestoned', 'ready_for_review',
    'review_requested', 'review_request_removed', 'auto_merge_enabled', 'auto_merge_disabled', 'stacked'];
  const EVENTS = ['branch_protection_rule', 'check_run', 'check_suite', 'create', 'delete', 'deployment', 'deployment_status',
    'discussion', 'discussion_comment', 'fork', 'gollum', 'image_version', 'issue_comment', 'issues', 'label', 'merge_group',
    'milestone', 'page_build', 'project', 'project_card', 'project_column', 'public', 'pull_request', 'pull_request_comment',
    'pull_request_review', 'pull_request_review_comment', 'pull_request_target', 'push', 'registry_package', 'release',
    'repository_dispatch', 'schedule', 'status', 'watch', 'workflow_call', 'workflow_dispatch', 'workflow_run'];
  const FILTERS = ['branches', 'branches-ignore', 'paths', 'paths-ignore'];
  const KEYS = {pull_request: ['types', ...FILTERS], pull_request_target: ['types', ...FILTERS], push: [...FILTERS, 'tags', 'tags-ignore']};
  const quote = text => '“' + text + '”';

  // ---------- Reading the workflow ----------
  // Reads the YAML that `on:` blocks use. Anything else stops with the line, never with a guess.
  class Problem extends Error {
    constructor(line, text, invalid = false) { super(text); this.line = line; this.invalid = invalid; }
  }

  // Cuts a comment, leaving “#” inside quotes or words alone.
  function uncomment(text) {
    let open = '';
    for (let i = 0; i < text.length; i++) {
      const c = text[i];
      if (open) {
        if (c === '\\' && open === '"') i++;
        else if (c === open) open = '';
      } else if ((c === '"' || c === "'") && /^$|[\s[{,:-]/.test(text[i - 1] || '')) open = c;
      else if (c === '#' && (i === 0 || /\s/.test(text[i - 1]))) return text.slice(0, i);
    }
    return text;
  }

  function readRows(text) {
    const rows = [];
    text.replace(/^\uFEFF/, '').split(/\r\n|\n|\r/).forEach((raw, index) => {
      const body = uncomment(raw).trimEnd(), line = index + 1;
      if (!body.trim() || /^(?:---|%)/.test(body)) return;
      const space = body.match(/^\s*/)[0];
      rows.push({line, indent: space.length, tab: space.includes('\t'), text: body.slice(space.length)});
    });
    return rows;
  }

  const KEY = /^("(?:[^"\\]|\\.)*"|'(?:[^']|'')*'|[^\s"'[\]{},#&*!|>%@`-][^#]*?|-[^\s#][^#]*?)\s*:(?:\s+|$)/;
  const isItem = row => /^-(?:\s|$)/.test(row.text);

  function unquote(text, line) {
    if (text[0] === "'") return text.slice(1, -1).replace(/''/g, "'");
    if (text[0] !== '"') return text;
    try { return JSON.parse(text); } catch { throw new Problem(line, 'We can’t read the quoted text on this line.'); }
  }

  function readYaml(rows, anchors) {
    let at = 0;

    // Plain text that YAML reads as something else. These are common with patterns.
    function plain(text, line) {
      if (text[0] === '*') {
        const name = text.slice(1);
        if (anchors.has(name)) return anchors.get(name);
        if (/^[\w-]+$/.test(name)) throw new Problem(line, 'We can’t find what ' + quote(text) + ' refers to inside “on:”. If it’s a pattern, put quotes around it.');
        throw new Problem(line, 'YAML reads a leading “*” as an alias. Put quotes around ' + quote(text) + '.', true);
      }
      if (text[0] === '!') throw new Problem(line, 'YAML reads a leading “!” as a tag. Put quotes around ' + quote(text) + '.', true);
      if (/^[@`%]/.test(text)) throw new Problem(line, 'A YAML value can’t start with ' + quote(text[0]) + '. Put quotes around it.', true);
      return /^(?:~|null|Null|NULL)$/.test(text) ? {kind: 'empty', line} : {kind: 'text', value: text, line};
    }

    // [a, 'b'] and {a: b}, which may span lines.
    function flow(first) {
      let text = first, line = rows[at].line, end = at, i = 0;
      const more = () => {
        if (i < text.length) return true;
        if (++end >= rows.length) throw new Problem(line, 'The bracket opened here is never closed.', true);
        text = rows[end].text; line = rows[end].line; i = 0;
        return true;
      };
      const skip = () => { while (more() && /\s/.test(text[i])) i++; };
      function value() {
        skip();
        const c = text[i], from = line;
        if (c === '[' || c === '{') {
          const close = c === '[' ? ']' : '}', items = [], entries = [];
          i++;
          for (;;) {
            skip();
            if (text[i] === close) { i++; break; }
            if (text[i] === ',') throw new Problem(line, 'There is an extra comma on this line.', true);
            const item = value();
            skip();
            if (text[i] === ':') {
              i++; skip();
              const empty = text[i] === ',' || text[i] === close;
              entries.push({key: item.value, line: item.line, value: empty ? {kind: 'empty', line} : value()});
              skip();
            } else if (c === '{') entries.push({key: item.value, line: item.line, value: {kind: 'empty', line}});
            else items.push(item);
            if (text[i] === ',') i++;
            else if (text[i] !== close) throw new Problem(line, 'We expected a comma or ' + quote(close) + ' on this line. Put quotes around patterns that contain brackets.', true);
          }
          if (c === '[' && entries.length) throw new Problem(from, 'We can’t read this line. Write the settings one per line.');
          return c === '[' ? {kind: 'list', items, line: from} : {kind: 'map', entries, line: from};
        }
        if (c === '"' || c === "'") {
          const found = text.slice(i).match(c === '"' ? /^"(?:[^"\\]|\\.)*"/ : /^'(?:[^']|'')*'/);
          if (!found) throw new Problem(line, 'A quote on this line is never closed.', true);
          i += found[0].length;
          return {kind: 'text', value: unquote(found[0], line), line};
        }
        const found = text.slice(i).match(/^(?:[^,[\]{}:]|:(?=\S))+/);
        if (!found) throw new Problem(line, 'We can’t read this line.', true);
        i += found[0].length;
        return plain(found[0].trim(), line);
      }
      const result = value();
      if (text.slice(i).trim()) throw new Problem(line, 'There is extra text after the closing bracket.', true);
      at = end + 1;
      return result;
    }

    // What follows “key:” or “- ”. Moves past the rows it uses.
    function inline(text, indent) {
      const row = rows[at], anchor = text.match(/^&(\S+)\s*/);
      if (anchor) {
        const rest = text.slice(anchor[0].length), node = rest ? inline(rest, indent) : nested(indent);
        anchors.set(anchor[1], node);
        return node;
      }
      if (text[0] === '[' || text[0] === '{') return flow(text);
      const block = /^[|>][-+\d]*$/.test(text), closed = /^(?:"(?:[^"\\]|\\.)*"|'(?:[^']|'')*')$/.test(text);
      const open = !closed && /^["']/.test(text);
      const node = block || open ? {kind: 'long', line: row.line} : closed ? {kind: 'text', value: unquote(text, row.line), line: row.line} : plain(text, row.line);
      at++;
      // Long text continues on deeper lines. We don’t use its value.
      while (at < rows.length && rows[at].indent > indent) { at++; if (node.kind === 'text') return skipLong(indent, row.line); }
      return node;
    }
    function skipLong(indent, line) {
      while (at < rows.length && rows[at].indent > indent) at++;
      return {kind: 'long', line};
    }

    // The block under a key, or nothing. A list may sit at the same indent as its key.
    function nested(indent, key = false) {
      const line = rows[at++].line, next = rows[at];
      if (!next || next.indent < indent || (next.indent === indent && !(key && isItem(next)))) return {kind: 'empty', line};
      // A single value may also sit on the line below its key.
      if (!next.tab && !isItem(next) && !KEY.test(next.text)) return inline(next.text, indent);
      return block(next.indent);
    }

    function block(indent) {
      const first = rows[at], list = isItem(first), node = list ? {kind: 'list', items: [], line: first.line} : {kind: 'map', entries: [], line: first.line};
      while (at < rows.length && rows[at].indent >= indent) {
        const row = rows[at];
        if (row.tab) throw new Problem(row.line, 'YAML doesn’t allow tabs for indentation. Use spaces.', true);
        if (row.indent > indent) throw new Problem(row.line, 'This line is indented more than the lines around it.', true);
        if (list !== isItem(row)) {
          if (list) break;
          throw new Problem(row.line, 'This list item isn’t under a setting.', true);
        }
        if (list) {
          const rest = row.text.slice(1).trimStart();
          if (!rest) node.items.push(nested(indent));
          else if (KEY.test(rest) && !/^["'].*["']$/.test(rest)) {
            row.indent += row.text.length - rest.length;
            row.text = rest;
            node.items.push(block(row.indent));
          } else node.items.push(inline(rest, indent));
          continue;
        }
        const found = row.text.match(KEY);
        if (!found) throw new Problem(row.line, 'We expected “name:” on this line.', true);
        const key = unquote(found[1], row.line), rest = row.text.slice(found[0].length);
        if (node.entries.some(entry => entry.key === key)) throw new Problem(row.line, quote(key) + ' appears twice in the same place.', true);
        node.entries.push({key, line: row.line, value: rest ? inline(rest, indent) : nested(indent, true)});
      }
      return node;
    }
    return block(rows[0].indent);
  }

  // The events of a workflow: [{name, line, config}].
  function parse(text) {
    const rows = readRows(text);
    if (!rows.length) return {events: [], conditions: []};
    const top = rows[0].indent, starts = rows.map((row, i) => i).filter(i => rows[i].indent <= top && !isItem(rows[i]));
    const isOn = i => /^(?:on|"on"|'on')\s*:(?:\s|$)/.test(rows[i].text);
    const mine = starts.filter(isOn);
    if (!mine.length) throw new Problem(0, 'We can’t find an “on:” setting. Paste the whole workflow file.');
    if (mine.length > 1) throw new Problem(rows[mine[1]].line, '“on” appears twice. GitHub accepts it once.', true);
    const after = starts.find(i => i > mine[0]);
    const on = readYaml(rows.slice(mine[0], after), new Map()).entries[0].value;
    const name = node => {
      if (node.kind !== 'text') throw new Problem(node.line, 'We expected the name of an event here.', true);
      return {name: node.value, line: node.line, config: null};
    };
    let events;
    if (on.kind === 'text') events = [name(on)];
    else if (on.kind === 'list') events = on.items.map(name);
    else if (on.kind === 'map') events = on.entries.map(({key, line, value}) => ({name: key, line, config: value.kind === 'empty' ? null : value}));
    else throw new Problem(rows[mine[0]].line, '“on:” has no events.', true);
    for (const event of events) {
      if (!EVENTS.includes(event.name.toLowerCase())) throw new Problem(event.line, 'GitHub has no event called ' + quote(event.name) + '.', true);
    }
    return {events, conditions: conditions(rows, starts)};
  }

  // Jobs with their own “if”, which can still skip them.
  function conditions(rows, starts) {
    const from = starts.find(i => /^(?:jobs|"jobs"|'jobs')\s*:$/.test(rows[i].text)), found = [];
    if (from === undefined) return found;
    const end = starts.find(i => i > from) ?? rows.length, first = rows[from + 1];
    let job = null, inner = -1;
    for (let i = from + 1; i < end; i++) {
      const row = rows[i];
      if (row.indent === first.indent) { job = row.text.replace(/\s*:.*$/, '').replace(/^(["'])(.*)\1$/, '$2'); inner = -1; continue; }
      if (inner < 0) inner = row.indent;
      if (row.indent === inner && /^if\s*:/.test(row.text)) found.push({job, line: row.line});
    }
    return found;
  }

  // ---------- Patterns ----------
  // null when GitHub rejects the pattern, undefined when we can’t tell, otherwise a list of steps:
  // {test, skip, loop}. skip makes a step optional, loop lets it repeat.
  // GitHub’s docs describe “**/” as folders. In our tests the slash was optional, so “**/a” also
  // matches “data”.
  function compile(pattern) {
    const steps = [], wild = test => steps.push({test, skip: true, loop: true, wild: true});
    for (let i = 0; i < pattern.length; i++) {
      const c = pattern[i], last = steps[steps.length - 1];
      if (c === '*') {
        if (pattern[i + 1] !== '*') { wild(x => x !== '/'); continue; }
        if (pattern[i + 2] === '*') return null;
        i++;
        wild(() => true);
        if (pattern[i + 1] === '/') { steps.push({test: x => x === '/', skip: true, wild: true}); i++; }
      } else if (c === '?' || c === '+') {
        if (!last) return undefined;
        if (last.wild || last.skip || last.loop) return null;
        if (c === '?') last.skip = true; else last.loop = true;
      } else if (c === '[') {
        const end = pattern.indexOf(']', i), inside = pattern.slice(i + 1, end);
        if (end < 0 || !/^\^?(?:[a-z]-[a-z]|[A-Z]-[A-Za-z]|[0-9]-[0-9]|[a-zA-Z0-9])+$/.test(inside)) return null;
        // A range that runs backwards, such as [user-id].
        if ((inside.match(/[a-zA-Z0-9]-[a-zA-Z0-9]/g) || []).some(range => range[0] > range[2])) return undefined;
        const set = new RegExp('^[' + inside + ']$');
        steps.push({test: x => set.test(x)});
        i = end;
      } else {
        const literal = c === '\\' ? pattern[++i] : c;
        if (literal === undefined) return null;
        steps.push({test: x => x === literal});
      }
    }
    return steps;
  }

  // Follows every possible position at once, so no pattern can make it slow.
  function matches(steps, text) {
    const add = (set, i) => {
      for (; !set.has(i); i++) {
        set.add(i);
        if (!steps[i] || !steps[i].skip) break;
      }
    };
    let now = new Set();
    add(now, 0);
    for (const c of text) {
      const next = new Set();
      for (const i of now) {
        if (!steps[i] || !steps[i].test(c)) continue;
        if (steps[i].loop) add(next, i);
        add(next, i + 1);
      }
      now = next;
    }
    return now.has(steps.length);
  }

  // {keep, rule}: whether the last matching pattern keeps the name, and which one it was.
  function decide(rules, name) {
    let rule = null;
    for (const item of rules) if (matches(item.steps, name)) rule = item;
    return {rule, keep: !!rule && !rule.negative};
  }

  // null means no filter: GitHub treats an empty list like a missing one.
  function readRules(node, key) {
    const items = node.kind === 'text' || node.kind === 'long' ? [node] : node.kind === 'list' ? node.items : node.kind === 'empty' ? [] : null;
    if (!items) throw new Problem(node.line, 'We expected a list of patterns under ' + quote(key) + '.', true);
    return !items.length ? null : items.map(item => {
      if (item.kind === 'long') throw new Problem(item.line, 'We can’t read this pattern. Write it on one line.');
      if (item.kind !== 'text' || !item.value) throw new Problem(item.line, 'We expected a pattern here.', true);
      const negative = item.value[0] === '!', steps = compile(negative ? item.value.slice(1) : item.value);
      if (steps === undefined) throw new Problem(item.line, 'We can’t tell what ' + quote(item.value) + ' does. “?” and “+” need a character before them, and a range such as a-z has to run forwards. For a folder with brackets in its name, put “\\” before the “[”.');
      if (!steps) throw new Problem(item.line, 'GitHub rejects the pattern ' + quote(item.value) + '. “?” and “+” need an ordinary character before them, [ ] takes letters, digits and ranges such as 0-9, and “***” isn’t a wildcard.', true);
      return {pattern: item.value, line: item.line, negative, steps};
    });
  }

  // A pattern the writer probably meant, if it would match this file.
  function suggest(rule, file) {
    const bare = rule.pattern, root = bare.replace(/^(?:\.?\/)+/, ''), folder = root.replace(/\/?$/, '/**');
    return [root, folder, root.replace(/\/\*(\.[^/]*)?$/, '/**/*$1'), '**/' + root, '**/' + folder].find(text => {
      const steps = text && text !== bare && compile(text);
      return steps && matches(steps, file);
    });
  }

  // True when a file matches only because GitHub doesn’t need the slash after “**”.
  function loose(rule, file) {
    const parts = rule.pattern.replace(/^!/, '').split('**/');
    if (parts.length < 2 || parts.length > 6) return false;
    for (let pick = 0; pick < 2 ** (parts.length - 1); pick++) {
      const strict = [];
      parts.forEach((part, i) => {
        if (i && pick >> (i - 1) & 1) strict.push(...compile('**'), {test: x => x === '/'});
        strict.push(...compile(part));
      });
      if (matches(strict, file)) return false;
    }
    return true;
  }

  // ---------- Will it run? ----------
  // activity is “push” or a pull request activity type.
  function check(event, {activity, branch, files}) {
    const push = event.name === 'push', settings = new Map();
    const result = {event: event.name, line: event.line, run: true, steps: [], warnings: [], files: []};
    // ok is true, false, or null when the visitor hasn’t given enough to decide.
    const add = (ok, text, line) => {
      result.steps.push({ok, text, line});
      if (ok === false || (ok === null && result.run)) result.run = ok;
    };
    if (event.config) {
      if (event.config.kind !== 'map') throw new Problem(event.config.line, 'We expected settings such as “branches:” under ' + quote(event.name) + '.', true);
      for (const {key, line, value} of event.config.entries) {
        settings.set(key, {line, value});
        if (!KEYS[event.name].includes(key) && !/^(?:tags|tags-ignore|types)$/.test(key)) result.warnings.push({line, text: 'GitHub ignores ' + quote(key) + ' here, without an error. ' + quote(event.name) + ' accepts ' + KEYS[event.name].join(', ') + '.'});
      }
    }
    for (const key of ['branches', 'paths', 'tags']) {
      const other = settings.get(key + '-ignore');
      if (settings.has(key) && other) throw new Problem(other.line, 'You can’t use ' + quote(key) + ' and ' + quote(key + '-ignore') + ' together. Use ' + quote(key) + ' with “!” patterns.', true);
    }
    const filter = key => {
      const own = settings.has(key) ? key : key + '-ignore', found = settings.get(own), rules = found && readRules(found.value, own);
      if (!rules) return null;
      if (own === key && rules.every(rule => rule.negative)) result.warnings.push({line: found.line, text: quote(key) + ' has only “!” patterns, so nothing can match. Use ' + quote(key + '-ignore') + ', or add a pattern without “!” first.'});
      return {rules, line: found.line, name: own, only: own === key};
    };

    if (!push) {
      const own = settings.get('types'), value = own && own.value;
      const items = !own || value.kind === 'empty' ? [] : value.kind === 'list' ? value.items : [value];
      for (const item of items) if (!TYPES.includes(item.value)) result.warnings.push({line: item.line, text: 'GitHub has no activity type called ' + quote(String(item.value)) + '. It ignores this one without an error.'});
      const hit = (items.length ? items.map(item => item.value) : DEFAULT_TYPES).includes(activity);
      add(hit, hit ? 'It listens for ' + quote(activity) + '.' : items.length ? '“types” doesn’t include ' + quote(activity) + '. Your list replaces the default one.'
        : 'Without “types”, it listens for opened, synchronize and reopened only. Add ' + quote(activity) + ' to “types”, and repeat those three if you still want them.', items.length ? own.line : event.line);
    }

    if (push && settings.has('types') && settings.get('types').value.kind !== 'empty') add(false, '“push” has no activity types. With “types” set, it never starts.', settings.get('types').line);
    const branches = filter('branches'), tags = filter('tags');
    if (tags && !branches) add(false, push ? 'It only filters tags, so pushing a branch doesn’t start it.' : 'Pull requests have no tags. With a tag filter and no “branches”, it never starts for one.', tags.line);
    if (branches) {
      const {rule, keep} = decide(branches.rules, branch), name = (push ? 'The branch ' : 'The target branch ') + quote(branch);
      if (!branch) add(null, 'Add a branch name to check the branch filter.', branches.line);
      else if (branches.only) add(keep, name + (!rule ? ' matches no pattern in “branches”.' : (keep ? ' matches ' : ' is excluded by ') + quote(rule.pattern) + '.'), rule ? rule.line : branches.line);
      else add(!keep, name + (!rule ? ' isn’t in “branches-ignore”.' : (keep ? ' is ignored by ' : ' is kept by ') + quote(rule.pattern) + '.'), rule ? rule.line : branches.line);
    }

    const paths = filter('paths');
    if (paths) {
      for (const file of files) {
        const {rule, keep} = decide(paths.rules, file);
        const shown = result.files.length < MAX_SHOWN, near = rule || !shown ? null : paths.rules.map(item => ({line: item.line, pattern: item.pattern, better: item.negative ? '' : suggest(item, file)})).find(item => item.better);
        result.files.push({file, counts: paths.only ? keep : !keep, rule, near, loose: shown && !!rule && loose(rule, file)});
      }
      const hits = result.files.filter(item => item.counts).length, all = files.length;
      const some = hits + ' of ' + all + ' changed ' + (all === 1 ? 'file' : 'files');
      if (!all) add(null, 'Add the changed files to check the path filter.', paths.line);
      else if (paths.only) add(hits > 0, hits ? some + ' matched “paths”. One is enough.' : 'No changed file matches “paths”.', paths.line);
      else add(hits > 0, hits ? some + ' fell outside “paths-ignore”. One is enough.' : '“paths-ignore” covers every changed file.', paths.line);
    }
    return result;
  }

  function evaluate(text, scenario) {
    const {events, conditions: jobs} = parse(text), names = scenario.activity === 'push' ? ['push'] : ['pull_request', 'pull_request_target'];
    // A mistake under one event makes GitHub reject the whole file, so check the others too.
    for (const event of events.filter(event => event.name in KEYS && !names.includes(event.name))) {
      try { check(event, {activity: '', branch: '', files: []}); } catch (problem) { if (!(problem instanceof Problem) || problem.invalid) throw problem; }
    }
    return {events: events.map(event => event.name), jobs, results: events.filter(event => names.includes(event.name)).map(event => check(event, scenario))};
  }

  // Git puts unusual names in quotes and writes other alphabets as bytes: "docs/\303\251.md" is docs/é.md.
  function unescape(text) {
    const bytes = [];
    for (const part of text.match(/\\[0-7]{3}|\\.|[^\\]+/g) || []) {
      if (/^\\[0-7]{3}$/.test(part)) bytes.push(parseInt(part.slice(1), 8));
      else bytes.push(...new TextEncoder().encode(part[0] !== '\\' ? part : {t: '\t', n: '\n'}[part[1]] || part.slice(1)));
    }
    return new TextDecoder().decode(new Uint8Array(bytes));
  }

  // Accepts lines from `git diff --name-only`.
  function readPaths(text) {
    return text.split(/\r\n|\n|\r/).map(line => line.trim().replace(/^"(.*)"$/, (all, name) => unescape(name)).replace(/^(?:\.?\/)+/, '')).filter(Boolean);
  }

  const api = {parse, compile, matches, evaluate, readPaths};
  if (typeof module === 'object' && module.exports) { module.exports = api; return; }

  const find = name => document.querySelector('#trigger-' + name);
  const file = find('file'), activity = find('activity'), branch = find('branch'), paths = find('paths');
  const summary = find('summary'), reasons = find('reasons'), results = find('results'), note = find('note');
  const inputs = [file, activity, branch, paths], example = inputs.map(input => input.value);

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

  function item(level, text, line) {
    const entry = node('li', level);
    if (line) {
      const jump = node('button', 'link-button', 'Line ' + line);
      jump.type = 'button';
      jump.addEventListener('click', () => select(line));
      entry.append(jump, ' ');
    }
    entry.append(text);
    return entry;
  }

  function describe({counts, rule, near, loose: wide}) {
    const where = rule ? 'line ' + rule.line + ': ' + rule.pattern : '';
    return (counts ? 'Counts' : 'Doesn’t count') + (rule ? ' · ' + where : ' · no pattern matches')
      + (wide ? '. GitHub doesn’t need a slash after “**”, so this pattern also matches part of a name.' : '')
      + (near ? '. Did you mean ' + quote(near.better) + ' on line ' + near.line + '?' : '');
  }

  function render() {
    for (const list of [reasons, results]) list.replaceChildren();
    note.textContent = '';
    find('files').hidden = true;
    const push = activity.value === 'push', event = push ? 'a push' : 'pull requests';
    find('branch-label').textContent = push ? 'Branch you push' : 'Branch the pull request targets';
    if (!file.value.trim()) return void (summary.textContent = 'Paste a workflow file to check it.');
    let found;
    try {
      found = evaluate(file.value, {activity: activity.value, branch: branch.value.trim(), files: readPaths(paths.value)});
    } catch (problem) {
      if (!(problem instanceof Problem)) throw problem;
      summary.textContent = problem.invalid ? 'GitHub can’t read this workflow, so it won’t start.' : 'We couldn’t check this file.';
      return void reasons.append(item(problem.invalid ? 'error' : 'warning', problem.message, problem.line));
    }
    const {events, jobs, results: checks} = found;
    if (!checks.length) {
      summary.textContent = 'No. This workflow doesn’t listen for ' + event + '.';
      return void reasons.append(item('', events.length ? 'It listens for ' + events.slice(0, 20).join(', ') + '.' : 'It has no events.'));
    }
    const run = checks.some(result => result.run) ? true : checks.some(result => result.run === null) ? null : false;
    summary.textContent = run ? 'Yes. The filters match, so GitHub should start this workflow.' : run === null ? 'We need one more detail.' : 'No. GitHub doesn’t start this workflow.';
    for (const result of checks) {
      const prefix = checks.length > 1 ? result.event + ': ' : '';
      for (const {text, line} of result.warnings) reasons.append(item('warning', prefix + text, line));
      for (const {ok, text, line} of result.steps) reasons.append(item(ok === false ? 'error' : ok ? 'ok' : 'warning', prefix + text, line));
      if (!result.steps.length) reasons.append(item('ok', prefix + 'It has no filters.', result.line));
      for (const entry of result.files.slice(0, MAX_SHOWN)) {
        results.append(node('li', entry.counts ? 'ok' : '', node('code', '', entry.file), node('span', '', prefix + describe(entry))));
      }
      if (result.files.length > MAX_SHOWN) note.textContent = 'Showing the first ' + MAX_SHOWN + ' files. All of them count toward the answer.';
    }
    find('files').hidden = !results.children.length;
    if (run && jobs.length) {
      const names = jobs.slice(0, 10).map(({job}) => job).join(', ') + (jobs.length > 10 ? ' and more' : '');
      reasons.append(item('', (jobs.length === 1 ? 'One job has its own “if” and may still be skipped: ' : jobs.length + ' jobs have their own “if” and may still be skipped: ') + names + '. We don’t check those conditions.', jobs[0].line));
    }
  }

  let timer;
  const later = () => { clearTimeout(timer); timer = setTimeout(render, 150); };
  for (const input of inputs) input.addEventListener('input', later);
  find('clear').addEventListener('click', () => { file.value = paths.value = ''; render(); file.focus(); });
  find('example').addEventListener('click', () => { inputs.forEach((input, i) => { input.value = example[i]; }); render(); });
  render();
})();
