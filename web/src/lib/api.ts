export interface User {
  id: string
  username: string
  email: string
}

export interface StackSummary {
  slug: string
  nickname: string
  os_version: string | null
  chip: string | null
  cpu_model: string | null
  ram_gb: number | null
  created_at: string
}

export type Category = 'gui_app' | 'cli_tool' | 'framework' | 'language'

export interface Item {
  name: string
  category: Category
  source: string
  version: string | null
  install_path: string | null
}

export interface StackDetail extends StackSummary {
  items: Partial<Record<Category, Item[]>>
}

export interface BattleResult {
  id: string
  challenger: string
  opponent: string
  winner: string | null
  score: {
    challenger: number
    opponent: number
    rounds: { metric: string; challenger: number; opponent: number }[]
  }
}

export interface TokenItem {
  id: string
  name: string
  created_at: string
  last_used_at: string | null
}

export interface CreatedToken {
  id: string
  name: string
  token: string
  created_at: string
}

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message)
  }
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const res = await fetch(`/api${path}`, {
    ...init,
    credentials: 'same-origin',
    headers: init.body ? { 'Content-Type': 'application/json' } : undefined,
  })
  if (!res.ok) {
    const text = await res.text()
    let message = text || res.statusText
    try {
      const body = JSON.parse(text)
      message = body.error ?? body.message ?? message
    } catch {
      // plain-text error body
    }
    throw new ApiError(res.status, message)
  }
  if (res.status === 204) return undefined as T
  return res.json()
}

const json = (body: unknown) => ({ body: JSON.stringify(body) })

export const api = {
  register: (data: { username: string; email: string; password: string }) =>
    request<User>('/auth/register', { method: 'POST', ...json(data) }),
  login: (data: { email: string; password: string }) =>
    request<{ token: string; user: User }>('/auth/login', {
      method: 'POST',
      ...json(data),
    }),
  me: () => request<User>('/auth/me'),
  myStacks: () => request<StackSummary[]>('/stacks/mine'),
  deleteStack: (slug: string) =>
    request<void>(`/stacks/${encodeURIComponent(slug)}`, { method: 'DELETE' }),
  stack: (slug: string) => request<StackDetail>(`/stacks/${encodeURIComponent(slug)}`),
  battle: (challenger: string, opponent: string) =>
    request<BattleResult>('/battles', { method: 'POST', ...json({ challenger, opponent }) }),
  tokens: () => request<TokenItem[]>('/tokens'),
  createToken: (name: string) =>
    request<CreatedToken>('/tokens', { method: 'POST', ...json({ name }) }),
  deleteToken: (id: string) =>
    request<void>(`/tokens/${id}`, { method: 'DELETE' }),
}
