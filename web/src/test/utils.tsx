import type { ReactElement } from 'react'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { render } from '@testing-library/react'
import { MemoryRouter } from 'react-router-dom'
import { AuthProvider } from '../context/AuthContext'

export function renderApp(ui: ReactElement, route = '/') {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={[route]}>
        <AuthProvider>{ui}</AuthProvider>
      </MemoryRouter>
    </QueryClientProvider>,
  )
}

export const user = { id: 'u1', username: 'ada', email: 'ada@example.com' }

export const detail = (slug: string, items: Record<string, string[]>) => ({
  slug,
  nickname: slug.split('-')[0],
  os_version: '15.2',
  chip: 'arm64',
  cpu_model: null,
  ram_gb: 16,
  hardware_info: {},
  created_at: '2026-01-01T00:00:00Z',
  items: Object.fromEntries(
    Object.entries(items).map(([cat, names]) => [
      cat,
      names.map((name) => ({ name, category: cat, source: 'brew', version: '1.0', install_path: null })),
    ]),
  ),
})
