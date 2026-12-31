#!/usr/bin/env python3
"""Pictures of the page's sections, in Firefox: python3 shots.py"""
from pathlib import Path
from playwright.sync_api import sync_playwright
here = Path(__file__).parent
with sync_playwright() as p:
    b = p.firefox.launch()
    g = b.new_page(viewport={'width': 1600, 'height': 1000})
    g.goto((here / 'mockups.html').as_uri())
    print('wider than the window by', g.evaluate('document.documentElement.scrollWidth - innerWidth'))
    print('cells off the grid:', g.evaluate('''[...document.querySelectorAll('.lay i')].filter(i => i.textContent.charCodeAt(0) < 127 && Math.abs(i.offsetWidth - 8 * i.textContent.length) > 1).length'''))
    g.add_style_tag(content='header{position:static!important}')
    for i, name in enumerate(('side', 'auto', 'set', 'else', 'pick'), 1):
        file = {'side': 'sidebar', 'auto': 'automations', 'set': 'settings', 'else': 'what-else', 'pick': 'recommendation'}[name]
        g.locator('#' + name).screenshot(path=here / f'{i}-{file}.png')
    b.close()
