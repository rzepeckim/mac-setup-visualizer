import {
  siAnsible, siArc, siBun, siCurl, siDeno, siDiscord, siDocker, siFfmpeg, siFigma,
  siFirefox, siGit, siGithub, siGnubash, siGo, siGooglechrome, siHomebrew, siIterm2,
  siKubernetes, siMongodb, siMysql, siNeovim, siNextdotjs, siNodedotjs, siNotion, siNpm,
  siObsidian, siOllama, siOpenjdk, siPhp, siPostgresql, siPostman, siPython, siRaycast,
  siReact, siRedis, siRuby, siRust, siSpotify, siSqlite, siStarship, siTerraform, siTmux,
  siTypescript, siVim, siVite, siWarp, siZsh,
  type SimpleIcon,
} from 'simple-icons'

// Brew formula and app bundle names differ ("node", "Google Chrome"), so key by alias.
const ICONS: Record<string, SimpleIcon> = {
  ansible: siAnsible, arc: siArc, bun: siBun, curl: siCurl, deno: siDeno,
  discord: siDiscord, docker: siDocker, ffmpeg: siFfmpeg, figma: siFigma,
  firefox: siFirefox, git: siGit, github: siGithub, bash: siGnubash, go: siGo,
  golang: siGo, 'google chrome': siGooglechrome, homebrew: siHomebrew, iterm: siIterm2,
  iterm2: siIterm2, kubernetes: siKubernetes, kubectl: siKubernetes, mongodb: siMongodb,
  mysql: siMysql, neovim: siNeovim, nvim: siNeovim, next: siNextdotjs, node: siNodedotjs,
  nodejs: siNodedotjs, notion: siNotion, npm: siNpm, obsidian: siObsidian,
  ollama: siOllama, openjdk: siOpenjdk, php: siPhp, postgresql: siPostgresql,
  postgres: siPostgresql, postman: siPostman, python: siPython, raycast: siRaycast,
  react: siReact, redis: siRedis, ruby: siRuby, rust: siRust, rustup: siRust,
  spotify: siSpotify, sqlite: siSqlite, starship: siStarship, terraform: siTerraform,
  tmux: siTmux, typescript: siTypescript, vim: siVim, vite: siVite, warp: siWarp, zsh: siZsh,
}

const normalize = (name: string) =>
  name
    .toLowerCase()
    .replace(/\.app$/, '')
    .replace(/@[\d.]+$/, '')
    .replace(/\.js$/, '')
    .trim()

export function iconFor(name: string): SimpleIcon | null {
  return ICONS[normalize(name)] ?? null
}

export const monogram = (name: string) => (name.trim()[0] ?? '?').toUpperCase()
