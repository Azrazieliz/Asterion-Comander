from pathlib import Path
import shutil
import subprocess

import pytest


def test_opaque_blocked_fetch_never_contacts_the_origin():
    node = shutil.which("node")
    if node is None:
        pytest.skip("Node.js is required for the Browser fetch policy regression")
    root = Path(__file__).resolve().parents[1]
    script = root / "android/app/src/main/assets/browser-fetch-shield.js"
    subprocess.run([node, "-e", r"""
const assert = require('node:assert/strict');
const fs = require('node:fs');
const http = require('node:http');
const vm = require('node:vm');
let requests = [];
let policyQueries = [];
const server = http.createServer((request, response) => {
    requests.push(request.url);
    response.end('ok');
});
server.listen(0, '127.0.0.1', async () => {
    try {
        const resource = `http://127.0.0.1:${server.address().port}`;
        const source = new URL('https://ordinary-site.example/');
        const policy = {
            postMessage(data) {
                const {id, url} = JSON.parse(data);
                const path = new URL(url).pathname;
                policyQueries.push(path);
                if (path === '/pending') return;
                this.onmessage({data: JSON.stringify({id, blocked: path === '/tracker'})});
            }
        };
        const web = {fetch, __asterionWebRequestPolicy: policy};
        web.top = web;
        vm.runInNewContext(fs.readFileSync(process.argv[1], 'utf8'), {
            window: web, location: source, document: {baseURI: source.href},
            URL, Request, AbortSignal, DOMException, setTimeout, clearTimeout
        });
        await assert.rejects(web.fetch(resource + '/tracker', {mode: 'no-cors'}),
            {name: 'TypeError', message: 'Failed to fetch'});
        assert.deepEqual(requests, []);
        const allowed = await web.fetch(new Request(resource + '/image', {mode: 'no-cors'}));
        assert.equal(await allowed.text(), 'ok');
        const normal = await web.fetch(resource + '/cors');
        assert.equal(await normal.text(), 'ok');
        const controller = new AbortController();
        const pending = web.fetch(resource + '/pending', {mode: 'no-cors', signal: controller.signal});
        controller.abort();
        await assert.rejects(pending, {name: 'AbortError'});
        assert.deepEqual(policyQueries, ['/tracker', '/image', '/pending']);
        assert.deepEqual(requests, ['/image', '/cors']);
    } catch (error) {
        console.error(error);
        process.exitCode = 1;
    } finally {
        server.closeAllConnections();
        server.close();
    }
});
""", str(script)], check=True, timeout=15, capture_output=True, text=True)
