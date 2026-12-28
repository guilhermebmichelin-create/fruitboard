import type { Album, Cover } from "./albumSession";

// The file chooser never hands a filesystem path to a command. Only a
// decoded, resized bitmap is rendered. Retain the picked bytes independently
// of the original file, with one local copy per digest in this WebView profile.
type Preview = Extract<Cover, { url: string }>;
type Link = { hash: string; preview: Preview };
const maxBytes = 25_000_000;

function reject(): never {
  throw new Error("Invalid cover");
}
export function checkImageSize(bytes: ArrayBuffer, type: string) {
  if (bytes.byteLength > maxBytes || bytes.byteLength < 24) reject();
  const data = new DataView(bytes);
  let width = 0,
    height = 0;
  if (
    type === "image/png" &&
    data.getUint32(0) === 0x89504e47 &&
    data.getUint32(4) === 0x0d0a1a0a &&
    data.getUint32(12) === 0x49484452
  ) {
    width = data.getUint32(16);
    height = data.getUint32(20);
  } else if (
    type === "image/webp" &&
    data.getUint32(0) === 0x52494646 &&
    data.getUint32(8) === 0x57454250
  ) {
    const kind = data.getUint32(12);
    if (kind === 0x56503858) {
      width = 1 + (data.getUint32(24, true) & 0xffffff);
      height = 1 + (data.getUint32(26, true) >>> 8);
    } else if (kind === 0x5650384c) {
      const size = data.getUint32(21, true);
      width = 1 + (size & 0x3fff);
      height = 1 + ((size >>> 14) & 0x3fff);
    } else if (kind === 0x56503820) {
      width = data.getUint16(26, true) & 0x3fff;
      height = data.getUint16(28, true) & 0x3fff;
    }
  } else if (type === "image/jpeg" && data.getUint16(0) === 0xffd8) {
    let p = 2;
    while (p + 9 < bytes.byteLength && data.getUint8(p) === 0xff) {
      while (data.getUint8(p) === 0xff) p++;
      const marker = data.getUint8(p++);
      const length = data.getUint16(p);
      if (length < 2 || marker === 0xda) break;
      if ([0xc0, 0xc1, 0xc2].includes(marker)) {
        height = data.getUint16(p + 3);
        width = data.getUint16(p + 5);
        break;
      }
      p += length;
    }
  }
  if (
    !width ||
    !height ||
    width > 12000 ||
    height > 12000 ||
    width * height > 36_000_000
  )
    reject();
}

export async function readCover(file: File): Promise<Preview> {
  if (file.size > maxBytes) reject();
  const bytes = await file.arrayBuffer();
  checkImageSize(bytes, file.type);
  const bitmap = await createImageBitmap(
    new Blob([bytes], { type: file.type }),
  );
  try {
    const { width, height } = bitmap;
    if (width * height > 36_000_000) reject();
    const scale = Math.min(1, 640 / Math.max(width, height));
    const canvas = document.createElement("canvas");
    canvas.width = Math.max(1, Math.round(width * scale));
    canvas.height = Math.max(1, Math.round(height * scale));
    const context = canvas.getContext("2d");
    if (!context) reject();
    context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    return {
      url: canvas.toDataURL("image/webp", 0.9),
      width,
      height,
      name: file.name,
      bytes,
    };
  } finally {
    bitmap.close();
  }
}

async function access(
  mode: IDBTransactionMode,
  work: (links: IDBObjectStore, images: IDBObjectStore) => void,
) {
  const database = await new Promise<IDBDatabase>((resolve, reject) => {
    const open = indexedDB.open("fruitboard-artwork", 1);
    open.onupgradeneeded = () => {
      const links = open.result.createObjectStore("covers");
      links.createIndex("hash", "hash");
      open.result.createObjectStore("images");
    };
    open.onerror = () => reject(new Error("Artwork storage is unavailable"));
    open.onsuccess = () => resolve(open.result);
  });
  try {
    await new Promise<void>((resolve, reject) => {
      const tx = database.transaction(["covers", "images"], mode);
      tx.oncomplete = () => resolve();
      tx.onabort = () => reject(new Error("Artwork operation failed"));
      work(tx.objectStore("covers"), tx.objectStore("images"));
    });
  } finally {
    database.close();
  }
}

export async function saveCover(id: string, cover: Cover | null) {
  if (cover && (!("url" in cover) || !cover.bytes)) reject();
  const bytes = cover?.bytes;
  const hash = bytes
    ? Array.from(
        new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)),
        (n) => n.toString(16).padStart(2, "0"),
      ).join("")
    : null;
  const preview = cover
    ? {
        name: cover.name,
        url: cover.url,
        width: cover.width,
        height: cover.height,
      }
    : null;
  await access("readwrite", (links, images) => {
    const previous = links.get(id) as IDBRequest<Link | undefined>;
    previous.onsuccess = () => {
      const old = previous.result?.hash;
      if (preview && hash && bytes) {
        images.put(bytes, hash);
        links.put({ hash, preview }, id);
      } else links.delete(id);
      if (old && old !== hash) {
        const remaining = links.index("hash").count(old);
        remaining.onsuccess = () => {
          if (!remaining.result) images.delete(old);
        };
      }
    };
  });
  return preview;
}
export async function withCovers(albums: Album[]) {
  if (!albums.length || typeof indexedDB === "undefined") return albums;
  const found = new Map<string, Preview>();
  try {
    await access("readonly", (links) => {
      for (const album of albums) {
        const r = links.get(album.id) as IDBRequest<Link | undefined>;
        r.onsuccess = () => {
          const art = r.result?.preview;
          if (
            art &&
            typeof art.name === "string" &&
            Number.isInteger(art.width) &&
            Number.isInteger(art.height) &&
            typeof art.url === "string" &&
            /^data:image\/(webp|png);base64,/.test(art.url)
          )
            found.set(album.id, art);
        };
      }
    });
  } catch {
    // A missing or unavailable local cache must not block access to SQLite.
    return albums;
  }
  return albums.map((a) => ({ ...a, cover: found.get(a.id) ?? null }));
}
