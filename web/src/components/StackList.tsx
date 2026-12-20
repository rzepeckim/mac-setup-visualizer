import { Link } from 'react-router-dom'
import type { StackSummary } from '../lib/api'

export default function StackList({
  stacks,
  onDelete,
}: {
  stacks: StackSummary[]
  onDelete: (slug: string) => void
}) {
  if (stacks.length === 0) {
    return <p className="text-sm text-neutral-500">No stacks yet. Run the sync command below.</p>
  }

  return (
    <ul className="divide-y divide-neutral-200 rounded-md border border-neutral-200">
      {stacks.map((s) => (
        <li key={s.slug} className="flex items-center justify-between gap-4 p-3">
          <div>
            <Link to={`/stack/${s.slug}`} className="font-medium underline">
              {s.nickname}
            </Link>
            <p className="text-xs text-neutral-500">
              {[s.chip, s.ram_gb ? `${s.ram_gb} GB` : null, s.os_version].filter(Boolean).join(' · ')}
            </p>
          </div>
          <button
            type="button"
            onClick={() => onDelete(s.slug)}
            aria-label={`Delete ${s.nickname}`}
            className="text-sm text-red-600 hover:underline"
          >
            Delete
          </button>
        </li>
      ))}
    </ul>
  )
}
