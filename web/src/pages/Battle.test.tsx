import { screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { http, HttpResponse } from 'msw'
import { server } from '../test/server'
import { renderApp, detail } from '../test/utils'
import Battle from './Battle'

describe('Battle', () => {
  it('shows the winner and the shared items', async () => {
    server.use(
      http.get('/api/auth/me', () => HttpResponse.json({ id: 'u', username: 'a', email: 'a@b.c' })),
      http.get('/api/stacks/mine', () => HttpResponse.json([])),
      http.post('/api/battles', () =>
        HttpResponse.json(
          {
            id: 'b1',
            challenger: 'ada-1111',
            opponent: 'bob-2222',
            winner: 'ada-1111',
            score: { challenger: 3, opponent: 1, rounds: [] },
          },
          { status: 201 },
        ),
      ),
      http.get('/api/stacks/ada-1111', () =>
        HttpResponse.json(detail('ada-1111', { language: ['rust', 'go'], cli_tool: ['fd'] })),
      ),
      http.get('/api/stacks/bob-2222', () => HttpResponse.json(detail('bob-2222', { language: ['rust'] }))),
    )
    renderApp(<Battle />)

    await userEvent.type(screen.getByLabelText('Challenger slug'), 'ada-1111')
    await userEvent.type(screen.getByLabelText('Opponent slug'), 'bob-2222')
    await userEvent.click(screen.getByRole('button', { name: 'Fight' }))

    expect(await screen.findByText('Winner: ada-1111')).toBeInTheDocument()
    const shared = screen.getByRole('region', { name: 'Shared items' })
    expect(within(shared).getByText('rust')).toBeInTheDocument()
    expect(within(shared).queryByText('go')).not.toBeInTheDocument()
  })
})
