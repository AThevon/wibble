"""Contact sheets and PNG sequences shared by every wibble's previews.

Images are numpy float arrays; a stage is any object with pose(clip, frame) and render(path, res).
"""

import os
import shutil
import subprocess

import bpy
import numpy as np

import jelly_font as FT

BG_LIGHT = (0.93, 0.93, 0.94)
BG_DARK = (0.12, 0.12, 0.14)


def load_png(path):
    im = bpy.data.images.load(path)
    w, h = im.size
    arr = np.array(im.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(im)
    return arr  # bottom-up rows


def save_png(arr_topdown, path, rgb=True):
    """Save a top-down float image. Sheets are opaque RGB at maximum PNG compression."""
    h, w = arr_topdown.shape[:2]
    im = bpy.data.images.new(os.path.basename(path), w, h, alpha=True)
    im.pixels.foreach_set(np.ascontiguousarray(arr_topdown[::-1]).astype(np.float32).reshape(-1))
    sc = bpy.context.scene
    st = sc.render.image_settings
    old = (st.file_format, st.color_mode, st.compression, st.color_depth)
    st.file_format = "PNG"
    st.color_mode = "RGB" if rgb else "RGBA"
    st.color_depth = "8"
    st.compression = 100
    im.save_render(path, scene=sc)
    st.file_format, st.color_mode, st.compression, st.color_depth = old
    bpy.data.images.remove(im)
    return path


def over_bg(rgba_bottomup, bg):
    a = rgba_bottomup[..., 3:4]
    rgb = rgba_bottomup[..., :3] * a + np.array(bg) * (1 - a)  # straight alpha from PNG
    out = np.concatenate([rgb, np.ones_like(a)], axis=-1)
    return out[::-1]  # top-down


def upscale(img, k):
    return np.kron(img, np.ones((k, k, 1)))


def sheet(cells, cols, cell, bg, labels=None, label_w=0, pad=6, title=None):
    rows = (len(cells) + cols - 1) // cols if labels is None else len(labels)
    top = 26 if title else 0
    H = top + rows * (cell + pad) + pad
    W = label_w + cols * (cell + pad) + pad
    img = np.ones((H, W, 4))
    img[..., :3] = bg
    ink = (0.15, 0.15, 0.2) if sum(bg) > 1.5 else (0.85, 0.85, 0.9)
    if title:
        FT.draw_text(img, title, pad, 6, ink, scale=2)
    for idx, c in enumerate(cells):
        if c is None:
            continue
        r, k = divmod(idx, cols)
        y = top + pad + r * (cell + pad)
        x = label_w + pad + k * (cell + pad)
        h, w = c.shape[:2]
        img[y:y + h, x:x + w] = c
    if labels:
        for r, lab in enumerate(labels):
            y = top + pad + r * (cell + pad) + cell // 2 - 10
            for li, line in enumerate(lab.split("\n")):
                FT.draw_text(img, line, pad, y + li * 18, ink, scale=2)
    return img


def strip_frames(c, n=6):
    if c.loop:
        return [int(round(k * c.N / n)) for k in range(n)]
    return [int(round(k * c.N / (n - 1))) for k in range(n)]


def render_sequences(stage, adir, clips, res=200):
    os.makedirs(adir, exist_ok=True)
    ff = shutil.which("ffmpeg")
    for c in clips:
        cdir = os.path.join(adir, c.name)
        os.makedirs(cdir, exist_ok=True)
        for f in range(c.N + (0 if c.loop else 1)):
            stage.pose(c.name, f)
            p = stage.render(os.path.join(cdir, "raw.png"), res)
            save_png(over_bg(load_png(p), BG_LIGHT), os.path.join(cdir, "%04d.png" % f))
        os.remove(os.path.join(cdir, "raw.png"))
        if ff:
            subprocess.run([ff, "-y", "-loglevel", "error", "-framerate", "30", "-i", os.path.join(cdir, "%04d.png"),
                            "-pix_fmt", "yuv420p", "-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2",
                            os.path.join(adir, c.name + ".mp4")], check=False)
