#!/usr/bin/env python3
"""Generate sigRelay project statistics as JSON, Markdown, and static HTML.

This is intentionally dependency-light. It uses `tokei` for language/line counts
and small repo-specific scanners for git, tasks, tests, TODOs, and largest files.
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import subprocess
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from lib import sizes
from lib.sizes import is_test_path

REPO_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_OUTPUT_DIR = REPO_ROOT / "docs" / "stats"

TOKEI_EXCLUDES = [
    ".git",
    ".stfolder",
    "node_modules",
    "build",
    ".dart_tool",
    "target",
    "dist",
    "coverage",
    ".gradle",
    "ephemeral",
    "docs/stats",
    ".spacetime-data",
    ".spacetime-runtime-data",
    ".spacetime-config",
    ".spacetime-root",
    ".spacetime-cache",
    ".home",
]

SCAN_EXCLUDED_DIRS = {
    ".git",
    ".stfolder",
    "node_modules",
    "build",
    ".dart_tool",
    "target",
    "dist",
    "coverage",
    ".gradle",
    "ephemeral",
    ".spacetime-data",
    ".spacetime-runtime-data",
    ".spacetime-config",
    ".spacetime-root",
    ".spacetime-cache",
    ".home",
}

TEXT_SUFFIXES = {
    ".dart",
    ".rs",
    ".ts",
    ".js",
    ".mjs",
    ".c",
    ".cc",
    ".cpp",
    ".h",
    ".hpp",
    ".kt",
    ".swift",
    ".sh",
    ".ps1",
    ".md",
    ".yaml",
    ".yml",
    ".json",
    ".toml",
    ".xml",
    ".html",
    ".css",
    ".txt",
}

TASK_STATUS_RE = re.compile(r"^- \*\*Status:\*\*\s*(.+?)\s*$", re.MULTILINE)
TASK_ID_RE = re.compile(r"^(m\d+(?:\.\d+)?(?:-[a-z0-9]+)?)", re.IGNORECASE)
TODO_RE = re.compile(r"\b(TODO|FIXME|HACK|XXX)\b", re.IGNORECASE)


def run(cmd: list[str], *, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        cmd,
        cwd=REPO_ROOT,
        check=check,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )


def git_text(args: list[str], default: str = "") -> str:
    try:
        return run(["git", *args]).stdout.strip()
    except (subprocess.CalledProcessError, FileNotFoundError):
        return default


def collect_git() -> dict[str, Any]:
    # Ignore generated report outputs so running the stats script does not make
    # the dashboard immediately report its own generated files as repo dirt.
    status_short = git_text(["status", "--short", "--", ".", ":!docs/stats"])
    branch = git_text(["branch", "--show-current"], default="(unknown)")
    return {
        "branch": branch,
        "commit": git_text(["rev-parse", "--short", "HEAD"], default="unknown"),
        "commit_full": git_text(["rev-parse", "HEAD"], default="unknown"),
        "commit_subject": git_text(["log", "-1", "--pretty=%s"], default="unknown"),
        "dirty": bool(status_short),
        "status_short": status_short.splitlines(),
        "tracked_commits": int(git_text(["rev-list", "--count", "HEAD"], default="0") or 0),
    }


def collect_tokei() -> dict[str, Any]:
    cmd = ["tokei", "--output", "json"]
    for pattern in TOKEI_EXCLUDES:
        cmd.extend(["--exclude", pattern])
    cmd.append(".")
    try:
        raw = run(cmd).stdout
    except FileNotFoundError as exc:
        raise SystemExit("tokei is not installed. Install with: brew install tokei") from exc
    data = json.loads(raw)
    languages = []
    for name, stats in data.items():
        if name == "Total":
            continue
        languages.append(
            {
                "name": name,
                "code": stats.get("code", 0),
                "comments": stats.get("comments", 0),
                "blanks": stats.get("blanks", 0),
                "files": len(stats.get("reports", [])),
            }
        )
    languages.sort(key=lambda item: item["code"] + item["comments"], reverse=True)
    total = data.get("Total", {})
    return {
        "total": {
            "code": total.get("code", 0),
            "comments": total.get("comments", 0),
            "blanks": total.get("blanks", 0),
            "lines": total.get("code", 0) + total.get("comments", 0) + total.get("blanks", 0),
        },
        "languages": languages,
    }


def iter_files() -> list[Path]:
    files: list[Path] = []
    for root, dirs, names in os.walk(REPO_ROOT):
        dirs[:] = [d for d in dirs if d not in SCAN_EXCLUDED_DIRS]
        root_path = Path(root)
        for name in names:
            path = root_path / name
            rel = path.relative_to(REPO_ROOT)
            if rel.parts[:2] == ("docs", "stats"):
                continue
            if any(part in SCAN_EXCLUDED_DIRS for part in rel.parts):
                continue
            files.append(path)
    return files


def collect_tasks(files: list[Path]) -> dict[str, Any]:
    active_dir = REPO_ROOT / "project" / "tasks"
    archive_dir = active_dir / "archive"
    statuses: Counter[str] = Counter()
    milestones: Counter[str] = Counter()
    active_tasks = []
    archived_count = 0

    for path in files:
        if path.suffix != ".md" or active_dir not in path.parents:
            continue
        rel = path.relative_to(REPO_ROOT).as_posix()
        is_archived = archive_dir in path.parents
        if is_archived:
            archived_count += 1
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        match = TASK_STATUS_RE.search(text)
        status = match.group(1).strip().lower() if match else "unknown"
        statuses[status] += 1
        id_match = TASK_ID_RE.match(path.stem)
        if id_match:
            milestone = id_match.group(1).split("-")[0].upper()
            milestones[milestone] += 1
        if not is_archived:
            active_tasks.append({"path": rel, "status": status, "name": path.stem})

    active_statuses = Counter(task["status"] for task in active_tasks)
    return {
        "active_count": len(active_tasks),
        "archived_count": archived_count,
        "status_counts_all": dict(statuses.most_common()),
        "status_counts_active": dict(active_statuses.most_common()),
        "milestone_counts": dict(sorted(milestones.items())),
        "active_tasks": sorted(active_tasks, key=lambda item: item["name"]),
    }


def collect_tests(files: list[Path]) -> dict[str, Any]:
    tests_by_kind: Counter[str] = Counter()
    test_files = []
    exemptions = sizes.load_exemptions()
    for path in files:
        rel = path.relative_to(REPO_ROOT).as_posix()
        name = path.name.lower()
        if (is_test_path(rel) and not sizes._exempt(rel, exemptions)
                and sizes.language(rel, path.read_bytes())):
            kind = path.suffix.lstrip(".") or "unknown"
            if name.endswith("_test.dart"):
                kind = "dart"
            elif name.endswith(".test.ts"):
                kind = "typescript"
            elif name.endswith("_test.mjs"):
                kind = "javascript"
            elif path.suffix == ".rs":
                kind = "rust"
            tests_by_kind[kind] += 1
            test_files.append(rel)
    return {"count": len(test_files), "by_kind": dict(tests_by_kind.most_common()), "files": sorted(test_files)}


def classify_file(rel: str) -> str:
    if is_test_path(rel):
        return "tests"
    if rel.endswith(".md") or rel.startswith(("docs/", "project/")):
        return "docs/tasks"
    if any(part in rel for part in ["/generated_", "/ephemeral/", "/.gradle/"]):
        return "generated"
    return "source"


def collect_file_categories(files: list[Path]) -> dict[str, Any]:
    categories: dict[str, dict[str, int]] = {}
    suffixes: Counter[str] = Counter()
    for path in files:
        rel = path.relative_to(REPO_ROOT).as_posix()
        category = classify_file(rel)
        bucket = categories.setdefault(category, {"files": 0, "bytes": 0})
        bucket["files"] += 1
        try:
            bucket["bytes"] += path.stat().st_size
        except OSError:
            pass
        suffix = path.suffix.lower() or "(none)"
        suffixes[suffix] += 1
    return {"categories": categories, "suffix_counts": dict(suffixes.most_common(12))}


def collect_todos_and_sizes(files: list[Path]) -> dict[str, Any]:
    todo_counts: Counter[str] = Counter()
    todo_files: Counter[str] = Counter()
    largest = []
    for path in files:
        rel = path.relative_to(REPO_ROOT).as_posix()
        try:
            size = path.stat().st_size
        except OSError:
            continue
        largest.append({"path": rel, "bytes": size})
        if path.suffix.lower() not in TEXT_SUFFIXES or size > 1_000_000:
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        matches = [m.group(1).upper() for m in TODO_RE.finditer(text)]
        if matches:
            todo_counts.update(matches)
            todo_files[rel] += len(matches)
    largest.sort(key=lambda item: item["bytes"], reverse=True)
    return {
        "markers": dict(todo_counts.most_common()),
        "total_markers": sum(todo_counts.values()),
        "top_marker_files": [{"path": path, "count": count} for path, count in todo_files.most_common(10)],
        "largest_files": largest[:10],
    }


def collect_stats() -> dict[str, Any]:
    files = iter_files()
    now = datetime.now(timezone.utc).replace(microsecond=0).isoformat()
    return {
        "project": "sigRelay",
        "generated_at": now,
        "repo_root": str(REPO_ROOT),
        "git": collect_git(),
        "tokei": collect_tokei(),
        "tasks": collect_tasks(files),
        "tests": collect_tests(files),
        "files": collect_file_categories(files),
        "todos": collect_todos_and_sizes(files),
    }


def fmt_num(value: int) -> str:
    return f"{value:,}"


def fmt_bytes(value: int) -> str:
    units = ["B", "KiB", "MiB", "GiB"]
    size = float(value)
    for unit in units:
        if size < 1024 or unit == units[-1]:
            return f"{size:.1f} {unit}" if unit != "B" else f"{value} B"
        size /= 1024
    return f"{value} B"


def render_markdown(stats: dict[str, Any]) -> str:
    total = stats["tokei"]["total"]
    git = stats["git"]
    tasks = stats["tasks"]
    tests = stats["tests"]
    todos = stats["todos"]
    lines = [
        "# sigRelay Stats",
        "",
        f"Generated: `{stats['generated_at']}`",
        "",
        "## Repo",
        "",
        f"- Branch: `{git['branch']}`",
        f"- Commit: `{git['commit']}` — {git['commit_subject']}",
        f"- Status: {'dirty' if git['dirty'] else 'clean'}",
        f"- Commit count: {fmt_num(git['tracked_commits'])}",
        "",
        "## Line Counts",
        "",
        f"- Total lines: {fmt_num(total['lines'])}",
        f"- Code: {fmt_num(total['code'])}",
        f"- Comments/docs: {fmt_num(total['comments'])}",
        f"- Blank: {fmt_num(total['blanks'])}",
        "",
        "| Language | Files | Code | Comments | Blank |",
        "|---|---:|---:|---:|---:|",
    ]
    for lang in stats["tokei"]["languages"][:15]:
        lines.append(
            f"| {lang['name']} | {fmt_num(lang['files'])} | {fmt_num(lang['code'])} | {fmt_num(lang['comments'])} | {fmt_num(lang['blanks'])} |"
        )
    lines.extend(
        [
            "",
            "## Tasks",
            "",
            f"- Active task files: {fmt_num(tasks['active_count'])}",
            f"- Archived task files: {fmt_num(tasks['archived_count'])}",
            "",
            "### Active statuses",
            "",
        ]
    )
    for status, count in tasks["status_counts_active"].items():
        lines.append(f"- {status}: {fmt_num(count)}")
    lines.extend(["", "### Milestones", ""])
    for milestone, count in tasks["milestone_counts"].items():
        lines.append(f"- {milestone}: {fmt_num(count)}")
    lines.extend(
        [
            "",
            "## Tests and Markers",
            "",
            f"- Test files: {fmt_num(tests['count'])}",
            f"- TODO/FIXME/HACK/XXX markers: {fmt_num(todos['total_markers'])}",
            "",
            "### Test files by kind",
            "",
        ]
    )
    for kind, count in tests["by_kind"].items():
        lines.append(f"- {kind}: {fmt_num(count)}")
    lines.extend(["", "### Marker counts", ""])
    for marker, count in todos["markers"].items():
        lines.append(f"- {marker}: {fmt_num(count)}")
    lines.extend(["", "## Largest Files", ""])
    for item in todos["largest_files"]:
        lines.append(f"- `{item['path']}` — {fmt_bytes(item['bytes'])}")
    lines.append("")
    return "\n".join(lines)


def render_bar(width_pct: float) -> str:
    return f'<div class="bar"><span style="width:{width_pct:.2f}%"></span></div>'


def pct(part: int, whole: int) -> float:
    return (part / whole * 100) if whole else 0.0


def render_pill(label: str, value: int) -> str:
    return f'<span class="pill"><span>{html.escape(label)}</span><strong>{fmt_num(value)}</strong></span>'


def render_language_rows(languages: list[dict[str, Any]]) -> str:
    max_lang = max((lang["code"] + lang["comments"] for lang in languages), default=1)
    lang_rows = []
    for lang in languages[:15]:
        amount = lang["code"] + lang["comments"]
        pct_width = amount / max_lang * 100
        lang_rows.append(
            "<tr>"
            f"<td>{html.escape(lang['name'])}</td>"
            f"<td>{fmt_num(lang['files'])}</td>"
            f"<td>{fmt_num(lang['code'])}</td>"
            f"<td>{fmt_num(lang['comments'])}</td>"
            f"<td>{fmt_num(lang['blanks'])}</td>"
            f"<td>{render_bar(pct_width)}</td>"
            "</tr>"
        )
    return "".join(lang_rows)


def render_status_pills(tasks: dict[str, Any]) -> str:
    status_order = ["planned", "ready", "in-progress", "in progress", "blocked", "done", "completed"]
    active_statuses = tasks["status_counts_active"]
    status_items = []
    seen = set()
    for status in status_order:
        if status in active_statuses:
            seen.add(status)
            status_items.append(render_pill(status, active_statuses[status]))
    for status, count in active_statuses.items():
        if status not in seen:
            status_items.append(render_pill(status, count))
    return "".join(status_items)


def render_active_task_rows(tasks: dict[str, Any]) -> str:
    return "".join(
        "<tr class=\"task-row\" "
        f"data-status=\"{html.escape(task['status'])}\" "
        f"data-search=\"{html.escape((task['name'] + ' ' + task['path']).lower())}\">"
        f"<td><code>{html.escape(task['name'])}</code></td>"
        f"<td><span class=\"status\">{html.escape(task['status'])}</span></td>"
        f"<td>{html.escape(task['path'])}</td>"
        "</tr>"
        for task in tasks["active_tasks"]
    )


def render_styles() -> str:
    return """    :root { color-scheme: dark; --bg:#080b12; --panel:#111827; --panel2:#0f172a; --muted:#94a3b8; --text:#e5edf8; --line:#253044; --accent:#38bdf8; --accent2:#a78bfa; --good:#34d399; --warn:#fbbf24; --bad:#fb7185; }
    * { box-sizing: border-box; }
    body { margin: 0; font: 15px/1.5 ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; background: radial-gradient(circle at 8% 0%, #18345d 0, transparent 34%), radial-gradient(circle at 92% 4%, #3b1d60 0, transparent 30%), var(--bg); color: var(--text); }
    main { max-width: 1180px; margin: 0 auto; padding: 34px 18px 52px; }
    header { display: grid; gap: 22px; grid-template-columns: 1.4fr .6fr; align-items: end; margin-bottom: 24px; }
    h1 { margin: 12px 0 14px; font-size: clamp(2.2rem, 6vw, 5rem); letter-spacing: -0.07em; line-height: 1.02; }
    h2 { margin: 0 0 14px; font-size: 1.05rem; color: #f8fafc; }
    h3 { margin: 18px 0 8px; font-size: .95rem; color: var(--muted); text-transform: uppercase; letter-spacing: .08em; }
    .muted { color: var(--muted); }
    .meta-top { margin-bottom: 6px; }
    .meta-bottom { margin-top: 8px; }
    .hero-card, .panel { background: linear-gradient(180deg, color-mix(in srgb, var(--panel), white 2%), color-mix(in srgb, var(--panel2), transparent 8%)); border: 1px solid var(--line); border-radius: 20px; box-shadow: 0 24px 70px rgb(0 0 0 / 28%); }
    .hero-card { padding: 18px; }
    .grid { display: grid; gap: 16px; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); }
    .panel { padding: 18px; }
    .metric { font-size: 2.2rem; font-weight: 850; letter-spacing: -0.05em; }
    .label { color: var(--muted); font-size: .9rem; }
    .ok { color: var(--good); } .warn { color: var(--warn); } .bad { color: var(--bad); }
    .wide { grid-column: 1 / -1; }
    .split { display: grid; gap: 16px; grid-template-columns: minmax(260px, .65fr) minmax(320px, 1.35fr); }
    .donut-wrap { display:flex; align-items:center; gap: 18px; }
    .donut { width: 132px; height: 132px; flex: 0 0 auto; border-radius: 50%; background: conic-gradient(var(--accent) 0 var(--code), var(--accent2) var(--code) var(--comments), #334155 var(--comments) 100%); position: relative; box-shadow: inset 0 0 0 1px #ffffff1a; }
    .donut::after { content:""; position:absolute; inset:18px; border-radius:50%; background: var(--panel); border:1px solid var(--line); }
    .legend { display:grid; gap: 7px; }
    .legend div { display:flex; gap:8px; align-items:center; color:var(--muted); }
    .swatch { width:10px; height:10px; border-radius:999px; background:var(--accent); }
    .swatch.docs { background:var(--accent2); } .swatch.blank { background:#334155; }
    .pillrow { display:flex; flex-wrap:wrap; gap:8px; }
    .pill { display:inline-flex; gap:8px; align-items:center; padding: 7px 10px; border:1px solid var(--line); border-radius:999px; background:#0b1220; color:var(--muted); }
    .pill strong { color:var(--text); }
    .mini-grid { display:grid; grid-template-columns: repeat(auto-fit, minmax(105px, 1fr)); gap:10px; }
    .mini { border:1px solid var(--line); background:#0b1220; border-radius:14px; padding:10px; display:grid; gap:2px; }
    .mini span { color:var(--muted); } .mini strong { font-size:1.25rem; } .mini em { color:var(--muted); font-style:normal; font-size:.82rem; }
    table { width: 100%; border-collapse: collapse; }
    th, td { padding: 10px 8px; border-bottom: 1px solid var(--line); text-align: right; vertical-align: middle; }
    th:first-child, td:first-child { text-align: left; }
    th { color: var(--muted); font-weight: 650; font-size:.82rem; text-transform:uppercase; letter-spacing:.04em; }
    .bar { width: 100%; min-width: 120px; height: 9px; background: #1e293b; border-radius: 999px; overflow: hidden; }
    .bar span { display: block; height: 100%; background: linear-gradient(90deg, var(--accent), var(--accent2)); border-radius: inherit; }
    ul.statlist { list-style: none; padding: 0; margin: 0; }
    ul.statlist li { display: flex; justify-content: space-between; gap: 12px; padding: 8px 0; border-bottom: 1px solid var(--line); }
    code { color: #7dd3fc; overflow-wrap: anywhere; }
    .status { padding: 4px 8px; border-radius:999px; background:#1e293b; color:#cbd5e1; }
    .controls { display:flex; flex-wrap:wrap; gap:10px; margin: 0 0 12px; }
    input, select { background:#0b1220; border:1px solid var(--line); color:var(--text); border-radius:12px; padding:10px 12px; }
    input { min-width: min(360px, 100%); flex:1; }
    details { border:1px solid var(--line); border-radius:14px; padding:10px 12px; background:#0b1220; }
    summary { cursor:pointer; color:var(--muted); }
    footer { margin-top: 20px; color: var(--muted); font-size: .85rem; }
    @media (max-width: 820px) { header, .split { grid-template-columns: 1fr; } th:nth-child(4), td:nth-child(4), th:nth-child(5), td:nth-child(5) { display:none; } }
"""


def render_task_filter_script() -> str:
    return """  const search = document.getElementById('taskSearch');
  const status = document.getElementById('statusFilter');
  const rows = Array.from(document.querySelectorAll('.task-row'));
  function filterRows() {
    const q = (search.value || '').toLowerCase();
    const s = status.value;
    for (const row of rows) {
      const matchesText = row.dataset.search.includes(q);
      const matchesStatus = !s || row.dataset.status === s;
      row.style.display = matchesText && matchesStatus ? '' : 'none';
    }
  }
  search.addEventListener('input', filterRows);
  status.addEventListener('change', filterRows);
"""


def render_header(stats: dict[str, Any]) -> str:
    total = stats["tokei"]["total"]
    git = stats["git"]
    tasks = stats["tasks"]
    tests = stats["tests"]
    dirty_class = "warn" if git["dirty"] else "ok"
    dirty_text = "dirty" if git["dirty"] else "clean"
    return f"""  <header>
    <div>
      <div class="muted meta-top">Generated {html.escape(stats['generated_at'])}</div>
      <h1>sigRelay Stats</h1>
      <div class="muted meta-bottom">Branch <code>{html.escape(git['branch'])}</code> · commit <code>{html.escape(git['commit'])}</code> · <span class="{dirty_class}">{dirty_text}</span></div>
    </div>
    <div class="hero-card">
      <strong>{html.escape(git['commit_subject'])}</strong>
      <div class="muted">{fmt_num(git['tracked_commits'])} commits tracked</div>
    </div>
  </header>

  <section class="grid">
    <div class="panel"><div class="metric">{fmt_num(total['lines'])}</div><div class="label">total lines</div></div>
    <div class="panel"><div class="metric">{fmt_num(total['code'])}</div><div class="label">code lines</div></div>
    <div class="panel"><div class="metric">{fmt_num(tasks['active_count'])}</div><div class="label">active task files</div></div>
    <div class="panel"><div class="metric">{fmt_num(tests['count'])}</div><div class="label">test files</div></div>
  </section>

"""


def render_line_mix(stats: dict[str, Any]) -> str:
    total = stats["tokei"]["total"]
    categories = stats.get("files", {}).get("categories", {})
    code_pct = pct(total["code"], total["lines"])
    comments_pct = pct(total["comments"], total["lines"])
    blank_pct = pct(total["blanks"], total["lines"])
    donut_style = (
        f"--code:{code_pct:.2f}%;"
        f"--comments:{code_pct + comments_pct:.2f}%;"
    )

    category_items = "".join(
        f'<div class="mini"><span>{html.escape(name)}</span><strong>{fmt_num(values["files"])} files</strong><em>{fmt_bytes(values["bytes"])}</em></div>'
        for name, values in sorted(categories.items(), key=lambda item: item[1]["bytes"], reverse=True)
    )

    return f"""  <section class="split" style="margin-top:16px">
    <div class="panel">
      <h2>Line mix</h2>
      <div class="donut-wrap">
        <div class="donut" style="{donut_style}" aria-label="Line mix donut"></div>
        <div class="legend">
          <div><span class="swatch"></span> Code {code_pct:.1f}%</div>
          <div><span class="swatch docs"></span> Comments/docs {comments_pct:.1f}%</div>
          <div><span class="swatch blank"></span> Blank {blank_pct:.1f}%</div>
        </div>
      </div>
    </div>
    <div class="panel">
      <h2>File categories</h2>
      <div class="mini-grid">{category_items}</div>
    </div>
  </section>

"""


def render_summary_panels(stats: dict[str, Any]) -> str:
    tasks = stats["tasks"]
    tests = stats["tests"]
    todos = stats["todos"]
    lang_rows = render_language_rows(stats["tokei"]["languages"])
    task_items = render_status_pills(tasks)
    milestone_items = "".join(
        f'<div class="mini"><span>{html.escape(milestone)}</span><strong>{fmt_num(count)}</strong></div>'
        for milestone, count in tasks["milestone_counts"].items()
    )

    marker_items = "".join(
        render_pill(marker, count) for marker, count in todos["markers"].items()
    ) or render_pill("none", 0)

    marker_file_items = "".join(
        f"<li><code>{html.escape(item['path'])}</code><span>{fmt_num(item['count'])}</span></li>"
        for item in todos["top_marker_files"]
    ) or "<li><span>No marker files found</span><span>0</span></li>"

    test_items = "".join(
        render_pill(kind, count) for kind, count in tests["by_kind"].items()
    )

    return f"""    <div class="panel wide">
      <h2>Languages</h2>
      <table><thead><tr><th>Language</th><th>Files</th><th>Code</th><th>Comments</th><th>Blank</th><th>Relative size</th></tr></thead><tbody>{lang_rows}</tbody></table>
    </div>
    <div class="panel">
      <h2>Active task statuses</h2>
      <div class="pillrow">{task_items}</div>
      <h3>Milestones</h3>
      <div class="mini-grid">{milestone_items}</div>
    </div>
    <div class="panel">
      <h2>Tests</h2>
      <div class="pillrow">{test_items}</div>
    </div>
    <div class="panel">
      <h2>TODO/FIXME markers</h2>
      <div class="pillrow">{marker_items}</div>
      <h3>Top marker files</h3>
      <ul class="statlist">{marker_file_items}</ul>
    </div>
"""


def render_task_table(tasks: dict[str, Any]) -> str:
    active_statuses = tasks["status_counts_active"]
    active_task_rows = render_active_task_rows(tasks)
    return f"""    <div class="panel wide">
      <h2>Active tasks</h2>
      <div class="controls">
        <input id="taskSearch" type="search" placeholder="Filter tasks by id or path…">
        <select id="statusFilter"><option value="">All statuses</option>{''.join(f'<option value="{html.escape(status)}">{html.escape(status)}</option>' for status in active_statuses)}</select>
      </div>
      <table><thead><tr><th>Task</th><th>Status</th><th>Path</th></tr></thead><tbody id="taskRows">{active_task_rows}</tbody></table>
    </div>
"""


def render_git_and_files(stats: dict[str, Any]) -> str:
    git = stats["git"]
    todos = stats["todos"]
    largest_items = "".join(
        f"<li><code>{html.escape(item['path'])}</code><span>{fmt_bytes(item['bytes'])}</span></li>"
        for item in todos["largest_files"]
    )

    status_lines = "".join(f"<li><code>{html.escape(line)}</code></li>" for line in git["status_short"][:12])
    if not status_lines:
        status_lines = "<li>Working tree clean, somehow.</li>"
    return f"""    <div class="panel wide">
      <h2>Largest files</h2>
      <ul class="statlist">{largest_items}</ul>
    </div>
    <div class="panel wide">
      <details>
        <summary>Git status details</summary>
        <ul>{status_lines}</ul>
      </details>
    </div>
"""


def render_detail_panels(stats: dict[str, Any]) -> str:
    return f"""  <section class="grid" style="margin-top:16px">
{render_summary_panels(stats)}{render_task_table(stats["tasks"])}{render_git_and_files(stats)}  </section>

"""


def render_html(stats: dict[str, Any]) -> str:
    return f"""<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>sigRelay Stats</title>
  <style>
{render_styles()}  </style>
</head>
<body>
<main>
{render_header(stats)}{render_line_mix(stats)}{render_detail_panels(stats)}  <footer>Static dashboard generated by <code>scripts/stats.sh</code>. No containers were harmed; several charts were lightly intimidated.</footer>
</main>
<script>
{render_task_filter_script()}</script>
</body>
</html>
"""


def write_outputs(stats: dict[str, Any], output_dir: Path) -> None:
    output_dir.mkdir(parents=True, exist_ok=True)
    (output_dir / "latest.json").write_text(json.dumps(stats, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    (output_dir / "latest.md").write_text(render_markdown(stats), encoding="utf-8")
    (output_dir / "latest.html").write_text(render_html(stats), encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate sigRelay stats reports")
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    parser.add_argument("--print-summary", action="store_true")
    args = parser.parse_args()

    stats = collect_stats()
    write_outputs(stats, args.output_dir)
    if args.print_summary:
        total = stats["tokei"]["total"]
        print(f"Generated stats in {args.output_dir.relative_to(REPO_ROOT)}")
        print(f"Lines: {fmt_num(total['lines'])} total / {fmt_num(total['code'])} code")
        print(f"Tests: {fmt_num(stats['tests']['count'])} files")
        print(f"Tasks: {fmt_num(stats['tasks']['active_count'])} active / {fmt_num(stats['tasks']['archived_count'])} archived")


if __name__ == "__main__":
    main()
