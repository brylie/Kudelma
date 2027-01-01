"""An original vector drawing of the open piano for the playable lid."""

import math
import random


def grand(dot):
    """Draw the grand's plate, bridge and crossed string courses."""
    figures = [
        """<svg viewBox="0 0 1000 380" aria-hidden="true" focusable="false" id="harp" preserveAspectRatio="xMaxYMid slice" xmlns="http://www.w3.org/2000/svg">
<defs>
 <linearGradient id="oak" x2="0.15" y2="1"><stop stop-color="#68502c"/><stop offset=".36" stop-color="#926634"/><stop offset="1" stop-color="#48321d"/></linearGradient>
 <linearGradient id="frame" x2=".28" y2="1"><stop stop-color="#a0672a"/><stop offset=".15" stop-color="#755027"/><stop offset=".53" stop-color="#c99447"/><stop offset=".83" stop-color="#805325"/><stop offset="1" stop-color="#55351e"/></linearGradient>
 <linearGradient id="beam" x2="1" y2="0"><stop stop-color="#3c2012"/><stop offset=".07" stop-color="#8f6935"/><stop offset=".16" stop-color="#efc979"/><stop offset=".23" stop-color="#aa773a"/><stop offset=".44" stop-color="#cd934e"/><stop offset=".68" stop-color="#a26c37"/><stop offset=".86" stop-color="#6e4221"/><stop offset=".94" stop-color="#3a2416"/><stop offset="1" stop-color="#2a1b0e"/></linearGradient>
 <linearGradient id="wire" x2=".07" y2="1"><stop stop-color="#30251c"/><stop offset=".18" stop-color="#ffe4a3"/><stop offset=".38" stop-color="#ab7745"/><stop offset=".56" stop-color="#ffe09e"/><stop offset=".76" stop-color="#946139"/><stop offset=".93" stop-color="#fff5c3"/><stop offset="1" stop-color="#4f3218"/></linearGradient>
 <linearGradient id="bass" x2=".38" y2="1"><stop stop-color="#8b4e23"/><stop offset=".26" stop-color="#ffbf6b"/><stop offset=".49" stop-color="#cb7636"/><stop offset=".67" stop-color="#ffe6aa"/><stop offset=".78" stop-color="#aa561b"/><stop offset="1" stop-color="#e39145"/></linearGradient>
 <linearGradient id="rim"><stop stop-color="#120c09"/><stop offset=".46" stop-color="#412718"/><stop offset=".89" stop-color="#91613b"/><stop offset="1" stop-color="#332118"/></linearGradient>
 <radialGradient id="nickel" cx=".28" cy=".2" r=".75"><stop stop-color="#eee0bf"/><stop offset=".38" stop-color="#ba9968"/><stop offset=".6" stop-color="#70604c"/><stop offset=".9" stop-color="#392715"/><stop offset="1" stop-color="#e6c07b"/></radialGradient>
 <radialGradient id="beamlight" cx=".51" cy=".53" r=".58"><stop stop-color="#ffeeb8" stop-opacity=".21"/><stop offset=".53" stop-color="#95602d" stop-opacity=".02"/><stop offset="1" stop-color="#0b0806" stop-opacity=".88"/></radialGradient>
 <g id="pin"><circle r="5.6" cy=".9" fill="#190d07"/><circle r="5" fill="url(#nickel)"/><rect x="-2.6" y="-2.6" width="5.2" height="5.2" rx=".8" fill="#61503f" stroke="#e1cf9d" stroke-width=".58"/><path d="M-2.2 .1H2.2" stroke="#17100a" stroke-width="1"/></g>
 <filter id="shadow" x="-80%" y="-70%" width="260%" height="260%"><feDropShadow dx="-6" dy="13" stdDeviation="7" flood-color="#080403" flood-opacity=".82"/></filter>
 <pattern id="grain" width="40" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(-27)"><path d="M0 1H40M0 6H40M0 9H40" stroke="#b48548" stroke-width=".66"/><path d="M0 2H40M0 5H40" stroke="#462f20" stroke-width=".61"/></pattern>
</defs>
<rect width="1000" height="380" fill="#160e08"/>
<path d="M0 380V0H775Q803 52 932 63L1017 267V390Z" fill="url(#oak)"/>
<rect width="1000" height="380" fill="url(#grain)" opacity=".54"/>
<g fill="none" stroke="#422712" opacity=".8"><path d="M-105 271L488 -15M18 380L844 -12M287 380L1031 32M582 380L1017 174" stroke-width="4"/><path d="M-100 270L493 -16M23 381L849 -11M293 382L1035 32M593 379L1017 178" stroke="#c1854d" stroke-width="1"/></g>
<path d="M-100 231Q152 -8 461 1T810 61Q960 121 1035 211L1050 -30H-10Z" fill="#28190f" filter="url(#shadow)"/>
<path d="M30 157Q197 20 422 35T736 29T1060 171L1040 -20H-5Z" fill="url(#frame)" stroke="#623c21" stroke-width="4"/>
<path d="M94 150Q212 2 445 38C562 63 751 -22 858 68Q897 91 1030 178" fill="none" stroke="#242219" stroke-width="28"/>
<path d="M94 146Q212 -2 445 34C562 59 751 -26 858 64Q897 87 1030 174" fill="none" stroke="#c5974e" stroke-width="14"/>
<path d="M94 145Q212 -3 445 33C562 58 751 -27 858 63Q897 86 1030 173" fill="none" stroke="#fddc97" stroke-width="1"/>
<path d="M55 399Q190 302 450 303Q721 290 946 202L975 237Q713 327 455 331Q207 347 55 418Z" fill="url(#rim)" filter="url(#shadow)"/>
<path d="M50 398Q196 313 459 313Q715 301 954 214" fill="none" stroke="#e6ba73" stroke-width="2.5"/>
<path d="M57 406Q209 323 446 321Q744 300 946 226" fill="none" stroke="#1b100b" stroke-width="4.3"/>
<g opacity=".6"><path d="M428 62Q624 93 844 101L914 392H321Z" fill="#210f04" opacity=".36"/></g>"""
    ]
    # Strings are actual paths. Each course can be lit separately.
    bass = []
    groups = []
    for k in range(88):
        a = k / 87
        x = 189 + 679 * a
        y = 18 + 12 * math.sin(5.5 * a) + 84 * max(0, (a - 0.72) / 0.28) ** 1.85 + 1.6 * math.cos(12 * a)
        w = 1.13 if k < 25 else (0.90 if k < 53 else 0.79)
        x0 = -321 + 1320 * a
        y0 = 398
        pos = 1 if k < 13 else 2 if k < 33 else 3
        paths = ""
        for j in range(pos):
            gap = j - 0.5 * (pos - 1)
            paths += f"M{x0 + 3.73 * gap:.1f} {y0}L{x + 1.96 * gap:.1f} {y:.1f}"
        groups.append(f'<path d="{paths}" stroke="url(#wire)" stroke-width="{w}"/>')
        bass.append(f'<path id="wire{k + 21}" d="{paths}"/>')
    figures.append('<g fill="none" opacity=".91">' + "".join(groups) + "</g>")
    figures.append(
        """<path fill="none" stroke="#4e2d0b" stroke-width="3" d="M202 356Q411 316 527 313Q742 296 950 215"/>"""
    )
    for j in range(32):
        a = j / 31
        x = 319 + 605 * a
        y = 330 - 30 * a - 82 * a**2.5
        figures.append(dot(x, y, 0.76))
    figures.append(
        """<g fill="none" stroke="#ffce72" stroke-linecap="round" stroke-width="2.7" id="stringLights">"""
        + "".join(bass)
        + """</g>
 <g filter="url(#shadow)"><path d="M138 401L569 -50H601L228 405Z" fill="url(#frame)" stroke="#694322" stroke-width="4"/><path d="M164 397L576 -32" stroke="#e6b15e" stroke-width="10"/><path d="M183 399L583 -28" stroke="#895322" stroke-width="18"/><path d="M186 395L585 -28" stroke="#f8d393" stroke-width="2.6"/></g>
<g filter="url(#shadow)"><path d="M488 404Q541 240 699 -28L749 -26Q598 238 571 401Z" fill="url(#frame)" stroke="#4e321c" stroke-width="2"/>
<path d="M503 407Q556 238 706 -26" fill="none" stroke="#e6b564" stroke-width="12"/><path d="M500 405Q553 233 705 -28" fill="none" stroke="#ffdf95" stroke-width="2.3"/>
<path d="M528 404Q575 240 717 -26" stroke="#925320" stroke-width="22" fill="none"/><path d="M521 405Q568 239 714 -27" stroke="#f3b568" fill="none" stroke-width="3"/>
<path d="M568 404Q607 238 744 -20" stroke="#5e371a" fill="none" stroke-width="9"/></g>"""
    )
    for i in range(32):
        x = 205 + 9.21 * i
        y = 411
        x2 = 558 + 6.78 * i
        y2 = -20
        for j in range(1 if i < 9 else 2):
            dx = j * 3.48
            figures.append(
                f'<path d="M{x + dx:.1f} {y}L{x2 + dx:.1f} {y2}" stroke="#391e0f" stroke-width="4"/><path d="M{x + dx + 0.6:.1f} {y}L{x2 + dx + 0.6:.1f} {y2}" stroke="url(#bass)" stroke-width="2.35"/>'
            )
    figures.append("""<g filter="url(#shadow)"><path d="M735 -32Q761 38 855 50Q989 67 980 188Q946 303 827 419H1050V-30Z" fill="#3c2412" stroke="#28160a" stroke-width="12"/>
 <path d="M735 -48Q754 27 855 41Q989 58 980 177Q943 296 825 410H1050V-48Z" fill="url(#frame)" stroke="#e4b265" stroke-width="7"/>
 <path d="M773 -24Q783 13 869 26Q1030 57 998 191Q946 333 848 412" fill="none" stroke="#603b21" stroke-width="9"/>
 <path d="M781 -24Q791 9 874 20Q1040 54 1004 192Q950 338 855 412" fill="none" stroke="#f1c47b" stroke-width="3"/>
 <path d="M855 -44Q863 18 1050 47L1050 -30Z" fill="#23180f"/></g>""")
    for i in range(14):
        x = 806 + 12.3 * i
        y = 9 + 0.0016 * (x - 804) ** 2
        figures.append(dot(x, y, 1.02))
    for i in range(14):
        figures.append(dot(313 + 13.8 * i, 14 + 5 * math.sin(i * 0.27)))
    for x, y, s in [
        (934, 355, 2.13),
        (977, 280, 2.1),
        (569, 316, 1.63),
        (656, 98, 1.29),
        (307, 251, 1.5),
    ]:
        figures.append(dot(x, y, s))
    figures.append(
        """<path fill="#130f0a" d="M858 422Q973 314 1024 157V400Z"/><rect width="1000" height="380" fill="url(#beamlight)"/></svg>"""
    )
    return "".join(figures)


def pair():
    """Both cabinets share the same definitions for metal and tuning pins."""
    rotation = random.Random(74101)

    def dot(x, y, size=1):
        """Give each tuning pin a repeatable angle."""
        angle = rotation.randrange(180)
        return (
            f'<use href="#pin" transform="translate({x:.2f} {y:.2f}) '
            f'scale({size:.2f}) rotate({angle})"/>'
        )

    original = grand(dot).replace("</defs>", '</defs><g id="grandCase">').split("</svg>")[0] + "</g>"
    figures = [
        original,
        """<g id="uprightCase">
 <defs>
 <linearGradient id="uprightWalnut" x1="0" x2=".87" y2=".24"><stop stop-color="#38190c"/><stop offset=".35" stop-color="#9d6034"/><stop offset=".67" stop-color="#6b391c"/><stop offset="1" stop-color="#362013"/></linearGradient>
 <linearGradient id="goldRail" x2="0" y2="1"><stop stop-color="#3b2411"/><stop offset=".17" stop-color="#936039"/><stop offset=".49" stop-color="#ca9750"/><stop offset=".85" stop-color="#704626"/><stop offset=".93" stop-color="#bc7f38"/><stop offset="1" stop-color="#4f2e21"/></linearGradient>
 <linearGradient id="strip" x2=".1" y2="1"><stop stop-color="#310807"/><stop offset=".5" stop-color="#9e2931"/><stop offset=".85" stop-color="#67171c"/><stop offset="1" stop-color="#2a0808"/></linearGradient>
 <linearGradient id="capo" x2=".02" y2="1"><stop stop-color="#b17f50"/><stop offset=".16" stop-color="#ffeabb"/><stop offset=".29" stop-color="#b18c60"/><stop offset=".76" stop-color="#5a3822"/><stop offset="1" stop-color="#2b1408"/></linearGradient>
 <pattern id="veneer" width="17" height="46" patternTransform="rotate(18)" patternUnits="userSpaceOnUse"><path d="M1 0v46M6 0v46M13 0v46" stroke="#ffce80" stroke-width=".7" opacity=".17"/><path d="M4 0v46m5 0V0m7 0v46" stroke="#240d05" stroke-width="1.4" opacity=".36"/></pattern>
 </defs>
 <rect width="1000" height="380" fill="url(#uprightWalnut)"/>
 <rect width="1000" height="380" fill="url(#veneer)" opacity=".7"/>
 <g transform="translate(-13 3) rotate(-6 612 178)">
 <path d="M-50 248h1100M-50 407h1100" fill="none" stroke="#ffbb65" opacity=".35" stroke-width="4"/>
 <path d="M-50 242h1100M-50 403h1100" fill="none" stroke="#241107" opacity=".78" stroke-width="8"/>
 <g filter="url(#shadow)"><path d="M0 -104H1100V165H0Z" fill="url(#goldRail)"/><path d="M0 166H1100" fill="none" stroke="#432716" stroke-width="9"/></g>
 <path d="M0 139H1080v14H0Z" fill="url(#strip)"/><path d="M0 156H1100v7H0Z" fill="url(#capo)"/>""",
    ]
    overlay = []
    for i in range(88):
        x = 26 + i * 10.35 + (26 if i >= 32 else 0) + (32 if i >= 54 else 0) + (29 if i >= 75 else 0)
        wires = 1 if i < 9 else 2 if i < 30 else 3
        step = 10 + (1000 - x) * 0.093 if i >= 32 else 239 - i * 1.6
        paths = ""
        for j in range(wires):
            y = 74 + j * 22 + (i % 2) * 8
            top = x + (j - 0.8) * 3.1
            end = top + step
            paths += f"M{top:.1f} {y}V160L{end:.1f} 470"
            figures.append(dot(top, y, 0.79))
        tint = "bass" if i < 32 else "wire"
        thick = 2.14 if i < 32 else 0.99
        figures.append(
            f'<path d="{paths}" fill="none" stroke="#210c03" transform="translate(2 2)" stroke-width="{thick + 0.45:.2f}" opacity=".57"/>'
        )
        figures.append(f'<path d="{paths}" fill="none" stroke="url(#{tint})" stroke-width="{thick}"/>')
        overlay.append(f'<path id="up{i + 21}" d="{paths}"/>')
    figures.append(
        '<g id="upLights" fill="none" stroke="#ffdd99" stroke-linecap="round" stroke-width="2.4">'
        + "".join(overlay)
        + "</g>"
    )
    for x, w, slant in [(354, 29, 20), (610, 32, -14), (835, 36, 7), (995, 39, -9)]:
        figures.append(
            f'<g transform="translate({x} 0) skewX({slant})"><rect y="-20" width="{w}" height="500" rx="6" fill="url(#beam)" filter="url(#shadow)"/><path fill="none" d="M5 -20V470" stroke="#fff0bd" stroke-width="1" opacity=".71"/>'
            + dot(w * 0.5, 108, 1.42)
            + dot(w * 0.5, 354, 1.35)
            + "</g>"
        )
    figures.append("""<path d="M-12 13H1120v42H-12Z" fill="url(#goldRail)" filter="url(#shadow)"/><path d="M0 49h1120" stroke="#ffce83" stroke-width="2"/>
 <path d="M490 340Q764 358 1144 285" fill="none" stroke="#180e0d" stroke-width="42" filter="url(#shadow)"/><path d="M490 333Q764 351 1144 278" stroke="#955e35" stroke-width="30" fill="none"/><path d="M490 325Q764 343 1144 270" stroke="#e8b472" stroke-width="3" fill="none"/>""")
    for i in range(34):
        x = 524 + 16 * i
        y = 339 - 0.000184 * (x - 591) ** 2
        figures.append(dot(x, y, 0.76))
    figures.append("""</g><rect width="1000" height="380" fill="url(#beamlight)"/></g></svg>""")
    return "".join(figures)
