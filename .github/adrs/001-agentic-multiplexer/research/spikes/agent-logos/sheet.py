"""sheet.py: the contact sheets, from tmp/shots. Ours goes to media/, the one with official logos stays in tmp/."""
import scene
from PIL import Image, ImageDraw, ImageFont
F = lambda n, b=0: ImageFont.truetype("/System/Library/Fonts/HelveticaNeue.ttc", n, index=b)
S = scene.TMP / "shots"
def sheet(rows, out, title):
    W, H, top = 2330, 520, 130; o = Image.new("RGB", (W, top + H * len(rows)), (24, 24, 28)); d = ImageDraw.Draw(o)
    d.text((40, 30), title, font=F(40, 1), fill="white"); d.text((40, 84), "Left: pixels as captured from a real Ghostty window, 2 to a point. Right: the same pixels, 4 times as large.", font=F(26), fill=(170, 170, 180))
    for i, (shot, name, note) in enumerate(rows):
        im = Image.open(S / f"{shot}.png").convert("RGB"); y = top + i * H
        d.line((40, y, W - 40, y), fill=(70, 70, 80)); d.text((40, y + 14), name, font=F(32, 1), fill="white"); d.text((40, y + 56), note, font=F(24), fill=(170, 170, 180))
        o.paste(im.crop((0, 0, 1300, 38)), (40, y + 100)); o.paste(im.crop((0, 95, 1300, 450)), (40, y + 142))
        z = [im.crop((195, 0, 325, 38)), im.crop((640, 0, 770, 38))]                       # the tab in front, one that is not
        for j, c in enumerate(z): o.paste(c.resize((c.width * 4, c.height * 4), 0), (1370, y + 100 + j * 160))
        s = im.crop((40, 138, 170, 171)); u = im.crop((40, 204, 170, 237))                  # two rows of the sidebar
        for j, c in enumerate((s, u)): o.paste(c.resize((390, 99), 0), (1910, y + 100 + j * 107))
    o.save(out)
    print(out, o.size)
(scene.HERE / "media").mkdir(exist_ok=True)
own = [("main-font", "1. Font", "Glyphs of Ghostty's own icon font and Unicode. Only Copilot has a glyph of its own; a star and a hexagon stand in for the others."),
 ("main-blocks", "2a. Cells, blocks", "4 by 3 dots in 2 cells."), ("main-dots", "2b. Cells, braille", "4 by 4 dots in 2 cells."),
 ("main-image", "3. Picture (recommended)", "Kitty graphics, tied to two characters in the row. Marks of our own."),
 ("main-shader", "4. Shader", "The same shapes, drawn by phactory.glsl."),
 ("plain-image", "3 again, in a Ghostty without our shader", "The picture is as sharp there; the rest is the look in cells."),
 ("plain-font", "1 again, without our shader", "")]
sheet(own, scene.TMP / "contact-sheet-all.png", "A mark per agent tool, every way")
# The font's glyph for Copilot is GitHub's own mark, so the rows with it stay out of the repository.
sheet([r for r in own if "font" not in r[0]], scene.HERE / "media/contact-sheet.png", "A mark per agent tool, with marks of our own")
sheet([("main-real", "Picture, official logos", "Claude, OpenAI, GitHub Copilot. For your eyes only: not in the repository."), ("main-image", "Picture, our own marks", "For comparison.")], scene.TMP / "contact-sheet-official-logos.png", "The same with the official logos (local only)")
Image.open(S / "main-image-over.png").convert("RGB").crop((0, 0, 1000, 920)).save(scene.HERE / "media/overview.png")
o = Image.new("RGB", (1500, 1000))
for i, n in enumerate(("image-wheel", "image-moving")): o.paste(Image.open(S / f"scroll-{n}.png").convert("RGB").crop((0, 0, 1500, 495)), (0, i * 500))
o.save(scene.HERE / "media/scrolled-and-moving.png")
