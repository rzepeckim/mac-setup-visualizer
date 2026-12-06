import { screen } from '@testing-library/react'
import { http, HttpResponse } from 'msw'
import { Route, Routes } from 'react-router-dom'
import ProtectedRoute from './ProtectedRoute'
import { server } from '../test/server'
import { renderApp, user } from '../test/utils'

const tree = (
  <Routes>
    <Route path="/login" element={<p>login page</p>} />
    <Route element={<ProtectedRoute />}>
      <Route path="/dashboard" element={<p>secret</p>} />
    </Route>
  </Routes>
)

describe('ProtectedRoute', () => {
  it('redirects an unauthenticated visitor to /login', async () => {
    server.use(
      http.get('/api/auth/me', () => HttpResponse.json({ error: 'unauthorized' }, { status: 401 })),
    )
    renderApp(tree, '/dashboard')

    expect(await screen.findByText('login page')).toBeInTheDocument()
    expect(screen.queryByText('secret')).not.toBeInTheDocument()
  })

  it('renders the child route for an authenticated user', async () => {
    server.use(http.get('/api/auth/me', () => HttpResponse.json(user)))
    renderApp(tree, '/dashboard')

    expect(await screen.findByText('secret')).toBeInTheDocument()
  })
})
