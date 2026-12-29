// Original idle light levels for patterns with an off phase. Subtract the
// designed glow before brightness, colour and blending, never from final RGB.
// This preserves dim user colours and does not punch holes in lower layers.
const idle = {
  1: 0.05,
  4: 0.04,
  5: 0.06,
  10: 0.035,
  11: 0.04,
  15: 0.055,
  16: 0.36,
  17: 0.08,
  20: 0.04,
  21: 0.3,
  22: 0.05,
  27: 0.12,
  28: 0.18,
  29: 0.25,
  31: 0.08,
  32: 0.02,
  33: 0.08,
  42: 0.045,
  43: 0.09,
  44: 0.04,
  46: 0.1,
  47: 0.04,
  48: 0.06,
  49: 0.045,
  50: 0.055,
  51: 0.055,
  52: 0.045,
  53: 0.06,
  54: 0.035,
};
export const hasFade = (mode) => Object.hasOwn(idle, mode);
export function envelope(l, level) {
  const floor = idle[l.mode];
  if (floor === undefined || l.trueBlack === false) return level;
  // Hold black long enough for the output loop to sample even a short trough.
  const dark = floor + (1 - floor) * 0.035;
  return Math.max(0, (level - dark) / (1 - dark));
}
