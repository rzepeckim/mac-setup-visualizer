import { screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { http, HttpResponse } from 'msw'
import App from '../App'
import { server } from '../test/server'
import { renderApp, user } from '../test/utils'

const unauthenticated = http.get('/api/auth/me', () =>
  HttpResponse.json({ error: 'unauthorized' }, { status: 401 }),
)

describe('Login', () => {
  it('shows validation errors and does not call the API', async () => {
    let called = false
    server.use(
      unauthenticated,
      http.post('/api/auth/login', () => {
        called = true
        return HttpResponse.json({})
      }),
    )
    renderApp(<App />, '/login')

    await userEvent.click(await screen.findByRole('button', { name: 'Log in' }))

    expect(screen.getByText('Email is required')).toBeInTheDocument()
    expect(screen.getByText('Password is required')).toBeInTheDocument()
    expect(called).toBe(false)
  })

  it('logs in through the API and lands on the dashboard', async () => {
    let body: unknown
    server.use(
      unauthenticated,
      http.post('/api/auth/login', async ({ request }) => {
        body = await request.json()
        return HttpResponse.json({ token: 't', user })
      }),
      http.get('/api/stacks/mine', () => HttpResponse.json([])),
      http.get('/api/tokens', () => HttpResponse.json([])),
    )
    renderApp(<App />, '/login')

    await userEvent.type(await screen.findByLabelText('Email'), 'ada@example.com')
    await userEvent.type(screen.getByLabelText('Password'), 'secret123')
    await userEvent.click(screen.getByRole('button', { name: 'Log in' }))

    expect(await screen.findByRole('heading', { name: 'Dashboard' })).toBeInTheDocument()
    expect(body).toEqual({ email: 'ada@example.com', password: 'secret123' })
  })

  it('shows the server error on bad credentials', async () => {
    server.use(
      unauthenticated,
      http.post('/api/auth/login', () =>
        HttpResponse.json({ error: 'invalid credentials' }, { status: 401 }),
      ),
    )
    renderApp(<App />, '/login')

    await userEvent.type(await screen.findByLabelText('Email'), 'ada@example.com')
    await userEvent.type(screen.getByLabelText('Password'), 'wrong')
    await userEvent.click(screen.getByRole('button', { name: 'Log in' }))

    await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('invalid credentials'))
  })
})
