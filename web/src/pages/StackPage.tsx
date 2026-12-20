import { useQuery } from '@tanstack/react-query'
import { Link, useParams } from 'react-router-dom'
import ItemPill from '../components/ItemPill'
import { api, type Category } from '../lib/api'

export const CATEGORY_TITLES: Record<Category, string> = {
  gui_app: 'Apps',
  cli_tool: 'CLI tools',
  framework: 'Frameworks',
  language: 'Languages',
}

export default function StackPage() {
  const { slug = '' } = useParams()
  const { data, isPending, isError } = useQuery({
    queryKey: ['stack', slug],
    queryFn: () => api.stack(slug),
  })

  if (isPending) return <p className="p-10 text-neutral-600">Loading…</p>
  if (isError) return <p role="alert" className="p-10 text-red-700">Stack not found</p>

  const hardware = [data.chip, data.ram_gb ? `${data.ram_gb} GB` : null, data.os_version && `macOS ${data.os_version}`]
    .filter(Boolean)
    .join(' · ')

  return (
    <main className="min-h-screen bg-gradient-to-br from-amber-50 via-orange-50 to-rose-100 px-6 py-12">
      <div className="mx-auto max-w-5xl space-y-10">
        <header>
          <h1 className="text-4xl font-semibold tracking-tight">{data.nickname}’s starter pack</h1>
          <p className="mt-1 text-neutral-600">{hardware}</p>
          <Link to="/battle" className="mt-3 inline-block text-sm underline">Battle this stack</Link>
        </header>
        {(Object.keys(CATEGORY_TITLES) as Category[]).map((cat) => {
          const items = data.items[cat] ?? []
          if (items.length === 0) return null
          return (
            <section key={cat} aria-label={CATEGORY_TITLES[cat]}>
              <h2 className="mb-3 text-sm font-medium uppercase tracking-wide text-neutral-500">
                {CATEGORY_TITLES[cat]} ({items.length})
              </h2>
              <ul className="flex flex-wrap gap-2" style={{ perspective: 1000 }}>
                {items.map((item, i) => (
                  <ItemPill key={`${item.source}-${item.name}`} item={item} index={i} />
                ))}
              </ul>
            </section>
          )
        })}
      </div>
    </main>
  )
}
