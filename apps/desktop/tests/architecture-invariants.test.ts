/**
 * Architectural invariant tests for the frontend half of v0.0.1.
 *
 * These tests fail fast if anyone widens scope past the plan's
 * boundaries:
 * - no `react-type-animation` import outside `GreetingTypewriter.tsx`
 * - no direct `@tauri-apps/api` calls outside `src/platform/tauri/`
 * - no router / state-management library was slipped in
 * - no remote `fetch` from UI components
 * - no `dangerouslySetInnerHTML`
 *
 * The directory scan is intentionally simple — we walk the source tree,
 * read each `.ts`/`.tsx` file, and grep for forbidden identifiers.
 * If the file layout changes, update the `ROOT` constant below.
 *
 * @vitest-environment node
 */

import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { describe, expect, it } from 'vitest';

const APP_ROOT = join(__dirname, '..', 'src');

function list_source_files(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir)) {
    if (entry === 'node_modules' || entry.startsWith('.')) continue;
    const full = join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) out.push(...list_source_files(full));
    else if (/\.(?:ts|tsx)$/.test(entry)) out.push(full);
  }
  return out;
}

const all_files = list_source_files(APP_ROOT);

function is_platform_tauri(rel: string): boolean {
  const parts = rel.split(sep);
  return parts.includes('platform') && parts.includes('tauri');
}

describe('frontend module boundaries', () => {
  it('scans at least the expected number of source files (catches an empty-tree regression)', () => {
    expect(all_files.length).toBeGreaterThan(5);
  });

  it.each(
    all_files
      .map((f) => ({ f, rel: relative(APP_ROOT, f) }))
      .filter(({ rel }) => !rel.endsWith('architecture-invariants.test.ts'))
      .filter(({ rel }) => !rel.endsWith('.d.ts'))
      .filter(({ f }) => /\.(ts|tsx)$/.test(f)),
  )('only platform/tauri may import @tauri-apps/api ($rel)', ({ f, rel }) => {
    const content = readFileSync(f, 'utf8');
    if (!is_platform_tauri(rel)) {
      expect(content).not.toMatch(/from\s+['"]@tauri-apps\/api/);
      expect(content).not.toMatch(/require\(['"]@tauri-apps\/api/);
    }
  });

  it.each(
    all_files
      .map((f) => ({ f, rel: relative(APP_ROOT, f) }))
      .filter(({ rel }) => !rel.endsWith('GreetingTypewriter.tsx')),
  )('only GreetingTypewriter.tsx may import react-type-animation ($rel)', ({ f }) => {
    const content = readFileSync(f, 'utf8');
    expect(content).not.toMatch(/from\s+['"]react-type-animation/);
  });

  it('forbidden state-management / routing libraries were not added', () => {
    const forbidden = [
      'zustand',
      'redux',
      'react-redux',
      'react-router',
      'react-router-dom',
      '@tanstack/react-query',
      'axios',
      'framer-motion',
      'three',
      '@react-three/fiber',
    ];
    for (const pkg of forbidden) {
      for (const f of all_files) {
        const content = readFileSync(f, 'utf8');
        expect(content, `${f} unexpectedly imports ${pkg}`).not.toMatch(
          new RegExp(`from\\s+['"]${pkg.replace(/[/]/g, '\\/')}`),
        );
      }
    }
  });

  it('UI components never call fetch (no network from v0.0.1 UI)', () => {
    const ui_roots = ['app', 'modules'];
    for (const root of ui_roots) {
      const dir = join(APP_ROOT, root);
      for (const f of list_source_files(dir)) {
        const rel = relative(APP_ROOT, f);
        if (rel.includes('/test') || rel.includes('/__tests__') || rel.endsWith('.test.ts') || rel.endsWith('.test.tsx')) {
          continue;
        }
        const content = readFileSync(f, 'utf8');
        expect(content, `${rel} should not call fetch`).not.toMatch(/\bfetch\s*\(/);
        expect(content, `${rel} should not call XMLHttpRequest`).not.toMatch(/\bXMLHttpRequest\b/);
      }
    }
  });

  it('no dangerouslySetInnerHTML is used (defence-in-depth)', () => {
    for (const f of all_files) {
      const rel = relative(APP_ROOT, f);
      const content = readFileSync(f, 'utf8');
      expect(content, `${rel} should not use dangerouslySetInnerHTML`).not.toMatch(
        /dangerouslySetInnerHTML\s*=/,
      );
    }
  });

  it('root CSS keeps transparent, full-size, no-focus rules', () => {
    const css_paths = [
      join(APP_ROOT, 'app', 'styles', 'global.css'),
    ].filter((p) => {
      try {
        return statSync(p).isFile();
      } catch {
        return false;
      }
    });
    expect(css_paths.length, 'expected at least one root styles file').toBeGreaterThan(0);

    const haystack = css_paths.map((p) => readFileSync(p, 'utf8')).join('\n');
    for (const required of ['overflow: hidden', 'background: transparent', 'user-select: none']) {
      expect(haystack, `root CSS missing \`${required}\``).toContain(required);
    }
  });
});
