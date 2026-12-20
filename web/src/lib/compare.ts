import type { Item, StackDetail } from './api'

export const allItems = (stack: StackDetail): Item[] => Object.values(stack.items).flat()

export function commonItems(a: StackDetail, b: StackDetail): Item[] {
  const names = new Set(allItems(b).map((i) => i.name.toLowerCase()))
  return allItems(a).filter((i) => names.has(i.name.toLowerCase()))
}
