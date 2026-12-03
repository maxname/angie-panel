import { render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'

import '@/i18n'

import { RouterError } from './router-fallbacks'

const reset = () => {}

describe('RouterError', () => {
  it('shows the message of a thrown Error', () => {
    render(<RouterError error={new Error('backend is down')} reset={reset} />)
    expect(screen.getByText('backend is down')).toBeInTheDocument()
  })

  // A loader can throw anything; the router passes it through untouched.
  // The cast keeps this compiling against router versions that still type
  // `error` as `Error`, which is exactly the assumption being tested.
  it('shows a thrown non-Error value instead of crashing', () => {
    const thrown = 'plain string failure' as unknown as Error
    render(<RouterError error={thrown} reset={reset} />)
    expect(screen.getByText('plain string failure')).toBeInTheDocument()
  })
})
