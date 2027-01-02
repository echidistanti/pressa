"""Temporary: the engine Pressa 0.6.0 has (old) against cbz-tools-optimizer 0.3.4 (new). Removed before merging."""
import io, subprocess, sys, time, zipfile, tempfile, pathlib
import numpy as np
from PIL import Image, ImageCms, ImageDraw, ImageFilter

OLD, NEW = sys.argv[1:3]
work = pathlib.Path(tempfile.mkdtemp())

def page(n, w, h, color=True):
    """A made-up comic page: panels, flat colors, gradients, halftone, ink lines, text, and the grain of a scan."""
    r = np.random.default_rng(n)
    img = Image.new("RGB", (w, h), (244, 240, 228)); d = ImageDraw.Draw(img)
    rows, cols, g = 3, 2, w // 50
    for i in range(rows):
        for j in range(cols):
            x0, y0 = g + j * (w - g) // cols, g + i * (h - g) // rows
            x1, y1 = x0 + (w - g) // cols - g, y0 + (h - g) // rows - g
            a, b = r.integers(40, 240, 3), r.integers(40, 240, 3)
            t = np.linspace(0, 1, y1 - y0)[:, None, None]
            img.paste(Image.fromarray(np.broadcast_to(a * (1 - t) + b * t, (y1 - y0, x1 - x0, 3)).astype("uint8")), (x0, y0))
            for _ in range(12):
                cx, cy, s = r.integers(x0, x1), r.integers(y0, y1), r.integers(w // 40, w // 8)
                box = [max(x0, cx - s), max(y0, cy - s), min(x1, cx + s), min(y1, cy + s)]
                if box[2] > box[0] and box[3] > box[1]:
                    d.ellipse(box, fill=tuple(int(v) for v in r.integers(30, 250, 3)), outline=(15, 12, 18), width=max(2, w // 400))
            step = max(5, w // 220)
            for yy in range(y0, y0 + (y1 - y0) // 3, step):
                for xx in range(x0, x1, step):
                    d.ellipse([xx, yy, xx + step // 2, yy + step // 2], fill=(20, 20, 30))
            for _ in range(60):
                p = r.integers(0, [x1 - x0, y1 - y0], (2, 2)) + [x0, y0]
                d.line([tuple(map(int, q)) for q in p], fill=(10, 10, 14), width=int(r.integers(1, max(2, w // 350))))
            d.rectangle([x0, y0, x1, y1], outline=(0, 0, 0), width=max(2, w // 300))
            d.text((x0 + g, y1 - h // 20), "MEANWHILE, ON THE OTHER SIDE...", fill=(0, 0, 0), font_size=h // 60, stroke_width=1, stroke_fill=(255, 255, 255))
    img = img.filter(ImageFilter.GaussianBlur(w / 2600))
    a = np.asarray(img).astype("float32") + r.normal(0, 3.5, (h, w, 1)) + r.normal(0, 1.2, (h, w, 3))
    img = Image.fromarray(a.clip(0, 255).astype("uint8"))
    return img if color else img.convert("L")

def data(img, fmt, **k):
    b = io.BytesIO(); img.save(b, fmt, **k); return b.getvalue()

def book(name, pages):
    p = work / f"{name}.cbz"
    with zipfile.ZipFile(p, "w", zipfile.ZIP_STORED) as z:
        for n, (ext, b) in enumerate(pages): z.writestr(f"{n:03}.{ext}", b)
    return p

def run(exe, src, args):
    out = pathlib.Path(tempfile.mkdtemp(dir=work)); best = 1e9
    for _ in range(2):
        t = time.time()
        p = subprocess.run([exe, str(src), "-o", str(out), "--overwrite-mode", "overwrite", *args], capture_output=True, text=True)
        best = min(best, time.time() - t)
    return next(out.glob("*.cbz"), None), best, (p.stdout + p.stderr).strip()

def pages_of(p):
    with zipfile.ZipFile(p) as z: return [(n, z.read(n)) for n in sorted(z.namelist())]

def psnr(out, refs):
    v = []
    for (_, b), ref in zip(pages_of(out), refs):
        im = Image.open(io.BytesIO(b)).convert("RGB")
        r = ref.convert("RGB").resize(im.size, Image.BICUBIC)
        v.append(10 * np.log10(255**2 / np.mean((np.asarray(im, "float32") - np.asarray(r, "float32")) ** 2)))
    return float(np.mean(v))

big = [page(n, 1988, 3056) for n in range(16)]
small = [page(100 + n, 1000, 1500) for n in range(16)]
books = {
    "large JPEG pages (1988x3056, q95)": (book("big", [("jpg", data(i, "JPEG", quality=95)) for i in big]), big),
    "pages that already fit (1000x1500, q95)": (book("small", [("jpg", data(i, "JPEG", quality=95)) for i in small]), small),
    "large PNG pages": (book("png", [("png", data(i, "PNG")) for i in big[:8]]), big[:8]),
}
old_fmt = {"JPEG": ["--output-format", "jpeg"], "WebP": ["--output-format", "webp-lossy"], "AVIF": ["--output-format", "avif"], "Keep": ["--output-format", "original"]}
new_fmt = {"JPEG": ["--output-format", "jpeg", "--compression", "lossy"], "WebP": ["--output-format", "webp", "--compression", "lossy"],
           "AVIF": ["--output-format", "avif", "--compression", "lossy"], "Keep": ["--output-format", "original", "--compression", "default"]}
print("## Speed, size, likeness\n\n| Book | Format | old MB | new MB | old s | new s | old dB | new dB |\n|---|---|---|---|---|---|---|---|")
def row(title, fmt, src, refs, a, b):
    cells = []
    for exe, args in ((OLD, a), (NEW, b)):
        out, t, log = run(exe, src, args)
        cells.append((out.stat().st_size / 1e6, t, psnr(out, refs)) if out else ("FAILED: " + log[-200:].replace("\n", " "), t, 0))
    f = lambda v: f"{v:.2f}" if isinstance(v, float) else str(v)
    print(f"| {title} ({src.stat().st_size/1e6:.1f} MB) | {fmt} | " + " | ".join(f(cells[i][k]) for k in range(3) for i in (0, 1)) + " |", flush=True)
for title, (src, refs) in books.items():
    for fmt in old_fmt: row(title, fmt, src, refs, old_fmt[fmt], new_fmt[fmt])
src, refs = books["large JPEG pages (1988x3056, q95)"]
for q in (50, 60, 70): row("large JPEG pages", f"AVIF, new at q{q}", src, refs, old_fmt["AVIF"], new_fmt["AVIF"] + ["-q", str(q)])

def gray_icc():
    """A minimal gray profile: header, and the white point, curve, description and copyright tags."""
    import struct
    xyz = b"XYZ \0\0\0\0" + struct.pack(">3i", 63190, 65536, 54061)
    curv = b"curv\0\0\0\0" + struct.pack(">IH", 1, 563) + b"\0\0"
    desc = b"desc\0\0\0\0" + struct.pack(">I", 5) + b"Gray\0" + b"\0" * 78; desc += b"\0" * (-len(desc) % 4)
    cprt = b"text\0\0\0\0none\0\0\0\0"
    tags, body, at = b"", b"", 132 + 48
    for k, v in ((b"wtpt", xyz), (b"kTRC", curv), (b"desc", desc), (b"cprt", cprt)):
        tags += k + struct.pack(">II", at + len(body), len(v)); body += v
    head = b"\0" * 8 + b"\x02\x10\0\0mntrGRAYXYZ " + b"\0" * 12 + b"acsp" + b"\0" * 28 + struct.pack(">3i", 63190, 65536, 54061) + b"\0" * 48
    rest = struct.pack(">I", 4) + tags + body
    return struct.pack(">I", 128 + len(rest)) + head[4:128] + rest

print("\n## Awkward pages: one in a book of three\n\n| Page | Format | old | new |\n|---|---|---|---|")
base = page(7, 1988, 3056); ok = ("jpg", data(base, "JPEG", quality=95))
alpha = base.convert("RGBA"); alpha.putalpha(Image.linear_gradient("L").resize(base.size))
deep = Image.fromarray((np.asarray(base.convert("L")).astype("uint16") * 257))
odd = {
    "PNG with transparency": ("png", data(alpha, "PNG")),
    "16-bit gray PNG": ("png", data(deep, "PNG")),
    "gray JPEG with a gray color profile": ("jpg", data(base.convert("L"), "JPEG", quality=95, icc_profile=gray_icc())),
    "CMYK JPEG": ("jpg", data(base.convert("CMYK"), "JPEG", quality=95)),
    "damaged JPEG": ("jpg", ok[1][:200] + b"\0" * 2000),
}
for title, bad in odd.items():
    src = book("odd", [ok, bad, ok])
    for fmt in ("JPEG", "WebP", "Keep"):
        cells = []
        for exe, args in ((OLD, old_fmt[fmt]), (NEW, new_fmt[fmt])):
            out, _, log = run(exe, src, args)
            if out:
                name, b = pages_of(out)[1]
                cells.append(f"ok, {name}, {len(b)//1000} kB" + (" (kept as it was)" if b == bad[1] else ""))
            else: cells.append("**book failed**: " + log[-260:].replace("\n", " ").replace("|", "/"))
        print(f"| {title} | {fmt} | {cells[0]} | {cells[1]} |", flush=True)
