#!/usr/bin/env node
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, extname, join, relative, resolve } from 'node:path';
import GithubSlugger from 'github-slugger';
import { FAILSAFE_SCHEMA, load, YAMLException } from 'js-yaml';
import MarkdownIt from 'markdown-it';
import { parseFragment } from 'parse5';

const root = resolve('.');
const markdown = new MarkdownIt({ html: true });
const documents = new Map();
const ignoreDirs = new Set(['.git', 'node_modules', '.wesley', 'out', 'target']);

function textContent(node) {
  return node.nodeName === '#text' ? node.value : (node.childNodes ?? []).map(textContent).join('');
}

// Wesley's YAML metadata starts immediately after the opening delimiter.
// A blank line after the delimiter keeps it as a Markdown thematic break.
function markdownBody(source) {
  const normalized = source.replace(/\r\n?/g, '\n');
  const block = /^\uFEFF?---[ \t]*\n([\s\S]*?)\n---[ \t]*(?:\n|$)/.exec(normalized);
  if (!block || /^[ \t]*\n/.test(block[1])) return source;
  try {
    const metadata = load(block[1], { schema: FAILSAFE_SCHEMA });
    if (metadata && typeof metadata === 'object' && !Array.isArray(metadata)) {
      return normalized.slice(block[0].length);
    }
  } catch (error) {
    if (!(error instanceof YAMLException)) throw error;
  }
  return source;
}

function readDocument(file) {
  const links = [];
  const anchors = new Set(['top']);
  const slugger = new GithubSlugger();

  function visit(node) {
    if (/^h[1-6]$/.test(node.tagName)) anchors.add(slugger.slug(textContent(node).trim()));
    for (const { name, value } of node.attrs ?? []) {
      if (name === 'id' || (node.tagName === 'a' && name === 'name')) anchors.add(value);
      if (node.tagName === 'a' && name === 'href') links.push(value);
    }
    for (const child of node.childNodes ?? []) visit(child);
  }

  visit(parseFragment(markdown.render(markdownBody(readFileSync(file, 'utf8')))));
  return { links, anchors };
}

function walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!ignoreDirs.has(entry.name) && path !== join(root, 'test', 'vendor')) walk(path);
    } else if (entry.isFile() && extname(entry.name).toLowerCase() === '.md') {
      documents.set(path, readDocument(path));
    }
  }
}

function validDestination(file, href) {
  // Remote URLs and other URI schemes are outside this offline repository check.
  if (/^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(href)) return true;
  const hash = href.indexOf('#');
  const path = (hash < 0 ? href : href.slice(0, hash)).split('?')[0];
  let target;
  let fragment;
  try {
    const decodedPath = decodeURIComponent(path);
    if (decodedPath.startsWith('/')) {
      target = join(root, decodedPath);
    } else {
      target = decodedPath ? resolve(dirname(file), decodedPath) : file;
    }
    fragment = hash < 0 ? '' : decodeURIComponent(href.slice(hash + 1));
  } catch (error) {
    if (error instanceof URIError) return false;
    throw error;
  }

  const stat = statSync(target, { throwIfNoEntry: false });
  if (!stat || (!stat.isFile() && !stat.isDirectory())) return false;
  if (!fragment) return true;

  // GitHub displays a directory's README. Only Markdown we maintain supplies a
  // heading index; links to source files and other assets retain path checks.
  const document = documents.get(stat.isDirectory() ? join(target, 'README.md') : target);
  return !document || document.anchors.has(fragment);
}

walk(root);
const issues = [];
for (const [file, { links }] of documents) {
  for (const link of links) {
    if (!validDestination(file, link)) issues.push(`${relative(root, file)}: ${link}`);
  }
}
if (issues.length) {
  console.error('Broken doc links found:');
  for (const issue of issues) console.error(`- ${issue}`);
  process.exitCode = 1;
} else {
  console.log('✅ No broken relative links found in markdown docs');
}
