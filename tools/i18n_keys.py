#!/usr/bin/env python3
"""Collects every data-i18n key and its English text from the HTML pages.

Run from the repository root:  python3 tools/i18n_keys.py
It rewrites static/i18n/en.json from the pages plus the JS-only and gateway
strings below, keeping key order stable, and lists keys missing per language.
"""
import glob, json, os, re, sys
from html.parser import HTMLParser

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Strings that only JavaScript or the gateway shows.
EXTRA = {
    "copied": "Copied", "hero.live": "Gateway is running", "hero.ready": "providers ready",
    "hero.none": "No provider is ready right now", "hero.down": "Cannot reach the gateway",
    "pg.haskey": "Key ready", "pg.nokey.short": "No key yet", "pg.ready": "ready", "pg.rest": "resting", "pg.off": "off",
    "pg.nokey": "Paste a Tokenfair key in Settings first.", "pg.via": "via", "pg.left": "left",
    "pg.neterr": "Cannot reach the gateway.",
    "ad.ok": "Ready", "ad.cool": "Resting", "ad.off": "Off", "ad.full": "Quota used", "ad.nolimit": "no limit",
    "ad.none": "Nobody yet today.", "ad.tk": "tokens", "ad.all": "Show all", "ad.less": "Show fewer", "ad.upd": "Updated",
    "ad.th.user": "User", "ad.th.key": "Key", "ad.th.req": "Requests", "ad.th.tok": "Tokens",
    "ad.bad": "Wrong admin key.", "ad.offapi": "The admin API is off. Set server.admin_key in the config.",
    "ad.route": "Route", "ad.f.style": "Reply style", "ad.f.cache": "Answer cache", "ad.f.mod": "Content filter", "ad.f.byok": "Own keys", "ad.on": "On", "ad.hits": "Answers reused", "ad.saved": "Answers saved", "ad.checked": "Messages checked", "ad.blocked": "Messages blocked", "ad.ownreq": "Requests with own keys",
    "ad.f.media": "Speech and images", "ad.f.alerts": "Quota alerts", "ad.kind.server": "Server key", "ad.kind.browser": "Browser key", "ad.kind.mobile": "Mobile key",
    "ad.warnat": "Warns at", "ad.test": "Send test alert", "ad.test.ok": "Test alert sent", "ad.test.fail": "Test alert failed",
    "st.full": "full", "st.renew": " · renews in 3h 12m",
    "dur.h": "h", "dur.m": "m",
    "lang.label": "Language",
    "stp.up": "All systems running", "stp.some": "Running, some providers resting", "stp.none": "No provider is ready",
    "stp.down": "Cannot reach this server", "stp.ok": "Ready", "stp.rest": "Resting", "stp.off": "Off",
    "stp.uptime": "Up for", "stp.ver": "Version",
    # Messages people see from the gateway. {w} is a wait such as "3 hours and 20 minutes".
    "gw.user": "You've used today's AI allowance. It renews in {w}.",
    "gw.anon": "Today's free AI allowance for visitors is used up. Sign in for more, or come back in {w}.",
    "gw.app": "This app has used its AI allowance for today. Please try again in {w}.",
    "gw.rate": "Too many requests in a short time. Please wait {w} and try again.",
    "gw.login": "Please sign in to use the AI assistant.",
    "gw.session": "Your session has expired. Please sign in again.",
    "gw.origin": "This key only works on the website it was made for.",
    "gw.key": "This Tokenfair key is not valid.",
    "gw.busy": "All free AI sources are busy right now. Please try again in {w}.",
    "gw.bad": "The request could not be read.",
    "gw.h1": "1 hour", "gw.hn": "{n} hours", "gw.m1": "1 minute", "gw.mn": "{n} minutes", "gw.and": " and ",
    "gw.blocked": "This message can't be answered because it goes against this app's content rules.",
    "gw.byok.off": "This app does not accept personal provider keys.",
    "gw.byok.provider": "Say which provider your own key is for (X-Tokenfair-Provider), choosing one this app allows.",
    "gw.byok.rejected": "The provider refused your own API key. Check that it is correct and still active.",
    "gw.byok.limit": "Your own API key has reached its provider's limit. Please try again in {w}.",
    "gw.byok.failed": "The provider of your own key did not answer. Please try again in a moment.",
    "gw.media.off": "Speech and images are not available in this app.",
    "gw.media.long": "This text is too long to read aloud in one go. Please send a shorter part.",
}


class P(HTMLParser):
    def __init__(s):
        super().__init__(convert_charrefs=True)
        s.out, s.stack = {}, []

    def handle_starttag(s, tag, attrs):
        a = dict(attrs)
        if "data-i18n-ph" in a:
            s.out.setdefault(a["data-i18n-ph"], a.get("placeholder", ""))
        if tag in ("br", "img", "input", "meta", "link", "source", "hr"):
            return
        s.stack.append([tag, a.get("data-i18n"), ""])

    def handle_endtag(s, tag):
        while s.stack:
            t, k, txt = s.stack.pop()
            if k and k not in s.out:
                s.out[k] = re.sub(r"\s+", " ", txt).strip()
            if s.stack:
                s.stack[-1][2] += txt
            if t == tag:
                break

    def handle_data(s, d):
        if s.stack:
            s.stack[-1][2] += d


def collect():
    keys = {}
    files = [f"{ROOT}/static/{n}.html" for n in ("index", "playground", "admin")] + sorted(glob.glob(f"{ROOT}/static/pages/*.html"))
    for f in files:
        p = P(); p.feed(open(f, encoding="utf-8").read())
        for k, v in p.out.items():
            keys.setdefault(k, v)
    for k, v in EXTRA.items():
        keys.setdefault(k, v)
    return keys


def main():
    en = collect()
    json.dump(en, open(f"{ROOT}/static/i18n/en.json", "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    print(len(en), "keys")
    for f in sorted(glob.glob(f"{ROOT}/static/i18n/*.json")):
        d = json.load(open(f, encoding="utf-8"))
        miss = [k for k in en if k not in d]
        extra = [k for k in d if k not in en]
        if miss or extra:
            print(os.path.basename(f), "missing", len(miss), miss[:8], "extra", extra[:8])


if __name__ == "__main__":
    main()
