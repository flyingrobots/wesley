import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { pathToFileURL } from 'node:url';

const assets = new URL('../site/', import.meta.url);
const browser = process.env.CHROME_BIN || 'google-chrome';
const directory = await mkdtemp(join(tmpdir(), 'wesley-playground-a11y-'));

try {
  for (const mode of ['textarea', 'jim']) {
    await checkEditor(mode);
  }
} finally {
  await rm(directory, { recursive: true, force: true });
}

async function checkEditor(mode) {
  const fixture = join(directory, mode);
  await cp(assets, fixture, {
    recursive: true,
    filter: (source) => mode === 'jim' || basename(source) !== 'jim-web.js'
  });
  const page = join(fixture, 'index.html');
  const html = (await readFile(page, 'utf8'))
    .replaceAll(/<script\b[^>]*src="(?!\.\/playground\.js)[^"]+"[^>]*><\/script>/g, '')
    .replaceAll(/<link\b[^>]*href="https:[^"]*"[^>]*>/g, '');
  await writeFile(page, html.replace('</body>', `${browserChecks(mode)}\n</body>`));

  const result = spawnSync(
    browser,
    [
      '--headless',
      '--no-first-run',
      '--disable-extensions',
      '--disable-background-networking',
      '--allow-file-access-from-files',
      `--user-data-dir=${join(directory, `${mode}-profile`)}`,
      '--dump-dom',
      '--virtual-time-budget=4000',
      pathToFileURL(page).href
    ],
    { encoding: 'utf8', timeout: 15_000 }
  );

  if (result.error) throw result.error;
  assert.equal(result.status, 0, result.stderr);
  const verdict = result.stdout.match(/data-a11y-smoke="([^"]+)"/)?.[1];
  assert.equal(verdict, 'passed', verdict ?? 'Browser checks did not run');
  const focusContrast = result.stdout.match(/data-focus-contrast="([^"]+)"/)?.[1];
  console.log(
    `Playground ${mode} accessibility checks passed. Editor focus contrast: ${focusContrast}:1.`
  );
}

function browserChecks(mode) {
  return `
<script type="module">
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
    editor = host.querySelector('canvas');
    check(editor && !host.hidden, 'Jim should mount the canvas');
    for (const shiftKey of [false, true]) {
      const event = new KeyboardEvent('keydown', {
        key: 'Tab',
        shiftKey,
        bubbles: true,
        cancelable: true
      });
      editor.dispatchEvent(event);
      check(!event.defaultPrevented, 'Jim should allow ' + (shiftKey ? 'Shift+Tab' : 'Tab') + ' to leave');
    }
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
</script>
`;
}
