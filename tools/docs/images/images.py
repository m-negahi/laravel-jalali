"""Writes the pictures in docs/images from scenes.html, pictures.html, and the site, with Playwright:

    pip install playwright pillow && playwright install chromium
    npm install --prefix tools/docs
    python tools/docs/images/images.py [path to Chrome]
"""

import functools
import http.server
import io
import pathlib
import sys
import threading

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "docs/images"
HERE = pathlib.Path(__file__).resolve().parent


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=ROOT))
threading.Thread(target=server.serve_forever, daemon=True).start()
address = f"http://127.0.0.1:{server.server_port}"

with sync_playwright() as playwright:
    chrome = sys.argv[1] if len(sys.argv) > 1 else None
    browser = playwright.chromium.launch(executable_path=chrome, args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])

    def save(name, picture):
        """A drawing has few colours, so its PNG keeps 128."""
        Image.open(io.BytesIO(picture)).convert("RGB").quantize(128, dither=0).save(OUT / f"{name}.png", optimize=True)

    for name in ["models", "validation", "queries", "year"]:
        page = browser.new_page(viewport={"width": 1280, "height": 700}, device_scale_factor=2 if name == "year" else 1.5)
        page.goto(f"{address}/tools/docs/images/scenes.html#{name}")
        page.wait_for_function("document.title === 'ready'")
        picture = page.locator("canvas").screenshot()
        Image.open(io.BytesIO(picture)).convert("RGB").save((HERE if name == "year" else OUT) / f"{name}.webp", quality=84)
        page.close()

    for name in ["banner", "social", "flow-en", "flow-fa"]:
        page = browser.new_page(viewport={"width": 1280, "height": 800}, device_scale_factor=1 if name == "social" else 2)
        page.goto(f"{address}/tools/docs/images/pictures.html#{name}")
        page.evaluate("document.fonts.ready")
        page.wait_for_load_state("networkidle")
        picture = page.locator(f"#{name}").screenshot()
        if name.startswith("flow"):
            save(name, picture)
        else:
            Image.open(io.BytesIO(picture)).convert("RGB").save(OUT / f"{name}.jpg", quality=86)
        page.close()

    for name, path in [("site-en", ""), ("site-fa", "fa/")]:
        page = browser.new_page(viewport={"width": 1280, "height": 860}, device_scale_factor=1.5, color_scheme="light")
        page.goto(f"{address}/docs/{path}")
        page.locator(".convert input").fill("2026-12-26")
        page.locator(".convert input").dispatch_event("change")
        page.evaluate("document.activeElement.blur(); scrollTo({ top: 0, behavior: 'instant' })")
        page.evaluate("document.fonts.ready")
        page.wait_for_load_state("networkidle")
        save(name, page.screenshot())
        page.close()

    browser.close()
