import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cp, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const assets = new URL('../site/', import.meta.url);
const browser = process.env.CHROME_BIN || 'google-chrome';
const directory = await mkdtemp(join(tmpdir(), 'wesley-playground-a11y-'));

try {
  const fixture = join(directory, 'site');
  await cp(assets, fixture, { recursive: true });
  const page = join(fixture, 'index.html');
  const html = (await readFile(page, 'utf8'))
    .replaceAll(/<script\b[^>]*src="(?!\.\/playground\.js)[^"]+"[^>]*><\/script>/g, '')
    .replaceAll(/<link\b[^>]*href="https:[^"]*"[^>]*>/g, '');
  await writeFile(page, html.replace('</body>', `${browserChecks()}\n</body>`));

  const result = spawnSync(
    browser,
    [
      '--headless',
      '--no-first-run',
      '--disable-extensions',
      '--disable-background-networking',
      '--allow-file-access-from-files',
      `--user-data-dir=${join(directory, 'profile')}`,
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
  console.log(
    'Playground keyboard navigation, labeled panels, live regions and focus outline passed.'
  );
} finally {
  await rm(directory, { recursive: true, force: true });
}

function browserChecks() {
  return `
<script type="module">
function check(condition, label) {
  if (!condition) throw new Error(label);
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
  const editor = document.getElementById('pg-sdl-editor');
  editor.focus();
  const outline = getComputedStyle(editor);
  const colorProbe = new OffscreenCanvas(1, 1).getContext('2d');
  colorProbe.fillStyle = outline.outlineColor;
  colorProbe.fillRect(0, 0, 1, 1);
  const alpha = colorProbe.getImageData(0, 0, 1, 1).data[3];
  check(editor.matches(':focus-visible') && outline.outlineStyle === 'solid' &&
    Number.parseFloat(outline.outlineWidth) > 0 && alpha > 0, 'editor needs a visible keyboard focus outline');
  check(document.getElementById('pg-status')?.getAttribute('role') === 'status', 'compiler status needs a live region');
  check(document.getElementById('pg-db-status')?.getAttribute('role') === 'status', 'database summary needs a live region');
  document.body.dataset.a11ySmoke = 'passed';
} catch (error) {
  document.body.dataset.a11ySmoke = error.message;
}
</script>
`;
}
