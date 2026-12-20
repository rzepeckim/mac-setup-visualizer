import { useState, type FormEvent } from 'react'
import { useMutation, useQuery } from '@tanstack/react-query'
import { animate, motion, useMotionValue, useTransform } from 'framer-motion'
import { useEffect } from 'react'
import { inputClass, buttonClass } from '../components/AuthForm'
import ItemPill from '../components/ItemPill'
import { api, type BattleResult, type StackDetail } from '../lib/api'
import { allItems, commonItems } from '../lib/compare'

function Counter({ to }: { to: number }) {
  const value = useMotionValue(0)
  const rounded = useTransform(value, (v) => Math.round(v))
  useEffect(() => {
    const controls = animate(value, to, { duration: 1 })
    return () => controls.stop()
  }, [to, value])
  return <motion.span>{rounded}</motion.span>
}

function Side({ stack, score, won, from }: { stack: StackDetail; score: number; won: boolean; from: number }) {
  return (
    <motion.section
      initial={{ x: from, opacity: 0 }}
      animate={{ x: 0, opacity: 1 }}
      className={`flex-1 rounded-xl border p-6 ${won ? 'border-amber-500 bg-amber-50' : 'border-neutral-300'}`}
    >
      <h2 className="text-xl font-semibold">{stack.nickname}</h2>
      <p className="text-sm text-neutral-600">{stack.chip} · {stack.ram_gb} GB</p>
      <p className="mt-4 text-5xl font-bold" aria-label={`${stack.nickname} score`}>
        <Counter to={score} />
      </p>
      <p className="text-sm text-neutral-600">{allItems(stack).length} items</p>
    </motion.section>
  )
}

function Result({ result }: { result: BattleResult }) {
  const a = useQuery({ queryKey: ['stack', result.challenger], queryFn: () => api.stack(result.challenger) })
  const b = useQuery({ queryKey: ['stack', result.opponent], queryFn: () => api.stack(result.opponent) })
  if (!a.data || !b.data) return <p>Loading…</p>
  const common = commonItems(a.data, b.data)

  return (
    <div className="space-y-8">
      <div className="flex flex-col items-stretch gap-4 md:flex-row md:items-center">
        <Side stack={a.data} score={result.score.challenger} won={result.winner === result.challenger} from={-120} />
        <motion.div
          initial={{ scale: 3, opacity: 0 }}
          animate={{ scale: 1, opacity: 1 }}
          transition={{ type: 'spring', delay: 0.3 }}
          className="text-center text-3xl font-black"
        >
          VS
        </motion.div>
        <Side stack={b.data} score={result.score.opponent} won={result.winner === result.opponent} from={120} />
      </div>
      <p className="text-center font-medium">
        {result.winner ? `Winner: ${result.winner}` : 'Draw'}
      </p>
      <section aria-label="Shared items">
        <h3 className="mb-3 text-center text-sm uppercase tracking-wide text-neutral-500">
          Shared ({common.length})
        </h3>
        <ul className="flex flex-wrap justify-center gap-2" style={{ perspective: 1000 }}>
          {common.map((item, i) => (
            <ItemPill key={item.name} item={item} index={i} />
          ))}
        </ul>
      </section>
    </div>
  )
}

export default function Battle() {
  const [challenger, setChallenger] = useState('')
  const [opponent, setOpponent] = useState('')
  const mine = useQuery({ queryKey: ['stacks'], queryFn: api.myStacks })
  const battle = useMutation({ mutationFn: () => api.battle(challenger.trim(), opponent.trim()) })

  const onSubmit = (e: FormEvent) => {
    e.preventDefault()
    if (challenger.trim() && opponent.trim()) battle.mutate()
  }

  return (
    <main className="mx-auto max-w-4xl space-y-8 px-4 py-10">
      <h1 className="text-2xl font-semibold">Stack battle</h1>
      <form onSubmit={onSubmit} className="flex flex-col gap-3 md:flex-row">
        <datalist id="my-stacks">
          {mine.data?.map((s) => <option key={s.slug} value={s.slug} />)}
        </datalist>
        <input list="my-stacks" aria-label="Challenger slug" placeholder="challenger-1234"
          value={challenger} onChange={(e) => setChallenger(e.target.value)} className={inputClass} />
        <input list="my-stacks" aria-label="Opponent slug" placeholder="opponent-5678"
          value={opponent} onChange={(e) => setOpponent(e.target.value)} className={inputClass} />
        <button type="submit" className={buttonClass} disabled={battle.isPending}>Fight</button>
      </form>
      {battle.isError && <p role="alert" className="text-red-600">{battle.error.message}</p>}
      {battle.data && <Result result={battle.data} />}
    </main>
  )
}
