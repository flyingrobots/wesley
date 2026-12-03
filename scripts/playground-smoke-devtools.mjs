import { performance } from 'node:perf_hooks';

export function createChromeTarget(command) {
  // The first command includes Chrome and profile startup on the CI runner.
  return command('Target.createTarget', { url: 'about:blank' }, undefined, 30_000);
}

export function browserCommands(chrome, observeEvent) {
  const requests = new Map();
  let nextId = 0;
  let buffer = '';
  let unavailable;
  const markUnavailable = (reason) => {
    unavailable ??= reason;
    for (const request of requests.values()) request.fail(unavailable);
  };

  chrome.once('exit', () => markUnavailable('Chrome exited'));
  const input = chrome.stdio[3];
  input.on('error', (error) => {
    markUnavailable(`DevTools input pipe failed: ${error.message}`);
  });
  input.once('end', () => markUnavailable('DevTools input pipe closed'));
  // The child pipe is a duplex stream. Read its peer EOF while waiting for a reply.
  input.resume();
  chrome.stdio[4].on('error', (error) => {
    markUnavailable(`DevTools output pipe failed: ${error.message}`);
  });
  chrome.stdio[4].once('end', () => markUnavailable('DevTools output pipe closed'));
  chrome.stdio[4].setEncoding('utf8').on('data', (data) => {
    // Chrome's DevTools pipe uses a null byte between JSON messages.
    const messages = (buffer + data).split('\0');
    buffer = messages.pop();
    for (const message of messages) {
      const response = JSON.parse(message);
      if (response.method) {
        observeEvent(response);
        continue;
      }
      const request = requests.get(response.id);
      if (!request) continue;
      if (response.error) request.reject(new Error(response.error.message));
      else request.resolve(response.result);
    }
  });

  return async (method, params, sessionId, timeoutMs = 5000) => {
    const id = ++nextId;
    const { promise, resolve, reject } = Promise.withResolvers();
    const started = performance.now();
    const fail = (reason) => {
      const elapsed = Math.round(performance.now() - started);
      reject(
        new Error(
          `${reason} before answering ${method} after ${elapsed} ms (${chromeState(chrome)})`
        )
      );
    };
    requests.set(id, { resolve, reject, fail });
    const deadline = setTimeout(() => fail('Chrome reached its DevTools deadline'), timeoutMs);
    try {
      if (unavailable) fail(unavailable);
      else input.write(JSON.stringify({ id, method, params, sessionId }) + '\0');
      return await promise;
    } finally {
      clearTimeout(deadline);
      requests.delete(id);
    }
  };
}

function chromeState(chrome) {
  if (chrome.exitCode !== null) return `exit code ${chrome.exitCode}`;
  if (chrome.signalCode !== null) return `signal ${chrome.signalCode}`;
  return 'process running';
}
