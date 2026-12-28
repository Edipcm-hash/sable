#!/usr/bin/env python3
"""Rewrite relative Markdown links in release notes to absolute tag URLs.

GitHub renders a release body as if it were a README at the repository root, so
links written relative to `release-notes/` (for example
`[Türkçe](RELEASE_NOTES_v2.6.0.md)` or `../docs/STATUS.en.md`) resolve to the
repository root and 404 on the release page. The same files render correctly in
the repository because GitHub resolves links relative to the file's directory.

This helper reads a release-notes file from the repository, resolves every relative
Markdown link/image against that file's directory, and rewrites it to
`https://github.com/<repo>/blob/<tag>/<path>` (or `/raw/<tag>/<path>` for images).
The output is a release body suitable for `gh release create --notes-file` or
`gh release edit --notes-file`.

Usage (from the repository root):

    python scripts/fix_release_body.py \
        --notes-file release-notes/RELEASE_NOTES_v2.6.0.en.md \
        --tag v2.6.0 --output target/release-body-v2.6.0.md

    gh release edit v2.6.0 --repo Edipcm-hash/sable \
        --notes-file target/release-body-v2.6.0.md

Absolute URLs, anchors and mailto/data links are left unchanged. The notes file in
the repository is not modified; only the generated release body uses absolute URLs.
"""

import argparse
import posixpath
import re
import sys
from pathlib import Path

LINK_RE = re.compile(r'(!?)\[([^\]]*)\]\(([^)\s]+)(\s+"[^"]*")?\)')
SKIP_PREFIXES = ("http://", "https://", "mailto:", "#", "data:")


def repo_relative(notes_file: Path) -> str:
    """Return the notes file path relative to the repository root, POSIX style."""
    try:
        return notes_file.resolve().relative_to(Path.cwd().resolve()).as_posix()
    except ValueError:
        return notes_file.as_posix()


def rewrite(text: str, notes_rel: str, tag: str, repo: str, ref: str) -> str:
    base = posixpath.dirname(notes_rel)

    def repl(match: re.Match) -> str:
        bang, label, target, title = (
            match.group(1),
            match.group(2),
            match.group(3),
            match.group(4) or "",
        )
        if target.startswith(SKIP_PREFIXES):
            return match.group(0)
        path, sep, anchor = target.partition("#")
        if path.startswith("/"):
            resolved = path.lstrip("/")
        else:
            resolved = posixpath.normpath(posixpath.join(base, path))
        kind = "raw" if bang else "blob"
        url = f"https://github.com/{repo}/{kind}/{ref}/{resolved}"
        if sep:
            url += "#" + anchor
        return f"{bang}[{label}]({url}{title})"

    return LINK_RE.sub(repl, text)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--notes-file", required=True, help="release notes Markdown in the repository")
    ap.add_argument("--tag", required=True, help="release tag, e.g. v2.6.0")
    ap.add_argument("--repo", default="Edipcm-hash/sable")
    ap.add_argument("--ref", default=None, help="git ref used in URLs (default: the tag)")
    ap.add_argument("--output", help="write the body here instead of stdout")
    args = ap.parse_args()

    notes = Path(args.notes_file)
    if not notes.is_file():
        print(f"error: notes file not found: {notes}", file=sys.stderr)
        return 1
    body = rewrite(
        notes.read_text(encoding="utf-8"),
        repo_relative(notes),
        args.tag,
        args.repo,
        args.ref or args.tag,
    )
    if args.output:
        out = Path(args.output)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(body, encoding="utf-8", newline="")
        print(f"wrote {out}")
    else:
        sys.stdout.write(body)
        sys.stdout.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main())
