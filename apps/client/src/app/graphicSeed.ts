// Stable visual variation only. Never used to identify or merge files.
export function graphicSeed(key: string) {
  let value = 0;
  for (const character of key)
    value = (31 * value + character.charCodeAt(0)) >>> 0;
  return value;
}
