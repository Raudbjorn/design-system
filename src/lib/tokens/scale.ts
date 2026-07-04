// Non-color design tokens — the other half of the token source of truth.
// scripts/build-tokens.mjs renders this to scale.css (CSS custom properties)
// and, together with palette.ts, to tokens.json (W3C DTCG format).

export interface Dimension {
  value: number;
  unit: 'px' | 'rem';
}

export interface Shadow {
  offsetX: Dimension;
  offsetY: Dimension;
  blur: Dimension;
  spread: Dimension;
  /** 6-digit hex. */
  color: string;
  /** 0–1. */
  alpha: number;
}

const px = (value: number): Dimension => ({ value, unit: 'px' });
const rem = (value: number): Dimension => ({ value, unit: 'rem' });

export const fontFamily = {
  sans: ['Inter', 'system-ui', 'sans-serif'],
  mono: ['Iosevka', 'ui-monospace', 'Courier New', 'monospace']
} as const satisfies Record<string, readonly string[]>;

// Weight ramp tuned for Inter Variable (100–900 axis); names are roles on
// this ramp, not CSS keywords — bold is 650, lighter than the 700 keyword.
export const fontWeight = {
  normal: 400,
  medium: 550,
  semibold: 600,
  bold: 650
} as const satisfies Record<string, number>;

export const space = {
  '0': rem(0),
  '1': rem(0.25),
  '2': rem(0.5),
  '3': rem(0.75),
  '4': rem(1),
  '6': rem(1.5),
  '8': rem(2),
  '12': rem(3)
} as const satisfies Record<string, Dimension>;

export const radius = {
  sm: px(4),
  md: px(6),
  lg: px(10)
} as const satisfies Record<string, Dimension>;

export const fontSize = {
  xs: rem(0.75),
  sm: rem(0.875),
  base: rem(1),
  lg: rem(1.2),
  xl: rem(1.44),
  '2xl': rem(1.728),
  '3xl': rem(2.074)
} as const satisfies Record<string, Dimension>;

export const lineHeight = {
  tight: 1.2,
  normal: 1.5,
  relaxed: 1.7
} as const satisfies Record<string, number>;

export const zIndex = {
  base: 0,
  elevated: 10,
  sticky: 100,
  dropdown: 1000,
  overlay: 2000
} as const satisfies Record<string, number>;

// Breakpoints — canonical reference. CSS vars cannot be used inside @media
// conditions, so component queries hardcode these px values verbatim.
export const breakpoint = {
  sm: px(640),
  md: px(768),
  lg: px(1024)
} as const satisfies Record<string, Dimension>;

export const shadow = {
  sm: { offsetX: px(0), offsetY: px(1), blur: px(2), spread: px(0), color: '#000000', alpha: 0.3 },
  md: { offsetX: px(0), offsetY: px(4), blur: px(12), spread: px(0), color: '#000000', alpha: 0.35 }
} as const satisfies Record<string, Shadow>;
