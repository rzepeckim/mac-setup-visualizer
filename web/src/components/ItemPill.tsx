import { motion } from 'framer-motion'
import { iconFor, monogram } from '../lib/icons'
import type { Item } from '../lib/api'

export default function ItemPill({ item, index = 0 }: { item: Item; index?: number }) {
  const icon = iconFor(item.name)
  return (
    <motion.li
      className="group relative"
      initial={{ opacity: 0, scale: 0.2, z: -900 }}
      animate={{ opacity: 1, scale: 1, z: 0 }}
      transition={{ delay: Math.min(index * 0.025, 1.2), type: 'spring', stiffness: 90, damping: 14 }}
      whileHover={{ y: -4 }}
    >
      <span className="flex items-center gap-2 rounded-full border border-neutral-800/30 bg-white/70 px-3 py-1.5 text-sm shadow-sm backdrop-blur">
        {icon ? (
          <svg viewBox="0 0 24 24" className="h-4 w-4" fill={`#${icon.hex}`} aria-hidden>
            <path d={icon.path} />
          </svg>
        ) : (
          <span className="grid h-4 w-4 place-items-center rounded bg-neutral-800 text-[10px] text-white" aria-hidden>
            {monogram(item.name)}
          </span>
        )}
        {item.name}
      </span>
      <span
        role="tooltip"
        className="pointer-events-none absolute left-1/2 top-full z-10 mt-1 hidden -translate-x-1/2 whitespace-nowrap rounded bg-neutral-900 px-2 py-1 text-xs text-white group-hover:block"
      >
        {item.version ?? 'unknown version'} · {item.install_path ?? item.source}
      </span>
    </motion.li>
  )
}
