#!/usr/bin/env python3
"""Pictures of the page's sections, in Firefox at 2 pixels a point: python3 shots.py"""
from pathlib import Path
from playwright.sync_api import sync_playwright
here = Path(__file__).parent
with sync_playwright() as p:
    b = p.firefox.launch()
    g = b.new_page(viewport={'width': 1700, 'height': 1000}, device_scale_factor=2)
    g.goto((here / 'gallery.html').as_uri()); g.wait_for_timeout(500)
    print('wider than the window by', g.evaluate('document.documentElement.scrollWidth - innerWidth'))
    print('pictures not at a whole number of pixels:', g.evaluate('''[...document.images].filter(i => { const k = i.getBoundingClientRect().width * devicePixelRatio / i.naturalWidth; return Math.abs(k - Math.round(k)) > .001 }).length'''), 'of', g.evaluate('document.images.length'))
    g.add_style_tag(content='header{position:static!important}')
    for i, (id_, name) in enumerate((('treat', 'treatments'), ('context', 'context'), ('click', 'click'), ('cost', 'cost'), ('pick', 'recommendation')), 1):
        g.locator('#' + id_).screenshot(path=here / f'{i}-{name}.png')
    b.close()
