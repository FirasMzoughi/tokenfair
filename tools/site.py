#!/usr/bin/env python3
"""Builds Tokenfair's guide pages and the shared header and footer.

Run from the repository root:  python3 tools/site.py
It writes static/pages/*.html and refreshes the header and footer
between the <!--hdr--> and <!--ftr--> markers in the other pages.
The page text lives in tools/content.py (English and Arabic).
"""
import html, os, re, sys

sys.path.insert(0, os.path.dirname(__file__))
import content as C  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GH = "https://github.com/FirasMzoughi/tokenfair"
MARK = ('<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><circle class="m1" cx="16" cy="16" r="15"/>'
        '<path class="m2" d="M16 16V3.2A12.8 12.8 0 0 1 28.8 16Z"/><circle class="m3" cx="16" cy="16" r="3.2"/></svg>')
GLOBE = ('<svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6.25"/>'
         '<path d="M1.75 8h12.5M8 1.75c1.8 1.9 2.6 3.9 2.6 6.25S9.8 12.35 8 14.25C6.2 12.35 5.4 10.35 5.4 8S6.2 3.65 8 1.75z"/></svg>')

NAV = [("/docs", "nav.docs", "Docs"), ("/lovable", "nav.lovable", "Lovable & Bolt"),
       ("/keys", "nav.keys", "Free API keys"), ("/playground", "nav.try", "Playground")]

FOOT = [
    ("foot.product", "Product", [("/playground", "nav.try", "Playground"), ("/admin", "nav.dash", "Dashboard"),
                                 ("/status", "nav.status", "Status"), ("/changelog", "nav.changelog", "Changelog")]),
    ("foot.guides", "Guides", [("/docs", "nav.docs", "Docs"), ("/lovable", "nav.lovable", "Lovable & Bolt"),
                               ("/keys", "nav.keys", "Free API keys"), ("/providers", "nav.providers", "Providers"),
                               ("/self-host", "nav.selfhost", "Self-hosting")]),
    ("foot.project", "Project", [("/about", "nav.about", "About"), ("/faq", "nav.faq", "FAQ"),
                                 ("/privacy", "nav.privacy", "Privacy"), (GH, None, "GitHub")]),
]


def header(active=None, wide=False):
    links = []
    for href, key, label in NAV:
        cur = ' aria-current="page"' if href == active else ""
        links.append(f'<a href="{href}" class="hide-md"{cur} data-i18n="{key}">{label}</a>')
    links.append(f'<a href="{GH}" class="hide-md" rel="noopener">GitHub</a>')
    menu_links = "".join(
        f'<a href="{h}" data-i18n="{k}">{l}</a>' for h, k, l in
        NAV + [("/providers", "nav.providers", "Providers"), ("/self-host", "nav.selfhost", "Self-hosting"),
               ("/faq", "nav.faq", "FAQ"), ("/status", "nav.status", "Status"), ("/admin", "nav.dash", "Dashboard")])
    return f'''<!--hdr--><header class="bar">
  <div class="wrap bar-in{' wide' if wide else ''}">
    <a class="logo" href="/" aria-label="Tokenfair">{MARK}<span>Tokenfair</span></a>
    <nav class="nav" aria-label="Main">
      {"".join(links)}
      <div class="langsel"><button class="lang" type="button" data-lang-btn aria-haspopup="true" aria-expanded="false">{GLOBE}<span data-lang-name>English</span></button><div class="langlist" data-lang-list hidden></div></div>
      <button class="menu-btn show-md" type="button" data-menu aria-expanded="false"><span class="sr-only" data-i18n="nav.menu">Menu</span><i></i><i></i></button>
    </nav>
  </div>
  <div class="menu-sheet" data-menu-sheet hidden><div class="wrap">{menu_links}<a href="{GH}" rel="noopener">GitHub</a></div></div>
</header><!--/hdr-->'''


def footer():
    cols = []
    for key, label, items in FOOT:
        lis = "".join(
            f'<li><a href="{h}"{" data-i18n=" + chr(34) + k + chr(34) if k else ""}{" rel=" + chr(34) + "noopener" + chr(34) if h.startswith("http") else ""}>{l}</a></li>'
            for h, k, l in items)
        cols.append(f'<div><p class="foot-h" data-i18n="{key}">{label}</p><ul>{lis}</ul></div>')
    return f'''<!--ftr--><footer class="foot">
  <div class="wrap foot-grid">
    <div class="foot-about"><span class="foot-brand">{MARK}Tokenfair <span id="version"></span></span><p class="muted" data-i18n="foot.tag">Free AI for every user of your app, fairly shared.</p><p class="muted small" data-i18n="foot.lic">MIT licensed, no tracking</p></div>
    {"".join(cols)}
  </div>
</footer><!--/ftr-->'''


def head(title, desc, page):
    return f'''<!doctype html>
<html lang="en" dir="ltr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>{html.escape(title)} · Tokenfair</title>
<meta name="description" content="{html.escape(desc)}">
<meta name="theme-color" content="#000000" media="(prefers-color-scheme: dark)">
<meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="/assets/style.css">
<script src="/assets/app.js" defer></script>
</head>
<body data-page="{page}">
<a class="skip" href="#main" data-i18n="skip">Skip to content</a>
'''


def build_page(slug, p):
    out = [head(p["title"], p["lead"], p.get("page", "doc"))]
    out.append(header(p.get("active")))
    crumbs = ""
    if p.get("parent"):
        ph, pk, pl = p["parent"]
        crumbs = f'<a class="crumb mono" href="{ph}"><span aria-hidden="true">←</span> <span data-i18n="{pk}">{pl}</span></a>'
    out.append(f'''
<main id="main">
  <section class="band">
    <div class="wrap framed doc-hero">
      {crumbs}
      <p class="label mono intro"><span>{p["num"]}</span><span data-i18n="{p["kicker_key"]}">{p["kicker"]}</span></p>
      <h1 class="doc-h1 intro" data-i18n="d.{slug}.h">{p["title"]}</h1>
      <p class="lead intro" data-i18n="d.{slug}.p">{p["lead"]}</p>
    </div>
  </section>
  <section class="band">
    <div class="wrap framed doc-wrap">
      <aside class="toc" aria-label="On this page"><p class="mono toc-h" data-i18n="doc.onpage">On this page</p><ol data-toc></ol></aside>
      <div class="doc-main">
        {p.get("widget", "")}
        <p class="doc-note" data-doc-note hidden data-i18n="doc.note">This guide is in English and Arabic for now. The page around it is in your language.</p>
        <article class="doc" data-doc-lang="en" lang="en" dir="ltr">{p["en"]}</article>
        <article class="doc" data-doc-lang="ar" lang="ar" dir="rtl" hidden>{p["ar"]}</article>
      </div>
    </div>
  </section>
</main>
''')
    out.append(footer())
    out.append("\n</body>\n</html>\n")
    return "".join(out)


def refresh(path, active=None, wide=False):
    s = open(path, encoding="utf-8").read()
    s = re.sub(r"<!--hdr-->.*?<!--/hdr-->", lambda m: header(active, wide), s, flags=re.S)
    s = re.sub(r"<!--ftr-->.*?<!--/ftr-->", lambda m: footer(), s, flags=re.S)
    open(path, "w", encoding="utf-8").write(s)


def main():
    os.makedirs(os.path.join(ROOT, "static/pages"), exist_ok=True)
    names = []
    for slug, p in C.PAGES.items():
        file = slug.replace("/", "-")
        open(os.path.join(ROOT, "static/pages", file + ".html"), "w", encoding="utf-8").write(build_page(file, p))
        names.append(file)
    refresh(os.path.join(ROOT, "static/index.html"))
    refresh(os.path.join(ROOT, "static/playground.html"), "/playground", True)
    refresh(os.path.join(ROOT, "static/admin.html"))
    print("pages:", " ".join(names))


if __name__ == "__main__":
    main()
