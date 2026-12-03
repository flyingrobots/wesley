export function createDocument({ withJim = false } = {}) {
  const elements = new Map();
  const document = {
    createElement() {
      const listeners = new Map();
      const attributes = new Map();
      const children = [];
      let content = '';
      return {
        ownerDocument: document,
        dataset: {},
        children,
        value: '',
        get textContent() {
          return content + children.map((child) => child.textContent).join('');
        },
        set textContent(value) {
          content = value;
          children.length = 0;
        },
        appendChild(child) {
          children.push(child);
        },
        replaceChildren() {
          this.textContent = '';
        },
        addEventListener(event, listener) {
          listeners.set(event, listener);
        },
        setAttribute(name, value) {
          attributes.set(name, value);
        },
        getAttribute(name) {
          return attributes.get(name);
        },
        focus() {
          document.activeElement = this;
        },
        dispatch(event, details = {}) {
          return listeners.get(event)?.({ preventDefault() {}, ...details });
        }
      };
    },
    getElementById(id) {
      if (id === 'pg-jim-host' && !withJim) return null;
      if (!elements.has(id)) elements.set(id, document.createElement());
      return elements.get(id);
    },
    querySelectorAll() {
      return [];
    }
  };
  return document;
}
