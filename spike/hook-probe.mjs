import http from 'node:http';

const port = Number(process.env.PROBE_PORT ?? 47899);
const mode = process.env.PROBE_MODE ?? 'hold';
const delay = Number(process.env.PROBE_DELAY ?? 0) * 1000;
const started = Date.now();

const stamp = () => new Date().toISOString().slice(11, 23);

function log(...parts) {
  console.log(stamp(), ...parts);
}

const allowBody = JSON.stringify({
  hookSpecificOutput: { hookEventName: 'PermissionRequest', decision: { behavior: 'allow' } },
});

const server = http.createServer((req, res) => {
  const chunks = [];
  req.on('data', (c) => chunks.push(c));
  req.on('end', () => {
    let body = {};
    try {
      body = JSON.parse(Buffer.concat(chunks).toString('utf8'));
    } catch {
      body = { parseError: true };
    }
    const t0 = Date.now();
    log(req.method, req.url, body.hook_event_name, body.session_id, body.tool_name ?? '', body.notification_type ?? '');

    if (!req.url.endsWith('/PermissionRequest')) {
      res.writeHead(200).end();
      return;
    }

    res.on('close', () => {
      log('  connection closed after', Date.now() - t0, 'ms', res.writableEnded ? '(answered)' : '(NOT answered — client gave up)');
    });

    if (mode === 'hold') {
      log('  holding PermissionRequest (mode=hold)');
      return;
    }
    setTimeout(() => {
      if (mode === 'allow') {
        res.writeHead(200, { 'content-type': 'application/json' }).end(allowBody);
      } else if (mode === 'error') {
        res.writeHead(500).end();
      } else {
        res.writeHead(200).end();
      }
      log('  answered PermissionRequest with mode', mode);
    }, delay);
  });
});

server.listen(port, '127.0.0.1', () => {
  log(`hook-probe listening on 127.0.0.1:${port} mode=${mode} delay=${delay}ms (started ${started})`);
});
