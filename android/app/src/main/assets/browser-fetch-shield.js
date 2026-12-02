(() => {
    const policy = window.__asterionWebRequestPolicy;
    if (!policy || window !== window.top || !/^https?:$/.test(location.protocol)) return;

    const fetchResource = window.fetch.bind(window);
    const pending = new Map();
    let sequence = 0;

    policy.onmessage = event => {
        let decision;
        try { decision = JSON.parse(event.data); }
        catch (_) { return; }
        if (typeof decision?.blocked !== "boolean") return;
        pending.get(decision.id)?.(decision.blocked);
    };

    window.fetch = function fetch(input, options) {
        const request = input instanceof Request ? input : null;
        const mode = options?.mode ?? request?.mode;
        if (mode !== "no-cors" || pending.size >= 64) return fetchResource(input, options);

        let target;
        try {
            target = new URL(request ? request.url : input, document.baseURI);
        } catch (_) {
            return fetchResource(input, options);
        }
        if (!/^https?:$/.test(target.protocol) || target.origin === location.origin ||
            target.href.length > 4096) return fetchResource(input, options);

        const signal = options?.signal ?? request?.signal;
        if (signal?.aborted) return fetchResource(input, options);

        // A synthetic HTTP error from shouldInterceptRequest can still appear
        // as a successful opaque response. Enforce the policy before issuing
        // the request so blocked resources reject Fetch with a network error.
        return new Promise((resolve, reject) => {
            const id = ++sequence;
            const finish = (blocked) => {
                if (!pending.delete(id)) return;
                clearTimeout(timer);
                if (signal instanceof AbortSignal) signal.removeEventListener("abort", abort);
                if (signal?.aborted) reject(signal.reason ?? new DOMException("Aborted", "AbortError"));
                else if (blocked) reject(new TypeError("Failed to fetch"));
                else resolve(fetchResource(input, options));
            };
            const abort = () => finish(false);
            const timer = setTimeout(() => finish(false), 220);
            pending.set(id, finish);
            if (signal instanceof AbortSignal) signal.addEventListener("abort", abort, {once: true});
            try { policy.postMessage(JSON.stringify({id, url: target.href})); }
            catch (_) { finish(false); }
        });
    };
})();
