"""Writes the pictures in docs/images from pictures.html and the site, with Playwright:

    pip install playwright && playwright install chromium
    python tools/docs/images/images.py [path to Chrome]
"""

import functools
import http.server
import pathlib
import sys
import threading

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[3]
OUT = ROOT / "docs/images"


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=ROOT))
threading.Thread(target=server.serve_forever, daemon=True).start()
address = f"http://127.0.0.1:{server.server_port}"

with sync_playwright() as playwright:
    chrome = sys.argv[1] if len(sys.argv) > 1 else None
    browser = playwright.chromium.launch(executable_path=chrome)

    for name in ["banner", "social", "flow-en", "flow-fa"]:
        page = browser.new_page(viewport={"width": 1280, "height": 800}, device_scale_factor=1 if name == "social" else 2)
        page.goto(f"{address}/tools/docs/images/pictures.html#{name}")
        page.evaluate("document.fonts.ready")
        page.locator(f"#{name}").screenshot(path=OUT / f"{name}.png")
        page.close()

    for name, path in [("site-en", ""), ("site-fa", "fa/")]:
        page = browser.new_page(viewport={"width": 1280, "height": 860}, device_scale_factor=1.5, color_scheme="light")
        page.goto(f"{address}/docs/{path}")
        page.locator(".convert input").fill("2026-12-26")
        page.locator(".convert input").dispatch_event("change")
        page.evaluate("document.fonts.ready")
        page.screenshot(path=OUT / f"{name}.png")
        page.close()

    browser.close()
