import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { cp, mkdtemp } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { performance } from 'node:perf_hooks';
import { setTimeout as delay } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';

import { removeSmokeDirectory } from './playground-smoke-cleanup.mjs';

const assets = new URL('../site/', import.meta.url);
const browser = process.env.CHROME_BIN || 'google-chrome';
const chromeStartupDeadlineMs = 30_000;
const directory = await mkdtemp(join(tmpdir(), 'wesley-playground-a11y-'));

try {
  for (const mode of ['textarea', 'jim']) {
    await checkEditor(mode);
  }
} finally {
  await removeSmokeDirectory(directory);
}

async function checkEditor(mode) {
  const fixture = join(directory, mode);
  const omittedAssets = new Set(['hero.js', 'inspector.js']);
  if (mode === 'textarea') omittedAssets.add('jim-web.js');
  await cp(assets, fixture, {
    recursive: true,
    filter: (source) => !omittedAssets.has(basename(source))
  });
  const pageUrl = pathToFileURL(join(fixture, 'index.html')).href;

  const profile = join(directory, `${mode}-profile`);
  const chrome = spawn(
    browser,
    [
      '--headless',
      '--no-first-run',
      '--disable-extensions',
      '--disable-background-networking',
      '--allow-file-access-from-files',
      '--remote-debugging-pipe',
      `--user-data-dir=${profile}`
    ],
    { stdio: ['ignore', 'ignore', 'inherit', 'pipe', 'pipe'] }
  );
  const stopped = new Promise((resolve) => chrome.once('close', resolve));
  try {
    await once(chrome, 'spawn');
    const requestedResources = new Set();
    const command = browserCommands(chrome, ({ method, params }) => {
      if (method === 'Network.requestWillBeSent') requestedResources.add(params.request.url);
    });
    // The first command includes Chrome and profile startup on the CI runner.
    const { targetId } = await command(
      'Target.createTarget',
      { url: 'about:blank' },
      undefined,
      chromeStartupDeadlineMs
    );
    const { sessionId } = await command('Target.attachToTarget', { targetId, flatten: true });
    await command('Network.enable', {}, sessionId);
    await command('Network.setBlockedURLs', { urls: ['http://*', 'https://*'] }, sessionId);
    await command('Page.navigate', { url: pageUrl }, sessionId);

    async function evaluate(expression, timeoutMs) {
      const response = await command(
        'Runtime.evaluate',
        { expression, awaitPromise: true, returnByValue: true },
        sessionId,
        timeoutMs
      );
      assert.equal(response.exceptionDetails, undefined, response.exceptionDetails?.text);
      return response.result.value;
    }

    let ready = false;
    const deadline = Date.now() + 5000;
    while (!ready && Date.now() < deadline) {
      ready = await evaluate(
        `location.href === ${JSON.stringify(pageUrl)} && document.readyState === 'complete'`
      );
      if (!ready) await delay(20);
    }
    assert.ok(ready, 'Playground fixture did not load');
    await evaluate(browserChecks(mode));
    const verdict = await evaluate('document.body.dataset.a11ySmoke');
    assert.equal(verdict, 'passed', verdict ?? 'Browser checks did not run');

    const editor = mode === 'jim' ? '#pg-jim-host canvas' : '#pg-sdl-editor';
    await evaluate('document.getElementById("pg-tab-schema").focus()');
    for (const [backwards, selector] of [
      [false, editor],
      [false, '[data-cmd="wesley schema lower"]'],
      [true, editor],
      [true, '#pg-tab-schema']
    ]) {
      const key = {
        key: 'Tab',
        code: 'Tab',
        windowsVirtualKeyCode: 9,
        modifiers: backwards ? 8 : 0
      };
      await command('Input.dispatchKeyEvent', { ...key, type: 'rawKeyDown' }, sessionId);
      await command('Input.dispatchKeyEvent', { ...key, type: 'keyUp' }, sessionId);
      const focused = await evaluate(`document.activeElement.matches(${JSON.stringify(selector)})`);
      if (!focused) {
        const direction = backwards ? 'Shift+Tab' : 'Tab';
        const active = await evaluate('document.activeElement.outerHTML.slice(0, 160)');
        assert.fail(`${mode}: ${direction} should focus ${selector}, got ${active}`);
      }
    }

    if (mode === 'jim') {
      const result = await evaluate(`(${observeJimBehavior.toString()})()`, 12_000);
      assert.deepEqual(result, { glyphs: true, quit: true, forcedQuit: true });
    }

    if (mode === 'textarea' && process.argv.includes('--model-emitters')) {
      await evaluate(`(${observeExternalModels.toString()})()`, 12_000);
      for (const asset of ['wesley_rust_web.mjs', 'wesley_rust_web_bg.wasm', 'typescript.mjs']) {
        assert.ok(
          [...requestedResources].some((name) => name.endsWith('/emitters/' + asset)),
          `Missing ${asset} request`
        );
      }
      console.log('The playground tabs and terminal used both external model emitters.');
    }

    const focusContrast = await evaluate('document.body.dataset.focusContrast');
    console.log(
      `Playground ${mode} accessibility checks passed. Editor focus contrast: ${focusContrast}:1.`
    );
  } finally {
    chrome.stdio[3].destroy();
    chrome.stdio[4].destroy();
    if (chrome.exitCode === null && chrome.signalCode === null) chrome.kill();
    if (!(await closedWithin(stopped))) {
      chrome.kill('SIGKILL');
      chrome.unref();
      assert.ok(await closedWithin(stopped), 'Chrome did not stop after SIGKILL');
    }
  }
}

async function closedWithin(stopped) {
  const timeout = new AbortController();
  try {
    return await Promise.race([
      stopped.then(() => true),
      delay(2000, false, { signal: timeout.signal })
    ]);
  } finally {
    timeout.abort();
  }
}

function browserCommands(chrome, observeEvent) {
  const requests = new Map();
  let nextId = 0;
  let buffer = '';
  let unavailable;
  const markUnavailable = (reason) => {
    unavailable ??= reason;
    for (const request of requests.values()) request.fail(unavailable);
  };

  chrome.once('exit', () => markUnavailable('Chrome exited'));
  chrome.stdio[3].on('error', (error) => {
    markUnavailable(`DevTools input pipe failed: ${error.message}`);
  });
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
      else chrome.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + '\0');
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

async function observeJimBehavior() {
  const { document, CanvasRenderingContext2D, KeyboardEvent, requestAnimationFrame } = globalThis;
  const { mountJimBrowser } = await import('./jim-web.js');

  async function checkEditor(command) {
    const host = document.createElement('section');
    host.style.cssText = 'width:720px;height:340px';
    document.body.append(host);
    const glyphs = new Set();
    const changes = [];
    const previousFillText = CanvasRenderingContext2D.prototype.fillText;
    CanvasRenderingContext2D.prototype.fillText = function (text, ...args) {
      if (host.contains(this.canvas)) glyphs.add(text);
      return previousFillText.call(this, text, ...args);
    };
    let app;
    try {
      app = await mountJimBrowser(host, {
        files: { '/workspace/sample.graphql': { content: '# 字β', readOnly: false } },
        onChange: (_path, content) => changes.push(content)
      });
      const input = host.querySelector('textarea');
      if (!input) throw new Error('Jim did not create an editor input');
      const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
      const type = async (keys) => {
        for (const key of keys) {
          input.dispatchEvent(
            new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })
          );
          await frame();
        }
      };
      const observe = async (condition) => {
        const deadline = performance.now() + 1500;
        while (!condition() && performance.now() < deadline) await frame();
        return condition();
      };

      await type([...':e /workspace/sample.graphql', 'Enter']);
      if (command === undefined) {
        return await observe(() => glyphs.has('字') && glyphs.has('β'));
      }
      await type([...command, 'Enter', 'i', 'x', 'Escape']);
      return await observe(
        () => changes.includes('x# 字β') && Boolean(host.querySelector('canvas'))
      );
    } finally {
      await app?.stop();
      CanvasRenderingContext2D.prototype.fillText = previousFillText;
      host.remove();
    }
  }

  return {
    glyphs: await checkEditor(),
    quit: await checkEditor(':quit'),
    forcedQuit: await checkEditor(':q!')
  };
}

async function observeExternalModels() {
  const { document, MutationObserver, Event } = globalThis;
  const wait = (condition) =>
    new Promise((resolve) => {
      if (condition()) {
        resolve();
        return;
      }
      const observer = new MutationObserver(() => {
        if (condition()) {
          observer.disconnect();
          resolve();
        }
      });
      observer.observe(document.body, { childList: true, subtree: true, characterData: true });
    });
  const terminal = document.getElementById('pg-term-output');
  const input = document.getElementById('pg-term-input');
  const form = document.getElementById('pg-term-form');
  for (const [key, language, model, printer] of [
    ['rs', 'rust', 'pub struct User', 'pub type DateTime = String;\n#[derive('],
    ['ts', 'typescript', 'export interface User', '\n    id: string;']
  ]) {
    document.getElementById(`pg-tab-${key}`).click();
    const panel = document.getElementById(`pg-panel-${key}`);
    await wait(() => panel.textContent.includes(model));
    if (!panel.textContent.includes(printer))
      throw new Error(`Unexpected ${language} preview printer`);
    input.value = `wesley emit ${language}`;
    form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
    await wait(() => terminal.lastElementChild?.textContent.includes(model));
    if (!terminal.lastElementChild.textContent.includes(printer)) {
      throw new Error(`Unexpected ${language} terminal printer`);
    }
  }
}

function browserChecks(mode) {
  return `
(async () => {
function check(condition, label) {
  if (!condition) throw new Error(label);
}

function focusContrast(element, outlineColor) {
  // The outline is inset. Composite the editor and its ancestor background
  // colors to approximate the adjacent fill at this edge of the workbench.
  const layers = [];
  for (let ancestor = element; ancestor; ancestor = ancestor.parentElement) {
    layers.unshift(getComputedStyle(ancestor).backgroundColor);
  }
  const probe = new OffscreenCanvas(1, 1).getContext('2d');
  for (const color of layers) {
    probe.fillStyle = color;
    probe.fillRect(0, 0, 1, 1);
  }
  const background = probe.getImageData(0, 0, 1, 1).data;
  probe.fillStyle = outlineColor;
  probe.fillRect(0, 0, 1, 1);
  const outline = probe.getImageData(0, 0, 1, 1).data;
  function luminance([red, green, blue]) {
    const linear = channel => {
      const srgb = channel / 255;
      return srgb <= 0.04045 ? srgb / 12.92 : ((srgb + 0.055) / 1.055) ** 2.4;
    };
    return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue);
  }
  const levels = [luminance(background), luminance(outline)];
  return (Math.max(...levels) + 0.05) / (Math.min(...levels) + 0.05);
}

try {
  const tabs = [...document.querySelectorAll('[data-wb-file]')];
  check(tabs.length > 1, 'missing workspace tabs');
  const tabList = tabs[0].closest('[role="tablist"]');
  check(tabList && tabs.every(tab =>
    tab.getAttribute('role') === 'tab' && tab.closest('[role="tablist"]') === tabList
  ), 'workspace buttons need tab roles in a shared tablist');
  const panels = tabs.map(tab => document.getElementById(tab.getAttribute('aria-controls')));
  check(new Set(panels).size === tabs.length && panels.every((panel, index) =>
    panel?.getAttribute('role') === 'tabpanel' && panel.getAttribute('aria-labelledby') === tabs[index].id
  ), 'tabs need uniquely labeled panels');
  check(panels.filter(panel => !panel.hidden).length === 1, 'one panel should start visible');
  tabs[0].focus();
  tabs[0].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
  check(document.activeElement === tabs[1] && !panels[1].hidden && panels[0].hidden, 'Right should activate the next tab');
  tabs[1].dispatchEvent(new KeyboardEvent('keydown', { key: 'End', bubbles: true }));
  const last = tabs.length - 1;
  check(document.activeElement === tabs[last] && !panels[last].hidden, 'End should activate the last tab');
  tabs[last].dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
  check(document.activeElement === tabs[0] && !panels[0].hidden, 'Right should wrap to the first tab');
  check(tabs.filter(tab => tab.tabIndex === 0).length === 1, 'the tab list should have one tab stop');
  let editor = document.getElementById('pg-sdl-editor');
  if (${JSON.stringify(mode)} === 'jim') {
    const host = document.getElementById('pg-jim-host');
    const deadline = performance.now() + 1000;
    while (!host.querySelector('canvas') && performance.now() < deadline) {
      await new Promise(resolve => setTimeout(resolve, 20));
    }
    check(editor.getClientRects().length === 0, 'Jim should hide the fallback textarea');
    editor = host.querySelector('canvas');
    check(editor && !host.hidden, 'Jim should mount the canvas');
  }
  editor.focus();
  const outline = getComputedStyle(editor);
  check(editor.matches(':focus-visible') && outline.outlineStyle === 'solid' &&
    Number.parseFloat(outline.outlineWidth) > 0, 'editor needs a visible keyboard focus outline');
  // WCAG 1.4.11 sets a 3:1 minimum for the focus indicator against its adjacent fill.
  const contrast = focusContrast(editor, outline.outlineColor);
  check(contrast >= 3, 'editor focus outline contrast is ' + contrast.toFixed(2) + ':1; expected at least 3:1');
  document.body.dataset.focusContrast = contrast.toFixed(2);
  check(document.getElementById('pg-status')?.getAttribute('role') === 'status', 'compiler status needs a live region');
  check(document.getElementById('pg-db-status')?.getAttribute('role') === 'status', 'database summary needs a live region');
  document.body.dataset.a11ySmoke = 'passed';
} catch (error) {
  document.body.dataset.a11ySmoke = error.message;
}
})()
`;
}
