// Share links: the source lives in the URL hash, never on a server.
//   #st=<style>&z=<base64url of deflate-raw(source)>     compressed
//   #st=<style>&t=<source, URL-encoded>                  when CompressionStream is missing

const hasStreams = typeof CompressionStream === "function" && typeof DecompressionStream === "function";

const toB64 = (bytes) => {
  let s = "";
  for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
};
const fromB64 = (b64) => {
  const s = atob(b64.replace(/-/g, "+").replace(/_/g, "/"));
  return Uint8Array.from(s, (c) => c.charCodeAt(0));
};

async function pipe(bytes, stream) {
  const out = new Blob([bytes]).stream().pipeThrough(stream);
  return new Uint8Array(await new Response(out).arrayBuffer());
}

/** Returns the hash string (with #) for a source and style. */
export async function encodeShare(src, style) {
  const p = new URLSearchParams();
  p.set("st", style);
  const raw = new TextEncoder().encode(src);
  if (hasStreams) {
    try {
      p.set("z", toB64(await pipe(raw, new CompressionStream("deflate-raw"))));
      return "#" + p.toString();
    } catch { /* fall through to plain text */ }
  }
  p.set("t", src);
  return "#" + p.toString();
}

/** Parses a hash. Returns {src, style} or null when it holds nothing usable. */
export async function decodeShare(hash) {
  const p = new URLSearchParams(hash.replace(/^#/, ""));
  const style = p.get("st") || undefined;
  try {
    if (p.has("z")) {
      if (!hasStreams) return null;
      const bytes = await pipe(fromB64(p.get("z")), new DecompressionStream("deflate-raw"));
      return { src: new TextDecoder().decode(bytes), style };
    }
    if (p.has("t")) return { src: p.get("t"), style };
  } catch { /* damaged link */ }
  return null;
}
