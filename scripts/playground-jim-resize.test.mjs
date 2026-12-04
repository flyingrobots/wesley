import assert from 'node:assert/strict';
import test from 'node:test';

function createFakeDom({ cssWidth, cssHeight, dpr }) {
  let box = { cssWidth, cssHeight };
  let resizeCallback = null;
  let canvasEl = null;
  let textareaEl = null;
  let drawBounds = { maxTextX: 0, maxTextY: 0, maxRectX: 0, maxRectY: 0, texts: [] };
  const drawWaiters = new Set();
  const notifyDrawWaiters = () => {
    for (const check of [...drawWaiters]) check();
  };

  const makeEl = (tag) => {
    const listeners = new Map();
    const el = {
      tagName: tag.toUpperCase(),
      style: { cssText: '' },
      children: [],
      tabIndex: 0,
      value: '',
      width: 0,
      height: 0,
      parentNode: null,
      addEventListener(type, fn) {
        if (!listeners.has(type)) listeners.set(type, new Set());
        listeners.get(type).add(fn);
      },
      removeEventListener(type, fn) {
        listeners.get(type)?.delete(fn);
      },
      appendChild(child) {
        this.children.push(child);
        child.parentElement = this;
        child.parentNode = this;
        return child;
      },
      removeChild(child) {
        const idx = this.children.indexOf(child);
        if (idx >= 0) this.children.splice(idx, 1);
      },
      contains(node) {
        return node === this || this.children.includes(node);
      },
      focus() {},
      getBoundingClientRect() {
        return { left: 0, top: 0, width: box.cssWidth, height: box.cssHeight };
      },
      querySelector(sel) {
        if (sel === 'canvas') return canvasEl;
        if (sel === 'textarea') return textareaEl;
        return null;
      },
      getContext(type) {
        if (type !== '2d') return null;
        return {
          fillStyle: '#000',
          strokeStyle: '#000',
          font: '',
          textBaseline: 'top',
          globalAlpha: 1,
          lineWidth: 1,
          setTransform() {},
          fillRect(x, y, w, h) {
            if (x + w > drawBounds.maxRectX) drawBounds.maxRectX = x + w;
            if (y + h > drawBounds.maxRectY) drawBounds.maxRectY = y + h;
          },
          fillText(text, x, y) {
            drawBounds.texts.push(text);
            if (x > drawBounds.maxTextX) drawBounds.maxTextX = x;
            if (y > drawBounds.maxTextY) drawBounds.maxTextY = y;
            notifyDrawWaiters();
          },
          beginPath() {},
          moveTo() {},
          lineTo() {},
          stroke() {}
        };
      }
    };
    return el;
  };

  class FakeResizeObserver {
    constructor(cb) {
      resizeCallback = cb;
    }
    observe() {
      queueMicrotask(() => {
        resizeCallback?.([
          {
            contentRect: { width: box.cssWidth, height: box.cssHeight },
            devicePixelContentBoxSize: [
              {
                inlineSize: Math.round(box.cssWidth * dpr),
                blockSize: Math.round(box.cssHeight * dpr)
              }
            ]
          }
        ]);
      });
    }
    disconnect() {}
  }

  const document = {
    activeElement: null,
    createElement(tag) {
      const el = makeEl(tag);
      if (tag === 'canvas') canvasEl = el;
      if (tag === 'textarea') textareaEl = el;
      return el;
    }
  };
  const container = makeEl('div');
  container.ownerDocument = document;

  return {
    container,
    document,
    FakeResizeObserver,
    getCanvas: () => canvasEl,
    getDrawBounds: () => drawBounds,
    resetDrawBounds: () => {
      drawBounds = { maxTextX: 0, maxTextY: 0, maxRectX: 0, maxRectY: 0, texts: [] };
    },
    waitForDraw(predicate, timeoutMs = 2000) {
      if (predicate(drawBounds)) return Promise.resolve();
      return new Promise((resolve, reject) => {
        const timer = setTimeout(() => {
          drawWaiters.delete(check);
          reject(new Error(`Timed out after ${timeoutMs}ms waiting for Jim canvas draw`));
        }, timeoutMs);
        const check = () => {
          if (!predicate(drawBounds)) return;
          clearTimeout(timer);
          drawWaiters.delete(check);
          resolve();
        };
        drawWaiters.add(check);
      });
    },
    triggerResize(nextWidth, nextHeight) {
      box = { cssWidth: nextWidth, cssHeight: nextHeight };
      resizeCallback?.([
        {
          contentRect: { width: nextWidth, height: nextHeight },
          devicePixelContentBoxSize: [
            {
              inlineSize: Math.round(nextWidth * dpr),
              blockSize: Math.round(nextHeight * dpr)
            }
          ]
        }
      ]);
    }
  };
}

test('mountJimBrowser sizes its grid and canvas in CSS pixels at dpr=2 and updates on resize', async () => {
  const prevDoc = globalThis.document;
  const prevRO = globalThis.ResizeObserver;
  const prevDpr = globalThis.devicePixelRatio;
  const prevRaf = globalThis.requestAnimationFrame;
  const prevCaf = globalThis.cancelAnimationFrame;

  const dom = createFakeDom({ cssWidth: 605, cssHeight: 460, dpr: 2 });
  globalThis.document = dom.document;
  globalThis.ResizeObserver = dom.FakeResizeObserver;
  globalThis.devicePixelRatio = 2;
  globalThis.requestAnimationFrame = (cb) => setTimeout(() => cb(performance.now()), 0);
  globalThis.cancelAnimationFrame = (id) => clearTimeout(id);

  let handle;
  try {
    const { mountJimBrowser } = await import('../site/jim-web.js');
    handle = await mountJimBrowser(dom.container, {
      workingDirectory: '/workspace',
      initialFile: '/workspace/schema.graphql',
      files: {
        '/workspace/schema.graphql': { content: 'type Query { ok: Boolean }\n', readOnly: false }
      }
    });

    await dom.waitForDraw((bounds) => bounds.texts.join('').includes('Query'));

    const canvas = dom.getCanvas();
    assert.equal(canvas.width, 1210);
    assert.equal(canvas.height, 920);

    const initialBounds = dom.getDrawBounds();
    assert.ok(
      initialBounds.maxTextX <= 605 && initialBounds.maxTextY <= 460,
      `initial text draw (${initialBounds.maxTextX}, ${initialBounds.maxTextY}) overflowed 605x460 CSS frame`
    );
    const renderedText = initialBounds.texts.join('');
    assert.ok(
      renderedText.includes('type') && renderedText.includes('Query'),
      `expected initialFile schema.graphql content to be rendered, got: ${renderedText.slice(0, 120)}`
    );

    dom.resetDrawBounds();
    dom.triggerResize(750, 560);
    await dom.waitForDraw((bounds) => bounds.maxTextX > 605 && bounds.maxTextY > 460);

    assert.equal(canvas.width, 1500);
    assert.equal(canvas.height, 1120);
    const resizedBounds = dom.getDrawBounds();
    assert.ok(
      resizedBounds.maxTextX > 605 && resizedBounds.maxTextX <= 750,
      `resized text maxX (${resizedBounds.maxTextX}) should grow into 750px frame without overflowing`
    );
    assert.ok(
      resizedBounds.maxTextY > 460 && resizedBounds.maxTextY <= 560,
      `resized text maxY (${resizedBounds.maxTextY}) should grow into 560px frame without overflowing`
    );
  } finally {
    await handle?.stop();
    globalThis.document = prevDoc;
    globalThis.ResizeObserver = prevRO;
    globalThis.devicePixelRatio = prevDpr;
    globalThis.requestAnimationFrame = prevRaf;
    globalThis.cancelAnimationFrame = prevCaf;
  }
});
