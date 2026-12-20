import { screen, within } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import { Route, Routes } from 'react-router-dom'
import { server } from '../test/server'
import { renderApp, detail } from '../test/utils'
import StackPage from './StackPage'

const page = () => (
  <Routes>
    <Route path="/stack/:slug" element={<StackPage />} />
  </Routes>
)

describe('StackPage', () => {
  it('groups items by category', async () => {
    server.use(
      http.get('/api/auth/me', () => new HttpResponse(null, { status: 401 })),
      http.get('/api/stacks/dev-1234', () =>
        HttpResponse.json(detail('dev-1234', { language: ['rust', 'go'], gui_app: ['Figma.app'] })),
      ),
    )
    renderApp(page(), '/stack/dev-1234')

    const languages = await screen.findByRole('region', { name: 'Languages' })
    expect(within(languages).getByText('rust')).toBeInTheDocument()
    expect(within(languages).getByText('go')).toBeInTheDocument()
    expect(within(screen.getByRole('region', { name: 'Apps' })).getByText('Figma.app')).toBeInTheDocument()
    expect(screen.queryByRole('region', { name: 'CLI tools' })).not.toBeInTheDocument()
  })

  it('shows an error for an unknown slug', async () => {
    server.use(
      http.get('/api/auth/me', () => new HttpResponse(null, { status: 401 })),
      http.get('/api/stacks/nope-0000', () => HttpResponse.json({ error: 'stack not found' }, { status: 404 })),
    )
    renderApp(page(), '/stack/nope-0000')
    expect(await screen.findByRole('alert')).toHaveTextContent('Stack not found')
  })
})
