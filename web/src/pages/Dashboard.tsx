import { useState, type FormEvent } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link } from 'react-router-dom'
import CodeBlock from '../components/CodeBlock'
import StackList from '../components/StackList'
import { buttonClass, inputClass } from '../components/AuthForm'
import { api, type CreatedToken } from '../lib/api'

export default function Dashboard() {
  const qc = useQueryClient()
  const [tokenName, setTokenName] = useState('my-mac')
  const [created, setCreated] = useState<CreatedToken | null>(null)

  const stacks = useQuery({ queryKey: ['stacks'], queryFn: api.myStacks })
  const tokens = useQuery({ queryKey: ['tokens'], queryFn: api.tokens })

  const deleteStack = useMutation({
    mutationFn: api.deleteStack,
    onSuccess: () => qc.invalidateQueries({ queryKey: ['stacks'] }),
  })
  const createToken = useMutation({
    mutationFn: api.createToken,
    onSuccess: (t) => {
      setCreated(t)
      qc.invalidateQueries({ queryKey: ['tokens'] })
    },
  })
  const deleteToken = useMutation({
    mutationFn: api.deleteToken,
    onSuccess: () => qc.invalidateQueries({ queryKey: ['tokens'] }),
  })

  const onCreate = (e: FormEvent) => {
    e.preventDefault()
    if (tokenName.trim()) createToken.mutate(tokenName.trim())
  }

  const command = created
    ? `msv sync --token ${created.token} --api-url ${window.location.origin} --site-url ${window.location.origin}`
    : ''

  return (
    <main className="mx-auto max-w-3xl space-y-10 px-4 py-10">
      <div className="flex items-baseline justify-between">
        <h1 className="text-2xl font-semibold">Dashboard</h1>
        <Link to="/battle" className="text-sm underline">Stack battle</Link>
      </div>

      <section className="space-y-3">
        <h2 className="text-lg font-medium">Your stacks</h2>
        {stacks.isPending && <p className="text-sm text-neutral-500">Loading…</p>}
        {stacks.isError && <p role="alert" className="text-sm text-red-600">Could not load stacks</p>}
        {stacks.data && (
          <StackList stacks={stacks.data} onDelete={(slug) => deleteStack.mutate(slug)} />
        )}
      </section>

      <section className="space-y-3">
        <h2 className="text-lg font-medium">Sync a Mac</h2>
        <form onSubmit={onCreate} className="flex gap-2">
          <input
            aria-label="Token name"
            className={inputClass}
            value={tokenName}
            onChange={(e) => setTokenName(e.target.value)}
          />
          <button type="submit" disabled={createToken.isPending} className={`${buttonClass} whitespace-nowrap`}>
            Generate token
          </button>
        </form>
        {createToken.isError && (
          <p role="alert" className="text-sm text-red-600">{createToken.error.message}</p>
        )}
        {created && (
          <div className="space-y-2">
            <p className="text-sm text-neutral-600">
              Copy this now, the token is shown only once.
            </p>
            <CodeBlock code={command} />
          </div>
        )}
        {tokens.data && tokens.data.length > 0 && (
          <ul className="divide-y divide-neutral-200 rounded-md border border-neutral-200">
            {tokens.data.map((t) => (
              <li key={t.id} className="flex items-center justify-between p-3 text-sm">
                <span>
                  {t.name}
                  <span className="ml-2 text-xs text-neutral-500">
                    {t.last_used_at ? `last used ${new Date(t.last_used_at).toLocaleDateString()}` : 'never used'}
                  </span>
                </span>
                <button
                  type="button"
                  onClick={() => deleteToken.mutate(t.id)}
                  aria-label={`Revoke ${t.name}`}
                  className="text-red-600 hover:underline"
                >
                  Revoke
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  )
}
