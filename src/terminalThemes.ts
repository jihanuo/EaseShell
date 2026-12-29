import type { ITheme } from '@xterm/xterm'

// Two rows in ANSI order (0–7, 8–15). See docs/PALETTES.md for palette references.
function scheme(
  id: string,
  name: string,
  background: string,
  foreground: string,
  cursor: string,
  selection: string,
  normal: string,
  bright: string,
  dark = true,
) {
  const [black, red, green, yellow, blue, magenta, cyan, white] = normal.split(' ').map((c) => '#' + c)
  const [
    brightBlack,
    brightRed,
    brightGreen,
    brightYellow,
    brightBlue,
    brightMagenta,
    brightCyan,
    brightWhite,
  ] = bright.split(' ').map((c) => '#' + c)
  const colors = {
    background: '#' + background,
    foreground: '#' + foreground,
    cursor: '#' + cursor,
    cursorAccent: '#' + background,
    selectionBackground: '#' + selection,
    selectionInactiveBackground: '#' + selection + 'bb',
    selectionForeground: dark ? '#ffffff' : '#111820',
    black,
    red,
    green,
    yellow,
    blue,
    magenta,
    cyan,
    white,
    brightBlack,
    brightRed,
    brightGreen,
    brightYellow,
    brightBlue,
    brightMagenta,
    brightCyan,
    brightWhite,
    scrollbarSliderBackground: '#' + foreground + '24',
    scrollbarSliderHoverBackground: '#' + foreground + '44',
    scrollbarSliderActiveBackground: '#' + foreground + '66',
  } satisfies ITheme
  return { id, name, dark, colors }
}
const easeDark = scheme(
  'ease-dark',
  'Ease Dark',
  '17191d',
  'dce0e7',
  'aec7ff',
  '384966',
  '23262c f38489 80cda3 e6bf7b 88b4f8 c9a2ed 79cdd5 c5cbd6',
  '7f899a ff9b9e 9de0b5 f3d495 a6caff ddbbfa 9ee0e4 f3f5fa',
)
const easeLight = scheme(
  'ease-light',
  'Ease Light',
  'ffffff',
  '202124',
  '1b1b1b',
  'dce6ef',
  '222222 b3272e 087346 916407 205bb3 8c389d 00747c 62666b',
  '70757a cb342b 158251 9a6200 115ac7 973baf 007d83 393939',
  false,
)

export const terminalThemes = [
  easeDark,
  scheme(
    'tokyo-night',
    'Tokyo Night',
    '1a1b26',
    'c0caf5',
    'c0caf5',
    '33467c',
    '15161e f7768e 9ece6a e0af68 7aa2f7 bb9af7 7dcfff a9b1d6',
    '565f89 ff899d b9f27c ffcb6b 8db0ff c7a9ff a4daff c0caf5',
  ),
  scheme(
    'one-dark',
    'One Dark',
    '282c34',
    'abb2bf',
    '61afef',
    '3e4b61',
    '1e2127 e06c75 98c379 e5c07b 61afef c678dd 56b6c2 abb2bf',
    '737b8c ff8991 b2df94 f0d399 83c7ff dca2ec 81d2dc f0f1f4',
  ),
  scheme(
    'dracula',
    'Dracula',
    '282a36',
    'f8f8f2',
    'f8f8f2',
    '44475a',
    '21222c ff5555 50fa7b f1fa8c bd93f9 ff79c6 8be9fd f8f8f2',
    '6272a4 ff6e6e 69ff94 ffffa5 d6acff ff92df a4ffff ffffff',
  ),
  scheme(
    'nord',
    'Nord',
    '2e3440',
    'd8dee9',
    'eceff4',
    '4c566a',
    '3b4252 bf616a a3be8c ebcb8b 81a1c1 b48ead 88c0d0 e5e9f0',
    '616e88 d57780 b5ce9d f1d79f 96b8da c69bc0 8fbcbb eceff4',
  ),
  scheme(
    'gruvbox-dark',
    'Gruvbox Dark',
    '282828',
    'ebdbb2',
    'fabd2f',
    '504945',
    '282828 cc241d 98971a d79921 458588 b16286 689d6a a89984',
    '928374 fb4934 b8bb26 fabd2f 83a598 d3869b 8ec07c fbf1c7',
  ),
  scheme(
    'monokai',
    'Monokai',
    '272822',
    'f8f8f2',
    'f8f8f0',
    '49483e',
    '272822 f92672 a6e22e e6db74 66d9ef ae81ff a1efe4 f8f8f2',
    '75715e ff6694 befa57 fff59d 8feaff c69eff bcfff5 ffffff',
  ),
  scheme(
    'solarized-dark',
    'Solarized Dark',
    '002b36',
    '93a1a1',
    '93a1a1',
    '164d59',
    '073642 dc322f 859900 b58900 268bd2 d33682 2aa198 eee8d5',
    '586e75 cb4b16 9eb51a d6a42d 51a6e2 6c71c4 42beb2 fdf6e3',
  ),
  easeLight,
  scheme(
    'solarized-light',
    'Solarized Light',
    'fdf6e3',
    '586e75',
    '586e75',
    'd9e5df',
    '002b36 dc322f 859900 b58900 268bd2 d33682 2aa198 657b83',
    '586e75 cb4b16 657e00 936c00 196da7 6c71c4 147d74 073642',
    false,
  ),
]
export function themeId(id: string | undefined) {
  return id && terminalThemes.some((t) => t.id === id) ? id : 'auto'
}
export function terminalScheme(id: string | undefined, dark: boolean) {
  return terminalThemes.find((t) => t.id === id) ?? (dark ? easeDark : easeLight)
}
