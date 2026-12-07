import { useState } from 'react'

export default function CodeBlock({ code }: { code: string }) {
  const [copied, setCopied] = useState(false)

  const copy = async () => {
    await navigator.clipboard.writeText(code)
    setCopied(true)
    setTimeout(() => setCopied(false), 1500)
  }

  return (
    <div className="flex items-start gap-2 rounded-md bg-neutral-900 p-3 text-neutral-100">
      <pre className="flex-1 overflow-x-auto text-sm">
        <code>{code}</code>
      </pre>
      <button
        type="button"
        onClick={copy}
        className="rounded bg-neutral-700 px-2 py-1 text-xs hover:bg-neutral-600"
      >
        {copied ? 'Copied' : 'Copy'}
      </button>
    </div>
  )
}
