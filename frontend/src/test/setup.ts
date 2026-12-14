import '@testing-library/jest-dom/vitest'
import { cleanup } from '@testing-library/react'
import { afterEach } from 'vitest'

// jsdom lacks ResizeObserver, which some Radix primitives (Switch, Select)
// mount on render. Provide a no-op polyfill so components can render in tests.
if (!('ResizeObserver' in globalThis)) {
  class ResizeObserverStub {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  globalThis.ResizeObserver =
    ResizeObserverStub as unknown as typeof ResizeObserver
}

// Radix Select uses the Pointer Capture API and scrollIntoView when opening its
// listbox. jsdom implements Pointer Capture since 31.1.0 but still lacks
// scrollIntoView, so check and stub each API on its own: a single guard on
// hasPointerCapture silently skipped the scrollIntoView stub once jsdom gained
// Pointer Capture, and every Select in the tests stopped opening.
const proto = globalThis.HTMLElement?.prototype
if (proto) {
  if (!proto.hasPointerCapture) {
    proto.hasPointerCapture = () => false
    proto.setPointerCapture = () => {}
    proto.releasePointerCapture = () => {}
  }
  if (!proto.scrollIntoView) {
    proto.scrollIntoView = () => {}
  }
}

// jsdom has no matchMedia. ThemeProvider reads it to follow the OS, and
// useIsMobile — which SidebarProvider mounts — calls it on every render, so any
// component tree containing a Sidebar throws without this. Reports "not
// matching": tests then see the desktop layout, which is what their queries
// assume.
if (!globalThis.matchMedia) {
  globalThis.matchMedia = ((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addEventListener: () => {},
    removeEventListener: () => {},
    addListener: () => {},
    removeListener: () => {},
    dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia
}

afterEach(() => {
  cleanup()
})
