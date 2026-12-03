import type { ErrorComponentProps } from '@tanstack/react-router'
import { Loader2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'

export function RouterPending() {
  return (
    <div className="flex min-h-svh items-center justify-center">
      <Loader2 className="size-6 animate-spin text-muted-foreground" aria-hidden="true" />
    </div>
  )
}

// Anything can be thrown from a loader or a render, so the router hands over
// whatever it caught: newer @tanstack/react-router types `error` as `unknown`.
export function RouterError({ error }: ErrorComponentProps) {
  const { t } = useTranslation()
  const message = error instanceof Error ? error.message : String(error)

  return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-2 p-6 text-center">
      <p className="text-sm font-medium">{t('common.error')}</p>
      <p className="text-sm text-muted-foreground">{message}</p>
    </div>
  )
}
