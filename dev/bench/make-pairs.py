#!/usr/bin/env python3
"""Write before/after UI mock-up pairs with an exact, machine-derived truth.

Each pair is ONE template (string.Template, placeholders written ${key}),
a `before` dict and an `after` dict made as dict(before, key=value, ...).
The two documents differ only through the dict, so diffing the dicts gives
the exact list of what changed. A hand-written `meta` table names each key
the way a person would point at it, and hand-written `decisions` group the
changed keys into the design intentions behind the pair.

Run:  python3 make-pairs.py        (writes ./pairs/)
Python 3.9, standard library only. Literal dollar signs in templates are $$.
"""
import json
import os
import re
import string
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "pairs")

FONT = ('-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, '
        'Helvetica, Arial, sans-serif')


def page(title, width, css, body, bg="#f6f7f9"):
    """A complete document. css and body may hold ${placeholders}."""
    return (
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n"
        "<title>" + title + "</title>\n<style>\n"
        "*{box-sizing:border-box}\n"
        "html,body{margin:0;padding:0}\n"
        "body{font-family:" + FONT + ";color:#1f2430;background:" + bg + ";"
        "-webkit-font-smoothing:antialiased;width:" + str(width) + "px}\n"
        + css.strip() + "\n</style>\n</head>\n<body>\n" + body.strip() + "\n</body>\n</html>\n"
    )


PAIRS = []


def pair(**kw):
    PAIRS.append(kw)


# ---------------------------------------------------------------- 1 dashboard
_dash_bars = "".join('<span style="height:%d%%"></span>' % h for h in
                     (38, 52, 44, 61, 57, 70, 64, 78, 72, 85, 80, 92))
_dash_rows = [
    ("#f4b183", "Mara Lindqvist approved invoice 2041", "2m ago"),
    ("#9fc5e8", "Ravi Okafor added 3 seats to Northwind", "18m ago"),
    ("#b6d7a8", "Payout of 4,820.00 sent to Juniper Co.", "1h ago"),
    ("#d5a6bd", "Elena Brandt changed the billing email", "3h ago"),
    ("#ffe599", "Trial started for Larkspur Studio", "5h ago"),
]
pair(
    name="dashboard", split="tune", width=1100,
    summary="Revenue becomes the headline tile, the chart gets more presence, "
            "and Reports is renamed Insights; activity timestamps fade along the way.",
    template=page("Ledgerly - Overview", 1100, """
.app{width:1100px;display:grid;grid-template-columns:208px 892px;min-height:720px}
.side{background:${sidebar_bg};border-right:1px solid #e6e8ec;padding:20px 14px}
.brand{display:flex;align-items:center;gap:10px;font-weight:650;font-size:15px;margin:0 8px 24px}
.logo{width:26px;height:26px;border-radius:7px;background:#4f6bed}
.nav a{display:flex;align-items:center;gap:10px;padding:8px 10px;border-radius:8px;color:#4a5263;text-decoration:none;font-size:14px;margin-bottom:2px}
.nav a.on{background:#eef1fd;color:#2f45c5;font-weight:600}
.ico{width:14px;height:14px;border-radius:4px;background:currentColor;opacity:.35;flex:none}
.main{padding:24px 28px}
.top{display:flex;justify-content:space-between;align-items:center;margin-bottom:20px}
h1{font-size:22px;margin:0;font-weight:650}
.search{width:240px;height:34px;border:1px solid #dfe2e8;border-radius:8px;background:#fff;color:#9aa1ae;font-size:13px;display:flex;align-items:center;padding:0 12px}
.tiles{display:grid;grid-template-columns:repeat(3,1fr);gap:16px;margin-bottom:20px}
.tile{background:#fff;border:1px solid #e6e8ec;border-radius:12px;padding:16px 18px}
.tile .k{font-size:13px;color:#6b7280}
.tile .v{font-size:28px;font-weight:650;margin:6px 0 4px}
.tile .d{font-size:12px;color:#12805c}
.tile--hero{background:#1f2a5c;border-color:#1f2a5c;color:#fff}
.tile--hero .k{color:#c5cbf0}
.tile--hero .d{color:#8ee0bd}
.panels{display:grid;grid-template-columns:500px 1fr;gap:16px}
.card{background:#fff;border:1px solid #e6e8ec;border-radius:12px;padding:16px 18px}
.card h2{font-size:14px;margin:0 0 14px;font-weight:600;display:flex;justify-content:space-between;align-items:center;height:22px}
.range{font-size:12px;font-weight:500;color:#4a5263;border:1px solid #dfe2e8;border-radius:6px;padding:2px 8px}
.chart{height:${chart_height};display:flex;align-items:flex-end;gap:${chart_gap};border-bottom:1px solid #e6e8ec}
.chart span{flex:1;background:${chart_bar_color};border-radius:4px 4px 0 0}
.axis{display:flex;justify-content:space-between;font-size:11px;color:#9aa1ae;margin-top:6px}
.act{list-style:none;margin:0;padding:0}
.act li{display:flex;gap:10px;align-items:center;padding:10px 0;border-top:1px solid #f0f1f4;font-size:13px;line-height:1.35}
.act li:first-child{border-top:0;padding-top:0}
.av{width:28px;height:28px;border-radius:50%;flex:none}
.act .t{margin-left:auto;font-size:12px;color:${activity_time_color};white-space:nowrap;padding-left:8px}
""", """
<div class="app">
  <aside class="side">
    <div class="brand"><span class="logo"></span>Ledgerly</div>
    <nav class="nav">
      <a class="on" href="#"><span class="ico"></span>Overview</a>
      <a href="#"><span class="ico"></span>Customers</a>
      <a href="#"><span class="ico"></span>Invoices</a>
      <a href="#"><span class="ico"></span>${nav_reports_label}</a>
      <a href="#"><span class="ico"></span>Payouts</a>
      <a href="#"><span class="ico"></span>Settings</a>
    </nav>
  </aside>
  <main class="main">
    <div class="top"><h1>Overview</h1><div class="search">Search customers or invoices</div></div>
    <section class="tiles">
      <div class="${tile_users_class}"><div class="k">Active users</div><div class="v">2,418</div><div class="d">+6.2% vs last month</div></div>
      <div class="${tile_revenue_class}"><div class="k">Monthly revenue</div><div class="v">48,210</div><div class="d">+11.4% vs last month</div></div>
      <div class="tile"><div class="k">Open invoices</div><div class="v">37</div><div class="d">5 due this week</div></div>
    </section>
    <section class="panels">
      <div class="card">
        <h2>Revenue by month${chart_range}</h2>
        <div class="chart">""" + _dash_bars + """</div>
        <div class="axis"><span>Jan</span><span>Apr</span><span>Jul</span><span>Oct</span><span>Dec</span></div>
      </div>
      <div class="card">
        <h2>Recent activity</h2>
        <ul class="act">
""" + "\n".join('          <li><span class="av" style="background:%s"></span><span>%s</span><span class="t">%s</span></li>' % r for r in _dash_rows) + """
        </ul>
      </div>
    </section>
  </main>
</div>
"""),
    before=dict(
        sidebar_bg="#ffffff",
        nav_reports_label="Reports",
        tile_users_class="tile tile--hero",
        tile_revenue_class="tile",
        chart_range="",
        chart_height="160px",
        chart_gap="12px",
        chart_bar_color="#c7cdd8",
        activity_time_color="#8a91a0",
    ),
    changes=dict(
        sidebar_bg="#f9fafb",
        nav_reports_label="Insights",
        tile_users_class="tile",
        tile_revenue_class="tile tile--hero",
        chart_range='<span class="range">Last 12 months</span>',
        chart_height="200px",
        chart_gap="8px",
        chart_bar_color="#4f6bed",
        activity_time_color="#c3c7cf",
    ),
    meta=dict(
        sidebar_bg=("Sidebar background", "the side navigation panel", "background", True),
        nav_reports_label=("Nav item label", "the fourth item in the side nav", "text", False),
        tile_users_class=("Active users tile emphasis", "the first stat tile, Active users", "state", False),
        tile_revenue_class=("Monthly revenue tile emphasis", "the second stat tile, Monthly revenue", "state", False),
        chart_range=("Range label on chart", "the top right of the Revenue by month card", "added", False),
        chart_height=("Chart height", "the bar chart", "height", False),
        chart_gap=("Gap between chart bars", "the bars in the chart", "gap", True),
        chart_bar_color=("Chart bar colour", "the bars in the chart", "background", False),
        activity_time_color=("Timestamp colour", "the times at the right of each activity row", "colour", True),
    ),
    decisions=[
        dict(id="d1", say="Reports is renamed Insights, and the sidebar sits on a faint grey so it reads as chrome",
             keys=["nav_reports_label", "sidebar_bg"]),
        dict(id="d2", say="Revenue becomes the headline number: the dark emphasis moves from Active users to Monthly revenue",
             keys=["tile_users_class", "tile_revenue_class"]),
        dict(id="d3", say="The chart gets more presence: taller, in the brand blue, bars closer together, with its range labelled",
             keys=["chart_height", "chart_gap", "chart_bar_color", "chart_range"]),
        dict(id="d4", say="Activity timestamps fade to a grey that is likely too faint to read", suspicious=True,
             keys=["activity_time_color"]),
    ],
)

# -------------------------------------------------------------------- 2 table
_tbl_rows = [
    ("INV-2041", "Northwind Bakery", "Mara L.", "paid", "Paid", "1,240.00"),
    ("INV-2042", "Juniper &amp; Co.", "Ravi O.", "pending", "Pending", "860.50"),
    ("INV-2043", "Larkspur Studio", "Elena B.", "overdue", "Overdue", "3,105.00"),
    ("INV-2044", "Fenwick Outdoor", "Mara L.", "paid", "Paid", "412.75"),
    ("INV-2045", "Oakline Dental", "Tomas R.", "draft", "Draft", "98.00"),
    ("INV-2046", "Harbourside Books", "Ravi O.", "pending", "Pending", "2,330.00"),
]
pair(
    name="table", split="tune", width=760,
    summary="The invoices table gets leaner: the Owner column goes, rows tighten, "
            "amounts right-align, Customer becomes Client, and Pending turns blue.",
    template=page("Invoices", 760, """
.wrap{width:760px;padding:24px}
h1{font-size:18px;margin:0 0 14px;font-weight:650}
.tbl{background:#fff;border:1px solid #e6e8ec;border-radius:10px;overflow:hidden}
table{width:100%;border-collapse:collapse}
th{text-align:left;font-size:12px;color:#6b7280;font-weight:600;padding:10px 14px;background:#f9fafb;border-bottom:1px solid #e6e8ec;white-space:nowrap}
td{padding:${cell_pad_y} 14px;font-size:14px;border-bottom:1px solid #f0f1f4;white-space:nowrap}
tr:last-child td{border-bottom:0}
.c-id{color:#4a5263;font-variant-numeric:tabular-nums}
.c-owner{display:${owner_display}}
.c-amt{text-align:${amount_align};font-variant-numeric:tabular-nums}
.pill{display:inline-block;font-size:12px;font-weight:600;padding:2px 9px;border-radius:999px}
.paid{background:#e6f6ee;color:#12805c}
.pending{background:${pending_bg};color:${pending_fg}}
.overdue{background:#fdeceb;color:#b42318}
.draft{background:#f0f1f4;color:#4a5263}
""", """
<div class="wrap">
  <h1>Invoices</h1>
  <div class="tbl">
    <table>
      <thead><tr><th>Invoice</th><th>${head_customer}</th><th class="c-owner">Owner</th><th>Status</th><th class="c-amt">Amount (USD)</th></tr></thead>
      <tbody>
""" + "\n".join('        <tr><td class="c-id">%s</td><td>%s</td><td class="c-owner">%s</td><td><span class="pill %s">%s</span></td><td class="c-amt">%s</td></tr>' % r for r in _tbl_rows) + """
      </tbody>
    </table>
  </div>
</div>
"""),
    before=dict(
        head_customer="Customer",
        owner_display="table-cell",
        cell_pad_y="14px",
        amount_align="left",
        pending_bg="#fff4d6",
        pending_fg="#8a5a00",
    ),
    changes=dict(
        head_customer="Client",
        owner_display="none",
        cell_pad_y="8px",
        amount_align="right",
        pending_bg="#e8f0ff",
        pending_fg="#2952cc",
    ),
    meta=dict(
        head_customer=("Second column header", "the header of the second column", "text", False),
        owner_display=("Owner column", "the third column, Owner", "removed", False),
        cell_pad_y=("Row height (cell vertical padding)", "every row in the table", "padding", False),
        amount_align=("Amount alignment", "the Amount column, header and figures", "alignment", False),
        pending_bg=("Pending pill background", "the two Pending status pills", "background", False),
        pending_fg=("Pending pill text colour", "the two Pending status pills", "colour", False),
    ),
    decisions=[
        dict(id="d1", say="The table gets leaner: the Owner column goes and rows tighten up",
             keys=["owner_display", "cell_pad_y"]),
        dict(id="d2", say="Customer is renamed Client", keys=["head_customer"]),
        dict(id="d3", say="Amounts right-align so the figures line up by place value", keys=["amount_align"]),
        dict(id="d4", say="Pending turns from amber to blue, so it now reads as informational rather than needing attention",
             suspicious=True, keys=["pending_bg", "pending_fg"]),
    ],
)

# ------------------------------------------------------------------ 3 reorder


def _row(label, hint, on):
    return ('<div class="row"><div><div class="lbl">%s</div><div class="hint">%s</div></div>'
            '<span class="sw%s"></span></div>' % (label, hint, " on" if on else ""))


_online = _row("Show when I'm online", "Teammates see a green dot next to your name", True)
_notif = [_row("Email digest", "A summary of mentions and replies, every Monday", True),
          _row("Push notifications", "Alerts on your phone for direct messages", True),
          _row("Sounds", "Play a chime when a message arrives", False)]
_priv = [_row("Read receipts", "Let people know when you have seen their message", True),
         _row("Profile visible to guests", "People outside your workspace can see your profile", False)]
pair(
    name="reorder", split="tune", width=560,
    summary="Privacy moves above Notifications, online status moves into Privacy, "
            "and section titles drop the small caps.",
    template=page("Settings", 560, """
.wrap{width:560px;padding:24px}
h1{font-size:20px;margin:0 0 18px;font-weight:650}
.sections{display:flex;flex-direction:column;gap:20px}
.sec h2{margin:0 0 8px 4px;font-size:${title_size};font-weight:600;color:#6b7280;text-transform:${title_transform};letter-spacing:${title_tracking}}
.box{background:#fff;border:1px solid #e6e8ec;border-radius:12px}
.row{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:14px 16px;border-top:1px solid #f0f1f4}
.row:first-child{border-top:0}
.lbl{font-size:14px;font-weight:500}
.hint{font-size:12px;color:#7b8291;margin-top:2px}
.sw{width:36px;height:20px;border-radius:999px;background:#d4d8df;position:relative;flex:none}
.sw::after{content:"";position:absolute;top:2px;left:2px;width:16px;height:16px;border-radius:50%;background:#fff;box-shadow:0 1px 2px rgba(16,24,40,.2)}
.sw.on{background:${toggle_on}}
.sw.on::after{left:18px}
""", """
<div class="wrap">
  <h1>Settings</h1>
  <div class="sections">
    <section class="sec" style="order:${notif_order}">
      <h2>Notifications</h2>
      <div class="box">
${notif_items}
      </div>
    </section>
    <section class="sec" style="order:${privacy_order}">
      <h2>Privacy</h2>
      <div class="box">
${privacy_items}
      </div>
    </section>
    <section class="sec" style="order:3">
      <h2>Account</h2>
      <div class="box">
        <div class="row"><div><div class="lbl">Email address</div><div class="hint">sam.reyes@example.com</div></div><span class="hint">Change</span></div>
        <div class="row"><div><div class="lbl">Two-step sign-in</div><div class="hint">Use an authenticator app when you sign in</div></div><span class="sw on"></span></div>
      </div>
    </section>
  </div>
</div>
"""),
    before=dict(
        notif_order="1",
        privacy_order="2",
        notif_items="\n".join("        " + r for r in _notif[:2] + [_online] + _notif[2:]),
        privacy_items="\n".join("        " + r for r in _priv),
        title_size="11px",
        title_transform="uppercase",
        title_tracking="0.06em",
        toggle_on="#3b82f6",
    ),
    changes=dict(
        notif_order="2",
        privacy_order="1",
        notif_items="\n".join("        " + r for r in _notif),
        privacy_items="\n".join("        " + r for r in [_online] + _priv),
        title_size="13px",
        title_transform="none",
        title_tracking="0",
    ),
    meta=dict(
        notif_order=("Notifications section position", "the Notifications section", "order", False),
        privacy_order=("Privacy section position", "the Privacy section", "order", False),
        notif_items=("Notifications items", "the rows inside Notifications (Show when I'm online leaves)", "moved", False),
        privacy_items=("Privacy items", "the rows inside Privacy (Show when I'm online arrives first)", "moved", False),
        title_size=("Section title size", "the three section titles", "font size", False),
        title_transform=("Section title case", "the three section titles", "text transform", False),
        title_tracking=("Section title letter spacing", "the three section titles", "letter spacing", True),
    ),
    decisions=[
        dict(id="d1", say="Privacy comes first, above Notifications", keys=["notif_order", "privacy_order"]),
        dict(id="d2", say="Show when I'm online is a privacy choice, so it moves from Notifications into Privacy",
             keys=["notif_items", "privacy_items"]),
        dict(id="d3", say="Section titles drop the small all-caps style for larger sentence case",
             keys=["title_size", "title_transform", "title_tracking"]),
    ],
)

# -------------------------------------------------------------------- 4 theme


def _proj(name, tag, pct, meta, extra_key=""):
    return ('<div class="card"><div class="ch"><span class="tag">%s</span>%s</div>'
            '<h3>%s</h3><div class="meta">%s</div>'
            '<div class="bar"><span style="width:%d%%"></span></div>'
            '<div class="foot"><span>%d%% complete</span><a href="#">Open</a></div></div>'
            % (tag, extra_key, name, meta, pct, pct))


pair(
    name="theme", split="tune", width=720,
    summary="The accent moves from indigo to teal and corners get rounder across the screen; "
            "the main button is reworded, and the Overdue flag quietly disappears.",
    template=page("Projects", 720, """
.wrap{width:720px;padding:24px}
.top{display:flex;align-items:center;justify-content:space-between;margin-bottom:16px}
h1{font-size:20px;margin:0;font-weight:650}
.btn{background:${accent};color:#fff;border:0;border-radius:${base_radius};padding:9px 14px;font-size:14px;font-weight:600;font-family:inherit}
.tabs{display:flex;gap:20px;border-bottom:1px solid #e6e8ec;margin-bottom:16px}
.tabs a{font-size:14px;color:#6b7280;text-decoration:none;padding:8px 0;border-bottom:2px solid transparent;margin-bottom:-1px}
.tabs a.on{color:${accent};border-bottom-color:${accent};font-weight:600}
.notice{background:${accent_soft};color:#1f2430;border-radius:${base_radius};padding:10px 14px;font-size:13px;margin-bottom:16px}
.notice a{color:${accent};font-weight:600;text-decoration:none}
.grid{display:grid;grid-template-columns:1fr 1fr;gap:16px}
.card{background:#fff;border:1px solid #e6e8ec;border-radius:${base_radius};padding:16px}
.ch{display:flex;gap:6px;margin-bottom:10px}
.tag{font-size:11px;font-weight:600;color:${accent};background:${accent_soft};border-radius:999px;padding:2px 8px}
.late{font-size:11px;font-weight:600;color:#b42318;background:#fdeceb;border-radius:999px;padding:2px 8px}
.card h3{font-size:15px;margin:0 0 4px;font-weight:600}
.meta{font-size:12px;color:#7b8291;margin-bottom:12px}
.bar{height:6px;background:#eef0f3;border-radius:999px;overflow:hidden}
.bar span{display:block;height:100%;background:${accent};border-radius:999px}
.foot{display:flex;justify-content:space-between;font-size:12px;color:#6b7280;margin-top:8px}
.foot a{color:${accent};text-decoration:none;font-weight:600}
""", """
<div class="wrap">
  <div class="top"><h1>Projects</h1><button class="btn">${cta_label}</button></div>
  <nav class="tabs"><a class="on" href="#">Active</a><a href="#">Planned</a><a href="#">Archived</a></nav>
  <div class="notice">Weekly check-ins are due Friday. <a href="#">Write yours</a></div>
  <div class="grid">
    """ + _proj("Mobile app refresh", "Design", 64, "Due Nov 28 &middot; 6 people", "${overdue_badge}") + """
    """ + _proj("Billing migration", "Platform", 41, "Due Dec 12 &middot; 4 people") + """
    """ + _proj("Help centre rewrite", "Content", 88, "Due Dec 3 &middot; 3 people") + """
    """ + _proj("Partner onboarding", "Sales", 22, "Due Jan 16 &middot; 5 people") + """
  </div>
</div>
"""),
    before=dict(
        accent="#4f46e5",
        accent_soft="#eef0ff",
        base_radius="6px",
        cta_label="New project",
        overdue_badge='<span class="late">Overdue</span>',
    ),
    changes=dict(
        accent="#0f8b8d",
        accent_soft="#e3f4f4",
        base_radius="12px",
        cta_label="Start a project",
        overdue_badge="",
    ),
    meta=dict(
        accent=("Accent colour", "every accent: the main button, active tab text and underline, notice link, "
                "four category tags, four progress fills, four Open links", "colour", False),
        accent_soft=("Soft accent tint", "the notice strip background and the four category tag backgrounds", "background", False),
        base_radius=("Base corner radius", "the four cards, the main button and the notice strip", "radius", False),
        cta_label=("Main button label", "the button at the top right", "text", False),
        overdue_badge=("Overdue flag", "the red Overdue tag on the Mobile app refresh card", "removed", False),
    ),
    decisions=[
        dict(id="d1", say="The accent moves from indigo to teal everywhere it appears", keys=["accent", "accent_soft"]),
        dict(id="d2", say="Corners get rounder across cards, the button and the notice", keys=["base_radius"]),
        dict(id="d3", say="The main button says Start a project instead of New project", keys=["cta_label"]),
        dict(id="d4", say="The Overdue flag on Mobile app refresh disappears, probably by accident", suspicious=True,
             keys=["overdue_badge"]),
    ],
)

# --------------------------------------------------------------- 5 nudge-copy
pair(
    name="nudge-copy", split="tune", width=520,
    summary="A vague one-line update is rewritten as three specific sentences, "
            "and the attachment and button now say exactly what they are.",
    template=page("Chat", 520, """
.wrap{width:520px;padding:20px}
.thread{background:#fff;border:1px solid #e6e8ec;border-radius:14px;padding:16px}
.msg{display:flex;gap:10px}
.msg + .msg{margin-top:16px}
.av{width:32px;height:32px;border-radius:50%;flex:none}
.who{font-size:13px;font-weight:600}
.who span{font-weight:400;color:#8a91a0;margin-left:6px;font-size:12px}
.text{font-size:14px;line-height:1.5;margin-top:2px;color:#2b3140}
.bubble{background:#f3f4f7;border-radius:4px 12px 12px 12px;padding:8px 12px;display:inline-block}
.att{display:flex;align-items:center;gap:10px;border:1px solid #e6e8ec;border-radius:10px;padding:10px 12px;margin-top:10px;width:320px}
.file{width:30px;height:36px;border-radius:4px;background:#e5484d;position:relative;flex:none}
.file::after{content:"";position:absolute;top:0;right:0;border-width:0 9px 9px 0;border-style:solid;border-color:#fff #fff #f19a9d #f19a9d}
.att b{display:block;font-size:13px;font-weight:600}
.att small{font-size:12px;color:#7b8291}
.actions{display:flex;gap:8px;margin-top:12px}
.btn{font-family:inherit;font-size:13px;font-weight:600;border-radius:8px;padding:7px 12px;border:1px solid #d6d9df;background:#fff;color:#2b3140}
.btn.primary{background:#2b6cb0;border-color:#2b6cb0;color:#fff}
""", """
<div class="wrap">
  <div class="thread">
    <div class="msg">
      <span class="av" style="background:#b6d7a8"></span>
      <div><div class="who">Priya Nair<span>9:41 AM</span></div>
      <div class="text"><span class="bubble">Can you look at the launch plan before tomorrow's sync?</span></div></div>
    </div>
    <div class="msg">
      <span class="av" style="background:#9fc5e8"></span>
      <div><div class="who">Planning assistant<span>9:44 AM</span></div>
      <div class="text">${message_body}</div>
      <div class="att"><span class="file"></span><div><b>${attachment_title}</b><small>${attachment_meta}</small></div></div>
      <div class="actions"><button class="btn primary">${button_label}</button><button class="btn">Not now</button></div>
      </div>
    </div>
  </div>
</div>
"""),
    before=dict(
        message_body="I've gone ahead and taken a look at everything you sent over and made a number of updates "
                     "to the plan that should hopefully address most of the concerns that came up, so let me know "
                     "what you think whenever you get a chance.",
        attachment_title="Updated plan",
        attachment_meta="PDF &middot; 2 pages",
        button_label="Review",
    ),
    changes=dict(
        message_body="I moved the launch review to Thursday at 2pm. Design QA now happens the day before, on "
                     "Wednesday. The contractor budget drops from $12k to $9k.",
        attachment_title="Launch plan v3 &ndash; changes highlighted",
        attachment_meta="PDF &middot; 3 pages",
        button_label="Approve changes",
    ),
    meta=dict(
        message_body=("Assistant message", "the assistant's reply text", "text", False),
        attachment_title=("Attachment title", "the name on the PDF card", "text", False),
        attachment_meta=("Attachment page count", "the small grey line under the PDF name", "text", True),
        button_label=("Primary button label", "the blue button under the attachment", "text", False),
    ),
    decisions=[
        dict(id="d1", say="The vague one-sentence update becomes three short sentences that each state one change",
             keys=["message_body"]),
        dict(id="d2", say="The attachment says which version it is and that changes are highlighted",
             keys=["attachment_title", "attachment_meta"]),
        dict(id="d3", say="The button names the action, Approve changes, instead of a generic Review",
             keys=["button_label"]),
    ],
)

# ------------------------------------------------------------------ 6 subtle
pair(
    name="subtle", split="held-out", width=380,
    summary="Small refinements to a sign-up form: stronger labels, clearer helper text, "
            "a bit more room and a taller button, but the field borders get too faint.",
    template=page("Create account", 380, """
.wrap{width:380px;padding:24px}
.form{background:#fff;border:1px solid #e6e8ec;border-radius:12px;padding:20px;display:flex;flex-direction:column;gap:${field_gap}}
h1{font-size:18px;margin:0;font-weight:650}
.sub{font-size:13px;color:#6b7280;margin:-8px 0 0}
.field label{display:block;font-size:13px;font-weight:${label_weight};margin-bottom:6px;color:#2b3140}
.input{height:38px;border:1px solid ${input_border};border-radius:8px;padding:0 12px;font-size:14px;display:flex;align-items:center;color:#2b3140;background:#fff}
.input.ph{color:#a0a6b1}
.help{font-size:12px;color:${helper_color};margin-top:6px}
.btn{height:${button_height};border:0;border-radius:8px;background:#1f2a5c;color:#fff;font-size:14px;font-weight:600;font-family:inherit;width:100%}
.legal{font-size:11px;color:#8a91a0;text-align:center;margin:0}
""", """
<div class="wrap">
  <div class="form">
    <h1>Create your account</h1>
    <p class="sub">Free for teams of up to five.</p>
    <div class="field"><label>Full name</label><div class="input">Jordan Ellis</div></div>
    <div class="field"><label>Work email</label><div class="input ph">${email_placeholder}</div>
      <div class="help">We'll send a confirmation link to this address.</div></div>
    <div class="field"><label>Password</label><div class="input ph">At least 10 characters</div>
      <div class="help">Use a mix of letters, numbers and symbols.</div></div>
    <button class="btn">Create account</button>
    <p class="legal">By continuing you agree to the Terms and Privacy Policy.</p>
  </div>
</div>
"""),
    before=dict(
        input_border="#d0d5dd",
        label_weight="500",
        field_gap="16px",
        helper_color="#98a2b3",
        email_placeholder="you@example.com",
        button_height="40px",
    ),
    changes=dict(
        input_border="#e4e7ec",
        label_weight="600",
        field_gap="18px",
        helper_color="#858d9d",
        email_placeholder="name@company.example.com",
        button_height="44px",
    ),
    meta=dict(
        input_border=("Input border colour", "the outline of the three text fields", "border colour", True),
        label_weight=("Field label weight", "the three field labels", "font weight", True),
        field_gap=("Gap between form rows", "the spacing between each row of the form", "gap", True),
        helper_color=("Helper text colour", "the grey hints under Work email and Password", "colour", True),
        email_placeholder=("Email placeholder", "the placeholder inside Work email", "text", True),
        button_height=("Button height", "the Create account button", "height", True),
    ),
    decisions=[
        dict(id="d1", say="Field borders get two shades lighter, likely below the 3:1 contrast a field edge needs",
             suspicious=True, keys=["input_border"]),
        dict(id="d2", say="Text reads more clearly: heavier labels, darker helper text, and a placeholder that hints at a work address",
             keys=["label_weight", "helper_color", "email_placeholder"]),
        dict(id="d3", say="A little more room: rows sit slightly further apart and the button is a comfier tap target",
             keys=["field_gap", "button_height"]),
    ],
)

# --------------------------------------------------------- 7 mobile-checkout
pair(
    name="mobile-checkout", split="held-out", width=390,
    summary="Checkout gains a promo code and discount, the pay button docks to the bottom "
            "and names the amount, and the secure-payment line is dropped.",
    template=page("Checkout", 390, """
.phone{width:390px;min-height:780px;display:flex;flex-direction:column;background:#f6f7f9}
.bar{height:52px;display:flex;align-items:center;justify-content:center;font-size:16px;font-weight:600;background:#fff;border-bottom:1px solid #e6e8ec}
.body{padding:16px}
.card{background:#fff;border:1px solid #e6e8ec;border-radius:14px;padding:14px 16px;margin-bottom:12px}
.card h2{font-size:14px;margin:0 0 10px;font-weight:600}
.item{display:flex;gap:12px;align-items:center;padding:8px 0}
.thumb{width:44px;height:44px;border-radius:10px;flex:none}
.item .n{font-size:14px;font-weight:500}
.item .q{font-size:12px;color:#7b8291}
.item .p{margin-left:auto;font-size:14px;font-variant-numeric:tabular-nums}
.line{display:flex;justify-content:space-between;font-size:14px;color:#4a5263;padding:4px 0}
.line.save{color:#12805c}
.line.total{font-size:16px;font-weight:650;color:#1f2430;border-top:1px solid #f0f1f4;margin-top:6px;padding-top:10px}
.promo{display:flex;gap:8px}
.promo .in{flex:1;height:40px;border:1px solid #d0d5dd;border-radius:10px;padding:0 12px;display:flex;align-items:center;font-size:14px;color:#2b3140;font-weight:600;letter-spacing:.04em}
.promo .ap{height:40px;padding:0 14px;border-radius:10px;border:1px solid #d0d5dd;background:#fff;font-family:inherit;font-size:14px;font-weight:600;color:#12805c}
.trust{display:flex;align-items:center;gap:8px;font-size:12px;color:#6b7280;padding:4px 2px}
.lock{width:12px;height:10px;border-radius:2px;background:#8a91a0;position:relative;margin-top:4px}
.lock::before{content:"";position:absolute;left:2px;top:-6px;width:8px;height:8px;border:2px solid #8a91a0;border-bottom:0;border-radius:5px 5px 0 0;box-sizing:border-box}
.cta{${cta_wrap_css}}
.cta button{width:100%;height:50px;border:0;border-radius:12px;background:#1f2a5c;color:#fff;font-size:16px;font-weight:600;font-family:inherit}
""", """
<div class="phone">
  <div class="bar">Checkout</div>
  <div class="body">
    <div class="card">
      <h2>Order summary</h2>
      <div class="item"><span class="thumb" style="background:#e8d5c4"></span><div><div class="n">Linen throw, oat</div><div class="q">Qty 1</div></div><span class="p">$$58.00</span></div>
      <div class="item"><span class="thumb" style="background:#c9d8c5"></span><div><div class="n">Stoneware mug, sage</div><div class="q">Qty 2</div></div><span class="p">$$26.00</span></div>
    </div>
    ${promo_block}
    <div class="card">
      <div class="line"><span>Subtotal</span><span>$$84.00</span></div>
      ${discount_row}
      <div class="line"><span>Shipping</span><span>Free</span></div>
      <div class="line total"><span>Total</span><span>${total_text}</span></div>
    </div>
    ${trust_line}
  </div>
  <div class="cta"><button>${cta_label}</button></div>
</div>
""", bg="#f6f7f9"),
    before=dict(
        promo_block="",
        discount_row="",
        total_text="$84.00",
        trust_line='<div class="trust"><span class="lock"></span>Payments are encrypted and processed securely.</div>',
        cta_wrap_css="margin-top:4px;padding:0 16px 24px",
        cta_label="Continue",
    ),
    changes=dict(
        promo_block='<div class="card"><h2>Promo code</h2><div class="promo"><div class="in">WELCOME10</div>'
                    '<button class="ap">Applied</button></div></div>',
        discount_row='<div class="line save"><span>Promo WELCOME10</span><span>&minus;$8.40</span></div>',
        total_text="$75.60",
        trust_line="",
        cta_wrap_css="margin-top:auto;padding:12px 16px 28px;background:#fff;border-top:1px solid #e6e8ec;"
                     "box-shadow:0 -4px 14px rgba(16,24,40,.06)",
        cta_label="Pay $75.60",
    ),
    meta=dict(
        promo_block=("Promo code card", "a new card under Order summary", "added", False),
        discount_row=("Discount line", "a new green line under Subtotal", "added", False),
        total_text=("Total", "the bold total at the bottom of the price card", "text", False),
        trust_line=("Secure-payment line", "the small padlock line under the price card", "removed", False),
        cta_wrap_css=("Primary button position", "the dark button and the area around it", "position", False),
        cta_label=("Primary button label", "the dark button", "text", False),
    ),
    decisions=[
        dict(id="d1", say="A promo code can be entered, and its discount shows up in the price breakdown and the total",
             keys=["promo_block", "discount_row", "total_text"]),
        dict(id="d2", say="The pay button docks to the bottom of the screen and says exactly what you will pay",
             keys=["cta_wrap_css", "cta_label"]),
        dict(id="d3", say="The reassurance that payments are secure is gone, right where people decide to pay",
             suspicious=True, keys=["trust_line"]),
    ],
)

# ------------------------------------------------------------- 8 empty-state
_illo_inbox = ('<div class="illo"><div style="position:absolute;left:30px;top:44px;width:100px;height:56px;'
               'border:3px solid #9aa4b8;border-top:0;border-radius:0 0 12px 12px;background:#eef1f6"></div>'
               '<div style="position:absolute;left:52px;top:64px;width:56px;height:14px;border-radius:7px;background:#d5dbe6"></div>'
               '<div style="position:absolute;left:58px;top:18px;width:44px;height:30px;border-radius:4px;background:#fff;'
               'border:2px solid #c3cad8"></div></div>')
_illo_search = ('<div class="illo"><div style="position:absolute;left:34px;top:22px;width:70px;height:70px;border-radius:50%;'
                'border:8px solid #6d7cf0;background:#eef0ff"></div>'
                '<div style="position:absolute;left:96px;top:90px;width:40px;height:12px;border-radius:6px;background:#6d7cf0;'
                'transform:rotate(45deg);transform-origin:left center"></div>'
                '<div style="position:absolute;left:132px;top:20px;width:10px;height:10px;border-radius:2px;background:#f5b94c;transform:rotate(45deg)"></div>'
                '<div style="position:absolute;left:20px;top:100px;width:8px;height:8px;border-radius:50%;background:#7cc8a4"></div></div>')
pair(
    name="empty-state", split="held-out", width=640,
    summary="The empty search state gets a fitting illustration, copy that says what to try, "
            "a second way forward, and more breathing room.",
    template=page("No results", 640, """
.wrap{width:640px;padding:24px}
.empty{background:#fff;border:1px solid #e6e8ec;border-radius:16px;padding:${card_pad};display:flex;flex-direction:column;align-items:center;text-align:center;gap:${stack_gap}}
.illo{position:relative;width:160px;height:120px}
h2{font-size:20px;margin:0;font-weight:650}
p{font-size:14px;line-height:1.55;color:#5b6272;margin:0;max-width:420px}
.actions{display:flex;gap:10px}
.btn{font-family:inherit;font-size:14px;font-weight:600;border-radius:9px;padding:9px 16px;border:1px solid #d6d9df;background:#fff;color:#2b3140}
.btn.primary{background:#4f46e5;border-color:#4f46e5;color:#fff}
""", """
<div class="wrap">
  <div class="empty">
    ${illustration}
    <h2>${headline}</h2>
    <p>${body}</p>
    <div class="actions"><button class="btn primary">Clear filters</button>${secondary_action}</div>
  </div>
</div>
"""),
    before=dict(
        illustration=_illo_inbox,
        headline="Nothing here",
        body="There are no items to show right now.",
        secondary_action="",
        card_pad="32px",
        stack_gap="12px",
    ),
    changes=dict(
        illustration=_illo_search,
        headline="No orders match &ldquo;blue ceramic&rdquo;",
        body="Try a shorter search, check the spelling, or clear the Shipped filter to see orders from every status.",
        secondary_action='<button class="btn">Search all orders</button>',
        card_pad="56px 48px",
        stack_gap="20px",
    ),
    meta=dict(
        illustration=("Illustration", "the picture at the top of the card", "image", False),
        headline=("Headline", "the bold line under the picture", "text", False),
        body=("Body text", "the grey paragraph under the headline", "text", False),
        secondary_action=("Secondary button", "a new button beside Clear filters", "added", False),
        card_pad=("Card padding", "the space inside the card around everything", "padding", False),
        stack_gap=("Gap between stacked items", "the spacing between picture, headline, text and buttons", "gap", False),
    ),
    decisions=[
        dict(id="d1", say="The empty-inbox picture becomes a magnifying glass, so it reads as no search results",
             keys=["illustration"]),
        dict(id="d2", say="The headline echoes the search, and the body says exactly what to try next",
             keys=["headline", "body"]),
        dict(id="d3", say="A second way forward: search all orders, beside Clear filters", keys=["secondary_action"]),
        dict(id="d4", say="Everything gets more room to breathe", keys=["card_pad", "stack_gap"]),
    ],
)

# -------------------------------------------------------------- 9 nav-header
pair(
    name="nav-header", split="held-out", width=1000,
    summary="The header reorders and renames its links and gets a solid call to action; "
            "the hero headline gets bigger and bolder, gains a badge, and sits on a soft gradient.",
    template=page("Fieldnote - Notes that write themselves", 1000, """
.site{width:1000px}
header{display:flex;align-items:center;height:68px;padding:0 40px;background:#fff;border-bottom:1px solid #eceef2}
.brand{display:flex;align-items:center;gap:10px;font-weight:700;font-size:17px;margin-right:40px}
.mark{width:24px;height:24px;border-radius:6px;background:#7c3aed}
nav{display:flex;gap:28px}
nav a{font-size:14px;color:#4a5263;text-decoration:none}
.right{margin-left:auto;display:flex;align-items:center;gap:20px}
.signin{font-size:14px;color:#4a5263;text-decoration:none}
.cta{font-size:14px;font-weight:600;text-decoration:none;padding:9px 16px;background:${cta_bg};color:${cta_fg};border:1px solid ${cta_border};border-radius:${cta_radius}}
.hero{background:${hero_bg};padding:72px 40px 80px;text-align:center}
.badge{display:inline-block;font-size:12px;font-weight:600;color:#6d28d9;background:#f1eaff;border:1px solid #e2d4ff;border-radius:999px;padding:4px 12px;margin-bottom:18px}
h1{font-size:${hero_size};font-weight:${hero_weight};line-height:1.12;letter-spacing:-0.02em;margin:0 auto 16px;max-width:760px}
.lede{font-size:18px;line-height:1.55;color:#5b6272;max-width:560px;margin:0 auto 28px}
.hero-actions{display:flex;gap:12px;justify-content:center}
.hb{font-size:15px;font-weight:600;padding:12px 20px;border-radius:10px;text-decoration:none}
.hb.p{background:#1f2430;color:#fff}
.hb.s{background:#fff;color:#1f2430;border:1px solid #d6d9df}
""", """
<div class="site">
  <header>
    <div class="brand"><span class="mark"></span>Fieldnote</div>
    <nav>
      <a href="#" style="order:1">Product</a>
      <a href="#" style="order:${nav_pricing_order}">Pricing</a>
      <a href="#" style="order:${nav_customers_order}">${nav_customers_label}</a>
      <a href="#" style="order:${nav_docs_order}">Docs</a>
    </nav>
    <div class="right"><a class="signin" href="#">Sign in</a><a class="cta" href="#">${cta_label}</a></div>
  </header>
  <section class="hero">
    ${badge}
    <h1>Meeting notes that write themselves</h1>
    <p class="lede">Fieldnote listens to your calls, pulls out decisions and owners, and files them where your team already works.</p>
    <div class="hero-actions"><a class="hb p" href="#">Try it on your next call</a><a class="hb s" href="#">Watch a two-minute demo</a></div>
  </section>
</div>
""", bg="#ffffff"),
    before=dict(
        nav_pricing_order="2",
        nav_customers_order="3",
        nav_docs_order="4",
        nav_customers_label="Customers",
        cta_label="Get started",
        cta_bg="transparent",
        cta_fg="#7c3aed",
        cta_border="#c9b5f7",
        cta_radius="8px",
        hero_bg="#f6f7f9",
        badge="",
        hero_size="40px",
        hero_weight="600",
    ),
    changes=dict(
        nav_pricing_order="3",
        nav_customers_order="4",
        nav_docs_order="2",
        nav_customers_label="Stories",
        cta_label="Start free",
        cta_bg="#7c3aed",
        cta_fg="#ffffff",
        cta_border="#7c3aed",
        cta_radius="999px",
        hero_bg="linear-gradient(180deg, #f5f0ff 0%, #ffffff 100%)",
        badge='<div class="badge">New: summaries in 14 languages</div>',
        hero_size="52px",
        hero_weight="750",
    ),
    meta=dict(
        nav_pricing_order=("Pricing link position", "the Pricing link in the header", "order", False),
        nav_customers_order=("Customers link position", "the Customers link in the header", "order", False),
        nav_docs_order=("Docs link position", "the Docs link in the header", "order", False),
        nav_customers_label=("Customers link label", "the Customers link in the header", "text", False),
        cta_label=("Header button label", "the button at the top right", "text", False),
        cta_bg=("Header button fill", "the button at the top right", "background", False),
        cta_fg=("Header button text colour", "the button at the top right", "colour", False),
        cta_border=("Header button border", "the button at the top right", "border colour", False),
        cta_radius=("Header button corners", "the button at the top right", "radius", False),
        hero_bg=("Hero background", "the big area behind the headline", "background", True),
        badge=("Announcement badge", "a new pill above the headline", "added", False),
        hero_size=("Headline size", "the big headline", "font size", False),
        hero_weight=("Headline weight", "the big headline", "font weight", False),
    ),
    decisions=[
        dict(id="d1", say="Docs moves up next to Product, and Customers is renamed Stories and moves to the end",
             keys=["nav_pricing_order", "nav_customers_order", "nav_docs_order", "nav_customers_label"]),
        dict(id="d2", say="The header button becomes a solid purple pill that says Start free",
             keys=["cta_label", "cta_bg", "cta_fg", "cta_border", "cta_radius"]),
        dict(id="d3", say="The hero gets louder: a bigger, bolder headline with a news badge above it",
             keys=["badge", "hero_size", "hero_weight"]),
        dict(id="d4", say="The flat grey hero background becomes a soft purple-to-white gradient", keys=["hero_bg"]),
    ],
)


# ===================================================================== build
PLACEHOLDER = re.compile(r"\$\{([a-z_][a-z0-9_]*)\}")


def fail(name, msg):
    sys.exit("make-pairs: %s: %s" % (name, msg))


def build(p):
    name = p["name"]
    tmpl = string.Template(p["template"])
    before = p["before"]
    after = dict(before, **p["changes"])
    if set(after) != set(before):
        fail(name, "after has keys before lacks: %s" % sorted(set(after) - set(before)))
    used = set(PLACEHOLDER.findall(p["template"]))
    if used != set(before):
        fail(name, "placeholders and dict disagree: unused %s, undefined %s"
             % (sorted(set(before) - used), sorted(used - set(before))))
    before_html = tmpl.substitute(before)
    after_html = tmpl.substitute(after)

    changed = [k for k in before if before[k] != after[k]]
    if not changed:
        fail(name, "no changes")
    owner = {}
    for d in p["decisions"]:
        for k in d["keys"]:
            if k not in changed:
                fail(name, "decision %s names %r, which did not change" % (d["id"], k))
            if k in owner:
                fail(name, "key %r is in decisions %s and %s" % (k, owner[k], d["id"]))
            owner[k] = d["id"]
    for k in changed:
        if k not in p["meta"]:
            fail(name, "changed key %r has no meta entry" % k)
        if k not in owner:
            fail(name, "changed key %r belongs to no decision" % k)
    extra_meta = set(p["meta"]) - set(changed)
    if extra_meta:
        fail(name, "meta for keys that did not change: %s" % sorted(extra_meta))

    changes = []
    for k in changed:
        what, element, prop, subtle = p["meta"][k]
        changes.append(dict(key=k, what=what, element=element, property=prop,
                            before=before[k], after=after[k], decision=owner[k],
                            subtle=subtle, occurrences=p["template"].count("${%s}" % k)))
    decisions = []
    for d in p["decisions"]:
        out = dict(id=d["id"], say=d["say"], keys=d["keys"])
        if d.get("suspicious"):
            out["suspicious"] = True
        decisions.append(out)
    truth = dict(name=name, split=p["split"], width=p["width"], summary=p["summary"],
                 decisions=decisions, changes=changes)

    d = os.path.join(OUT, name)
    os.makedirs(d, exist_ok=True)
    for fn, html in (("before.html", before_html), ("after.html", after_html)):
        with open(os.path.join(d, fn), "w", encoding="utf-8") as f:
            f.write(html)
    with open(os.path.join(d, "truth.json"), "w", encoding="utf-8") as f:
        json.dump(truth, f, indent=2, ensure_ascii=False)
        f.write("\n")
    return truth


def check(t):
    """Read back what was written and assert it is sound."""
    name = t["name"]
    d = os.path.join(OUT, name)
    files = [os.path.join(d, f) for f in ("before.html", "after.html", "truth.json")]
    for f in files:
        assert os.path.isfile(f), "%s: missing %s" % (name, f)
    with open(files[0], encoding="utf-8") as f:
        b = f.read()
    with open(files[1], encoding="utf-8") as f:
        a = f.read()
    assert a != b, "%s: before and after are identical" % name
    for html in (a, b):
        assert html.startswith("<!DOCTYPE html>") and html.rstrip().endswith("</html>"), name
        assert "${" not in html, "%s: unfilled placeholder" % name
        low = html.lower()
        for bad in ("<script", "<link", "<img", "url(", "@import", "http://", "https://"):
            assert bad not in low, "%s: external or scripted content %r" % (name, bad)
    with open(files[2], encoding="utf-8") as f:
        truth = json.load(f)
    ids = {x["id"] for x in truth["decisions"]}
    assert 2 <= len(ids) <= 4, "%s: %d decisions" % (name, len(ids))
    assert 3 <= len(truth["changes"]) <= 14, "%s: %d changes" % (name, len(truth["changes"]))
    for c in truth["changes"]:
        assert c["decision"] in ids, "%s: change %s has no decision" % (name, c["key"])
        assert c["before"] != c["after"], name
        assert c["occurrences"] >= 1, name
    for x in truth["decisions"]:
        assert x["keys"], "%s: empty decision %s" % (name, x["id"])
    assert truth["split"] in ("tune", "held-out"), name
    if name == "dashboard":
        assert 8 <= len(truth["changes"]) <= 12, "dashboard needs 8 to 12 changes"
    return truth


def main():
    names = [p["name"] for p in PAIRS]
    assert len(names) == len(set(names)) == 9, names
    index = []
    for p in PAIRS:

        t = check(build(p))
        index.append(dict(name=t["name"], split=t["split"], width=t["width"],
                          changes=len(t["changes"]), decisions=len(t["decisions"])))
    splits = [x["split"] for x in index]
    assert splits.count("tune") == 5 and splits.count("held-out") == 4, splits
    assert sum(1 for p in PAIRS if any(d.get("suspicious") for d in p["decisions"])) >= 3
    with open(os.path.join(OUT, "index.json"), "w", encoding="utf-8") as f:
        json.dump(index, f, indent=2)
        f.write("\n")
    for x in index:
        print("%-16s %-9s %5dpx  %2d changes  %d decisions"
              % (x["name"], x["split"], x["width"], x["changes"], x["decisions"]))


if __name__ == "__main__":
    main()
