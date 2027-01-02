// Loaded with defer; the SDK is fetched asynchronously and never blocks the UI.
(function () {
    // Keep callbacks, private views and search parameters out of browser telemetry.
    if (location.search || location.hash || document.referrer.includes('?') ||
        !/^\/(?:blog(?:\/[-a-z0-9/]+)?|docs(?:\/[-a-z0-9/]+)?|tools(?:\/[-a-z0-9]+)?|pricing|about|waitlist|projects(?:\/[-a-z0-9/]+)?|categories(?:\/[-a-z0-9/]+)?)?$/.test(location.pathname)) return;
    var config = document.currentScript.dataset;
    var useProxy = window.location.hostname === "nitpick.sh" && config.apiHost === "https://us.i.posthog.com";
    var proxyHost = "https://e.nitpick.sh";
    var sdk = document.createElement('script');
    sdk.src = useProxy ? proxyHost + '/static/array.js' : config.sdkUrl;
    sdk.async = true;
    sdk.onload = function () {
        if (!window.posthog) return;
        window.posthog.init(config.projectToken, {
            api_host: useProxy ? proxyHost : config.apiHost,
            ui_host: useProxy ? 'https://us.posthog.com' : undefined,
            person_profiles: 'identified_only',
            capture_pageview: false,
            capture_pageleave: config.webAnalytics === 'true',
            autocapture: false,
            capture_exceptions: false,
            capture_performance: config.webAnalytics === 'true' ? { web_vitals: true } : false,
            disable_session_recording: true,
            disable_surveys: true,
            enable_heatmaps: false,
            advanced_disable_feature_flags: true,
            loaded: function (posthog) {
                // Clear a previous account before capturing signed-out visits or
                // switching accounts. Keep anonymous IDs stable between pages.
                var previousUser = posthog.get_property('$user_id');
                if (previousUser && previousUser !== config.userId) posthog.reset(true);
                if (config.userId) posthog.identify(config.userId);
                if (config.webAnalytics === 'true') posthog.capture('$pageview');
                // Rendered only after the server accepted a waitlist request. No properties:
                // the address never reaches the browser script.
                if (document.querySelector('[data-waitlist-joined]')) posthog.capture('waitlist_joined');
            }
        });
    };
    document.head.appendChild(sdk);
})();
