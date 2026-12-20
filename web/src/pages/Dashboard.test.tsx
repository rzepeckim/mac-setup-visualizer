import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { http, HttpResponse } from 'msw'
import { server } from '../test/server'
import { renderApp } from '../test/utils'
import Dashboard from './Dashboard'

const stack = (slug: string, nickname: string) => ({
  slug,
  nickname,
  os_version: '15.2',
  chip: 'Apple M3',
  cpu_model: null,
  ram_gb: 16,
  hardware_info: {},
  created_at: '2026-01-01T00:00:00Z',
})

describe('Dashboard', () => {
  it('renders the stack list with links', async () => {
    server.use(
      http.get('/api/auth/me', () => HttpResponse.json({ id: 'u', username: 'a', email: 'a@b.c' })),
      http.get('/api/stacks/mine', () =>
        HttpResponse.json([stack('mbp-1a2b', 'work-mbp'), stack('air-3c4d', 'home-air')]),
      ),
      http.get('/api/tokens', () => HttpResponse.json([])),
    )
    renderApp(<Dashboard />)

    const link = await screen.findByRole('link', { name: 'work-mbp' })
    expect(link).toHaveAttribute('href', '/stack/mbp-1a2b')
    expect(screen.getByRole('link', { name: 'home-air' })).toBeInTheDocument()
  })

  it('shows the sync command after generating a token', async () => {
    server.use(
      http.get('/api/auth/me', () => HttpResponse.json({ id: 'u', username: 'a', email: 'a@b.c' })),
      http.get('/api/stacks/mine', () => HttpResponse.json([])),
      http.get('/api/tokens', () => HttpResponse.json([])),
      http.post('/api/tokens', () =>
        HttpResponse.json(
          { id: 't1', name: 'my-mac', token: 'msv_abc123', created_at: '2026-01-01T00:00:00Z' },
          { status: 201 },
        ),
      ),
    )
    renderApp(<Dashboard />)

    await userEvent.click(await screen.findByRole('button', { name: 'Generate token' }))

    expect(await screen.findByText(/msv sync --token msv_abc123/)).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Copy' })).toBeInTheDocument()
  })
})
