import { iconFor, monogram } from './icons'

describe('iconFor', () => {
  it('maps brew and app names to icons', () => {
    expect(iconFor('node')?.title).toBe('Node.js')
    expect(iconFor('Google Chrome.app')?.title).toBe('Google Chrome')
    expect(iconFor('python@3.12')?.title).toBe('Python')
  })

  it('returns null for unknown names so a monogram is used', () => {
    expect(iconFor('some-obscure-tool')).toBeNull()
    expect(monogram('some-obscure-tool')).toBe('S')
  })
})
