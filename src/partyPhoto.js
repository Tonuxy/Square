export async function thumbnail(file) {
  if (
    !file ||
    !["image/png", "image/jpeg", "image/webp"].includes(file.type) ||
    file.size > 10 * 1024 * 1024
  )
    throw Error("Choose a JPG, PNG or WebP under 10 MB.");
  const bitmap = await createImageBitmap(file);
  try {
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 144;
    const ctx = canvas.getContext("2d");
    const side = Math.min(bitmap.width, bitmap.height);
    ctx.fillStyle = "#252930";
    ctx.fillRect(0, 0, 144, 144);
    ctx.drawImage(
      bitmap,
      (bitmap.width - side) / 2,
      (bitmap.height - side) / 2,
      side,
      side,
      0,
      0,
      144,
      144,
    );
    for (const quality of [0.84, 0.65, 0.45, 0.25]) {
      const photo = canvas.toDataURL("image/webp", quality);
      if (validPhoto(photo)) return photo;
    }
    throw Error("Choose a smaller picture.");
  } finally {
    bitmap.close();
  }
}
export const validPhoto = (s) =>
  typeof s === "string" &&
  s.length <= 24000 &&
  /^data:image\/webp;base64,[A-Za-z0-9+/]+=*$/.test(s);
