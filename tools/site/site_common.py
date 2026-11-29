"""Constante comune ale generatoarelor site-ului (fără timp real: ieșirea trebuie să fie deterministă)."""
SITE = 'https://polytabletop.chiuta.ro'
REPO = 'https://github.com/chiuta/PolyTabletop'
CONTACT = 'alexio@trom.tf'
LASTMOD = '2026-11-26'            # <lastmod> din sitemap; se schimbă manual la o versiune nouă
SECURITY_EXPIRES = '2027-11-29T00:00:00Z'   # security.txt: cel mult 1 an; se reînnoiește la fiecare versiune (RFC 9116)

import json, html as _H
# og:locale (formatul Open Graph ll_CC) pentru cele 27 de limbi
OG_LOCALE = {'en': 'en_US', 'ro': 'ro_RO', 'fr': 'fr_FR', 'it': 'it_IT', 'es': 'es_ES', 'pt': 'pt_PT', 'de': 'de_DE', 'hu': 'hu_HU', 'sq': 'sq_AL',
             'hy': 'hy_AM', 'bg': 'bg_BG', 'hr': 'hr_HR', 'cs': 'cs_CZ', 'el': 'el_GR', 'yi': 'yi_DE', 'ru': 'ru_RU', 'mk': 'mk_MK', 'pl': 'pl_PL',
             'rmy': 'rmy_RO', 'sr': 'sr_RS', 'sk': 'sk_SK', 'tt': 'tt_RU', 'tr': 'tr_TR', 'uk': 'uk_UA', 'rue': 'rue_SK', 'eo': 'eo_EO', 'la': 'la_VA'}
OG_ALT = 'PolyTabletop: table games without borders'

def og_block(title, desc, url, lang='en', image='og.png', alternates=True, alt=OG_ALT, otype='website'):
    """<meta> Open Graph + Twitter Card (summary_large_image). `alternates`: și og:locale:alternate pentru celelalte 26 de limbi."""
    e = lambda x: _H.escape(x, quote=True)
    o = [f'<meta property="og:type" content="{otype}">', '<meta property="og:site_name" content="PolyTabletop">',
         f'<meta property="og:title" content="{e(title)}">', f'<meta property="og:description" content="{e(desc)}">', f'<meta property="og:url" content="{url}">',
         f'<meta property="og:locale" content="{OG_LOCALE[lang]}">']
    if alternates:
        o += [f'<meta property="og:locale:alternate" content="{v}">' for k, v in OG_LOCALE.items() if k != lang]
    o += [f'<meta property="og:image" content="{SITE}/{image}">', f'<meta property="og:image:type" content="image/png">',
          '<meta property="og:image:width" content="1200">', '<meta property="og:image:height" content="630">', f'<meta property="og:image:alt" content="{e(alt)}">',
          '<meta name="twitter:card" content="summary_large_image">', f'<meta name="twitter:title" content="{e(title)}">', f'<meta name="twitter:description" content="{e(desc)}">',
          f'<meta name="twitter:image" content="{SITE}/{image}">', f'<meta name="twitter:image:alt" content="{e(alt)}">']
    return '\n'.join(o)

def ld_json(o):
    return '<script type="application/ld+json">' + json.dumps(o, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/') + '</script>'

def ld_site(lang, name, desc, url, n_games, languages):
    """JSON-LD pentru pagini de aterizare: WebSite (+SearchAction spre căutarea din /jocuri/?q=), SoftwareApplication, Organization."""
    return ld_json({'@context': 'https://schema.org', '@graph': [
        {'@type': 'WebSite', '@id': SITE + '/#website', 'url': SITE + '/', 'name': 'PolyTabletop', 'description': desc, 'inLanguage': languages,
         'publisher': {'@id': SITE + '/#org'},
         'potentialAction': {'@type': 'SearchAction', 'target': {'@type': 'EntryPoint', 'urlTemplate': SITE + '/jocuri/?q={search_term_string}'}, 'query-input': 'required name=search_term_string'}},
        {'@type': 'Organization', '@id': SITE + '/#org', 'name': 'PolyTabletop', 'url': SITE + '/', 'logo': SITE + '/icon-512.png',
         'sameAs': [REPO], 'founder': {'@type': 'Person', 'name': 'Alexio'}, 'contactPoint': {'@type': 'ContactPoint', 'email': CONTACT, 'contactType': 'technical support', 'availableLanguage': ['en', 'ro', 'fr']}},
        {'@type': 'SoftwareApplication', '@id': SITE + '/#app', 'name': 'PolyTabletop', 'url': url, 'description': desc, 'applicationCategory': 'GameApplication',
         'operatingSystem': 'Linux, macOS, Windows, Web browser (WebAssembly)', 'inLanguage': lang, 'image': SITE + '/og.png', 'license': 'https://opensource.org/license/mit',
         'isAccessibleForFree': True, 'offers': {'@type': 'Offer', 'price': '0', 'priceCurrency': 'EUR'}, 'author': {'@type': 'Person', 'name': 'Alexio'},
         'publisher': {'@id': SITE + '/#org'}, 'downloadUrl': REPO, 'codeRepository': REPO, 'featureList': f'{n_games} playable table games, AI opponents, {len(languages)} languages'}]})
