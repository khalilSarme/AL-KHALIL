const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/='

export function bytesToBase64(bytes: Uint8Array): string {
  let out = ''
  for (let i = 0; i < bytes.length; i += 3) {
    const b0 = bytes[i]
    const b1 = i + 1 < bytes.length ? bytes[i + 1] : 0
    const b2 = i + 2 < bytes.length ? bytes[i + 2] : 0
    const triplet = (b0 << 16) | (b1 << 8) | b2
    out += chars[(triplet >> 18) & 63]
    out += chars[(triplet >> 12) & 63]
    out += i + 1 < bytes.length ? chars[(triplet >> 6) & 63] : '='
    out += i + 2 < bytes.length ? chars[triplet & 63] : '='
  }
  return out
}

export function base64ToBytes(b64: string): Uint8Array {
  const clean = b64.replace(/[\r\n\s]/g, '').replace(/=+$/, '')
  const out: number[] = []
  for (let i = 0; i < clean.length; i += 4) {
    const c0 = chars.indexOf(clean[i])
    const c1 = chars.indexOf(clean[i + 1])
    const c2 = i + 2 < clean.length ? chars.indexOf(clean[i + 2]) : -1
    const c3 = i + 3 < clean.length ? chars.indexOf(clean[i + 3]) : -1
    const triplet = ((c0 & 63) << 18) | ((c1 & 63) << 12) | ((Math.max(c2, 0) & 63) << 6) | (Math.max(c3, 0) & 63)
    out.push((triplet >> 16) & 255)
    if (c2 !== -1) out.push((triplet >> 8) & 255)
    if (c3 !== -1) out.push(triplet & 255)
  }
  return new Uint8Array(out)
}

export function utf8ToBase64(text: string): string {
  const bytes = encodeUtf8(text)
  return bytesToBase64(bytes)
}

export function base64ToUtf8(b64: string): string {
  return decodeUtf8(base64ToBytes(b64))
}

function encodeUtf8(str: string): Uint8Array {
  const out: number[] = []
  for (let i = 0; i < str.length; i++) {
    let code = str.charCodeAt(i)
    if (code >= 0xd800 && code <= 0xdbff && i + 1 < str.length) {
      const next = str.charCodeAt(i + 1)
      if (next >= 0xdc00 && next <= 0xdfff) {
        code = 0x10000 + ((code - 0xd800) << 10) + (next - 0xdc00)
        i++
      }
    }
    if (code <= 0x7f) out.push(code)
    else if (code <= 0x7ff) {
      out.push(0xc0 | (code >> 6), 0x80 | (code & 0x3f))
    } else if (code <= 0xffff) {
      out.push(0xe0 | (code >> 12), 0x80 | ((code >> 6) & 0x3f), 0x80 | (code & 0x3f))
    } else {
      out.push(
        0xf0 | (code >> 18),
        0x80 | ((code >> 12) & 0x3f),
        0x80 | ((code >> 6) & 0x3f),
        0x80 | (code & 0x3f),
      )
    }
  }
  return new Uint8Array(out)
}

function decodeUtf8(bytes: Uint8Array): string {
  let out = ''
  for (let i = 0; i < bytes.length; ) {
    const b0 = bytes[i++]
    let code = 0
    if (b0 <= 0x7f) {
      code = b0
    } else if (b0 >= 0xc2 && b0 <= 0xdf && i < bytes.length) {
      const b1 = bytes[i++] & 0x3f
      code = ((b0 & 0x1f) << 6) | b1
    } else if (b0 >= 0xe0 && b0 <= 0xef && i + 1 < bytes.length) {
      const b1 = bytes[i++] & 0x3f
      const b2 = bytes[i++] & 0x3f
      code = ((b0 & 0x0f) << 12) | (b1 << 6) | b2
    } else if (b0 >= 0xf0 && b0 <= 0xf4 && i + 2 < bytes.length) {
      const b1 = bytes[i++] & 0x3f
      const b2 = bytes[i++] & 0x3f
      const b3 = bytes[i++] & 0x3f
      code = ((b0 & 0x07) << 18) | (b1 << 12) | (b2 << 6) | b3
    } else {
      code = 0xfffd
    }
    if (code <= 0xffff) out += String.fromCharCode(code)
    else {
      code -= 0x10000
      out += String.fromCharCode(0xd800 + ((code >> 10) & 0x3ff), 0xdc00 + (code & 0x3ff))
    }
  }
  return out
}
