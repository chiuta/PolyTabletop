"""Shared <head> metadata for the redesign prototypes (A/B/C and the hub).
The prototypes are noindex, but their URLs can still be pasted into chats and issues, so every page carries the same
description + Open Graph + Twitter block as the real site (the adversarial site test checks all of docs/ with one rule set)."""
import html as _h

SITE = 'https://polytabletop.chiuta.ro'


def social(title, desc, image):
    """title/desc are raw text (escaped here); image is an absolute URL of a 1200x630 PNG under docs/."""
    t, d = _h.escape(title, quote=True), _h.escape(desc, quote=True)
    return (f'<meta property="og:title" content="{t}"><meta property="og:description" content="{d}">'
            f'<meta property="og:image" content="{image}"><meta property="og:type" content="website"><meta property="og:locale" content="en_US">'
            f'<meta name="twitter:card" content="summary_large_image"><meta name="twitter:title" content="{t}">'
            f'<meta name="twitter:description" content="{d}"><meta name="twitter:image" content="{image}">')


def og_for(cat):
    return f'{SITE}/og/{cat}.png' if cat else f'{SITE}/og.png'
