"""Writes a page that shows points. The page itself is built from web/."""

import base64
import json
import os
import tempfile
import warnings
import webbrowser
from pathlib import Path

import numpy as np

# Chromium opened a file with 120 million points in 3D, and failed with 180
# million. This leaves room for computers with less memory.
MOST_POINTS = 50_000_000
# Browsers limit the length of one text, so the points are cut into blocks.
# Three points need a whole number of base64 letters, without padding.
BLOCK = 3 * 2**18


def plot(points, path, open_browser):
    points = np.asarray(points)
    _check(points)
    # Without a fixed encoding, the page would be wrong on some systems.
    template = Path(__file__).with_name("_plot.html").read_text(encoding="utf-8")
    before, _, after = template.partition("<!--POINTS-->")

    # The numbers for the page are small and around 0. A float32 has only 7
    # digits, so points far from 0 would lose the digits that matter.
    n, dimensions = points.shape
    low = high = np.zeros(dimensions)
    if n > 0:
        low = points.min(axis=0).astype(np.float64)
        high = points.max(axis=0).astype(np.float64)
        if not (np.isfinite(low).all() and np.isfinite(high).all()):
            raise ValueError("points must contain only finite numbers, not NaN or infinity")
    # The sum of two very large numbers could be infinite, so divide first.
    center = low / 2 + high / 2
    half = high / 2 - low / 2
    scale = half.max() or 1.0
    info = {
        "count": n,
        "dimensions": dimensions,
        "low": low.tolist(),
        "high": high.tolist(),
        "half": (half / scale).tolist(),
    }

    if path is None:
        handle, path = tempfile.mkstemp(prefix="points-", suffix=".html")
        os.close(handle)
    path = Path(path).resolve()
    with path.open("w", encoding="utf-8", newline="\n") as page:
        page.write(before)
        page.write(f'<script type="application/json" id="info">{json.dumps(info)}</script>\n')
        for start in range(0, n, BLOCK):
            block = points[start : start + BLOCK].astype(np.float64)
            data = ((block - center) / scale).astype("<f4").tobytes()
            text = base64.b64encode(data).decode("ascii")
            page.write(f'<script type="text/base64">{text}</script>\n')
        page.write(after)
    if open_browser and not webbrowser.open(path.as_uri()):
        warnings.warn(f"no browser found, so open this file yourself: {path}", stacklevel=3)
    return path


def _check(points):
    if points.ndim != 2 or points.shape[1] not in (2, 3):
        raise ValueError(
            f"points must be an array of shape (n, 2) or (n, 3), not {points.shape}"
        )
    if points.dtype.kind not in "iuf":
        raise ValueError(f"points must be real numbers, not {points.dtype}")
    if len(points) > MOST_POINTS:
        step = -(-len(points) // MOST_POINTS)
        raise ValueError(
            f"{len(points):,} points are too many for one page, the most is {MOST_POINTS:,}. "
            f"Pass fewer points, for example points[::{step}]"
        )
