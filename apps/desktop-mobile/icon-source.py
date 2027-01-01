#!/usr/bin/env python3
"""Generate the AvaFlow app icon source (1024×1024 PNG).

Design: calm azure→violet vertical gradient, rounded square, white mic glyph
with a soft waveform arc — matches the Telegram × AI Studio aesthetic.
"""
from PIL import Image, ImageDraw
import math

SIZE = 1024
img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# Rounded-square background with vertical gradient
grad = Image.new("RGBA", (SIZE, SIZE))
gd = ImageDraw.Draw(grad)
top = (61, 139, 253)      # azure
bot = (139, 108, 255)     # violet
for y in range(SIZE):
    t = y / SIZE
    r = int(top[0] + (bot[0] - top[0]) * t)
    g = int(top[1] + (bot[1] - top[1]) * t)
    b = int(top[2] + (bot[2] - top[2]) * t)
    gd.line([(0, y), (SIZE, y)], fill=(r, g, b, 255))

mask = Image.new("L", (SIZE, SIZE), 0)
md = ImageDraw.Draw(mask)
md.rounded_rectangle([32, 32, SIZE - 32, SIZE - 32], radius=200, fill=255)
img.paste(grad, (0, 0), mask)

# Mic glyph (white, centered)
white = (255, 255, 255, 255)
cx = SIZE // 2
# capsule body
d.rounded_rectangle([cx - 110, 210, cx + 110, 560], radius=110, fill=white)
# arc (mic cage)
d.arc([cx - 190, 320, cx + 190, 700], start=15, end=165, fill=white, width=56)
# stem
d.rounded_rectangle([cx - 28, 690, cx + 28, 790], radius=28, fill=white)
# base
d.rounded_rectangle([cx - 150, 790, cx + 150, 840], radius=25, fill=white)

# waveform ticks on the sides (matte white, subtle)
for i, (x, h) in enumerate([(-320, 90), (-260, 150), (-200, 70), (200, 70), (260, 150), (320, 90)]):
    x0 = cx + x
    d.rounded_rectangle([x0 - 22, 500 - h, x0 + 22, 500 + h], radius=22,
                        fill=(255, 255, 255, 190))

img.save("apps/desktop-mobile/app-icon.png")
print("wrote apps/desktop-mobile/app-icon.png")
