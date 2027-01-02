const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { test } = require('node:test');
const vm = require('node:vm');

const source = readFileSync(join(__dirname, '../assets/analytics.js'), 'utf8');

function load(userId = '', previousUser, sdkAvailable = true, webAnalytics = true, production = false, page = {}) {
    const calls = [];
    let script;
    let options;
    const posthog = {
        init(token, config) {
            assert.equal(token, 'phc_test');
            options = config;
            config.loaded(this);
        },
        get_property(name) { assert.equal(name, '$user_id'); return previousUser; },
        reset(resetDevice) { calls.push(['reset', resetDevice]); },
        identify(id) { calls.push(['identify', id]); },
        capture(...args) { calls.push(['capture', ...args]); },
    };
    const context = {
        window: { location: { hostname: 'nitpick.sh' }, posthog: sdkAvailable ? posthog : undefined },
    location: { pathname: page.pathname || "/" },
        document: {
      referrer: "",
            querySelector(selector) {
                assert.equal(selector, '[data-waitlist-joined]');
                return page.joined ? {} : null;
            },
            currentScript: { dataset: {
                projectToken: 'phc_test', apiHost: production ? 'https://us.i.posthog.com' : 'https://eu.i.posthog.com',
                sdkUrl: 'https://eu-assets.i.posthog.com/static/array.js', userId,
                webAnalytics: String(webAnalytics),
            } },
            createElement(tag) { assert.equal(tag, 'script'); return {}; },
            head: { appendChild(element) { script = element; } },
        },
    };
    vm.runInNewContext(source, context);
    assert.equal(script.async, true);
    assert.equal(script.src, production ? 'https://e.nitpick.sh/static/array.js' : 'https://eu-assets.i.posthog.com/static/array.js');
    assert.deepEqual(calls, [], 'loading the SDK must not block on tracking');
    script.onload();
    return { calls, options };
}

test('anonymous visits keep their identity and capture exactly one pageview', () => {
    const { calls, options } = load();
    assert.deepEqual(calls, [['capture', '$pageview']]);
    assert.equal(options.api_host, 'https://eu.i.posthog.com');
    assert.equal(options.capture_pageview, false);
    assert.equal(options.capture_pageleave, true);
    assert.equal(options.person_profiles, 'identified_only');
    assert.equal(options.autocapture, false);
    assert.equal(options.capture_exceptions, false);
    assert.equal(options.capture_performance.web_vitals, true);
    assert.equal(options.disable_session_recording, true);
    assert.equal(options.disable_surveys, true);
});

test('identifies before the first signed-in pageview, without resetting anonymous history', () => {
    assert.deepEqual(load('user-a').calls, [['identify', 'user-a'], ['capture', '$pageview']]);
    assert.deepEqual(load('user-a', 'user-a').calls, [['identify', 'user-a'], ['capture', '$pageview']]);
});

test('sign-out resets the identity and device before capturing another pageview', () => {
    assert.deepEqual(load('', 'user-a').calls, [['reset', true], ['capture', '$pageview']]);
});

test('switching accounts resets before identifying the next user', () => {
    assert.deepEqual(load('user-b', 'user-a').calls, [
        ['reset', true], ['identify', 'user-b'], ['capture', '$pageview'],
    ]);
});

test('missing SDK does not throw or affect the page', () => {
    assert.deepEqual(load('', undefined, false).calls, []);
});

test('without web analytics, never emits pageviews, pageleaves or Web Vitals', () => {
    const { calls, options } = load('user-a', undefined, true, false);
    assert.deepEqual(calls, [['identify', 'user-a']]);
    assert.equal(options.capture_pageleave, false);
    assert.equal(options.capture_performance, false);
    assert.equal(options.enable_heatmaps, false);
    assert.equal(options.advanced_disable_feature_flags, true);
});

test('never captures exceptions (PostHog error tracking is not used)', () => {
    assert.equal(load().options.capture_exceptions, false);
    assert.equal(load('', undefined, true, false).options.capture_exceptions, false);
});

test('private routes and callback parameters never load the SDK', () => {
    for (const url of ['/dashboard', '/?code=test', '/#private', '/auth/callback']) {
        vm.runInNewContext(source, {
            location: new URL(url, 'https://example.test'),
            document: { referrer: '' },
        });
    }
});

test('US browser SDK and events use the first-party proxy', () => {
    const { options } = load('', undefined, true, true, true);
    assert.equal(options.api_host, 'https://e.nitpick.sh');
    assert.equal(options.ui_host, 'https://us.posthog.com');
});

test('a completed waitlist request sends one event without properties', () => {
    const joined = { pathname: '/waitlist', joined: true };
    assert.deepEqual(load('', undefined, true, true, false, joined).calls,
        [['capture', '$pageview'], ['capture', 'waitlist_joined']]);
    assert.deepEqual(load('user-a', undefined, true, true, false, joined).calls,
        [['identify', 'user-a'], ['capture', '$pageview'], ['capture', 'waitlist_joined']]);
    assert.deepEqual(load('user-b', 'user-a', true, true, false, joined).calls,
        [['reset', true], ['identify', 'user-b'], ['capture', '$pageview'], ['capture', 'waitlist_joined']]);
});

test('opening the waitlist form or failing it only counts a pageview', () => {
    assert.deepEqual(load('', undefined, true, true, false, { pathname: '/waitlist' }).calls,
        [['capture', '$pageview']]);
});

test('a free tool page sends only its pageview', () => {
    for (const pathname of ['/tools', '/tools/codeowners-validator', '/tools/github-actions-trigger-checker'])
        assert.deepEqual(load('', undefined, true, true, false, { pathname }).calls, [['capture', '$pageview']]);
});
