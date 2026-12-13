type Dimensions = { width: number; height: number };

const JPEG_READ_SIZE = 64 * 1024;

function chunkName(view: DataView, offset: number) {
  return String.fromCharCode(...new Uint8Array(view.buffer, view.byteOffset + offset, 4));
}

async function jpegDimensions(file: File, view: DataView): Promise<Dimensions | null> {
  if (view.getUint16(0) !== 0xffd8) return null;

  let start = 0;
  let offset = 2;

  while (start + offset < file.size) {
    if (offset + 10 > view.byteLength) {
      start += offset;
      offset = 0;
      view = new DataView(await file.slice(start, start + JPEG_READ_SIZE).arrayBuffer());
    }

    if (view.getUint8(offset) !== 0xff) return null;

    const marker = view.getUint8(offset + 1);

    if (marker === 0xff) {
      offset++;
      continue;
    }

    if (marker === 0xda || marker === 0xd9 || marker === 0) return null;

    const length = view.getUint16(offset + 2);

    if (length < 2 || start + offset + length + 2 > file.size) return null;

    if (marker >= 0xc0 && marker <= 0xc3) {
      if (length < 11 || length !== 8 + 3 * view.getUint8(offset + 9)) return null;

      return { width: view.getUint16(offset + 7), height: view.getUint16(offset + 5) };
    }

    offset += length + 2;
  }

  return null;
}

function webpDimensions(view: DataView, size: number): Dimensions | null {
  if (
    chunkName(view, 0) !== "RIFF" ||
    chunkName(view, 8) !== "WEBP" ||
    view.getUint32(4, true) + 8 !== size
  )
    return null;

  const length = view.getUint32(16, true);

  if (length + 20 > size) return null;

  switch (chunkName(view, 12)) {
    case "VP8X":
      if (length !== 10) return null;

      return {
        width: (view.getUint32(23, true) >>> 8) + 1,
        height: (view.getUint32(26, true) >>> 8) + 1,
      };
    case "VP8L": {
      if (length < 5 || view.getUint8(20) !== 0x2f) return null;

      const bits = view.getUint32(21, true);

      return { width: (bits & 0x3fff) + 1, height: ((bits >>> 14) & 0x3fff) + 1 };
    }

    case "VP8 ":
      if (length < 10 || (view.getUint32(22) & 0xffffff) !== 0x9d012a) return null;

      return {
        width: view.getUint16(26, true) & 0x3fff,
        height: view.getUint16(28, true) & 0x3fff,
      };
    default:
      return null;
  }
}

export async function imageDimensions(file: File): Promise<Dimensions | null> {
  const view = new DataView(
    await file.slice(0, file.type === "image/jpeg" ? JPEG_READ_SIZE : 33).arrayBuffer(),
  );

  if (file.type === "image/jpeg") return jpegDimensions(file, view);

  if (file.type === "image/webp") return webpDimensions(view, file.size);

  if (
    file.type !== "image/png" ||
    view.byteLength < 33 ||
    view.getUint32(0) !== 0x89504e47 ||
    view.getUint32(4) !== 0x0d0a1a0a ||
    view.getUint32(8) !== 13 ||
    chunkName(view, 12) !== "IHDR"
  )
    return null;

  return { width: view.getUint32(16), height: view.getUint32(20) };
}
