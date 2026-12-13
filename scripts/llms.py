#!/usr/bin/env python3
"""Writes docs/llms.txt and docs/llms-full.txt from the Markdown under docs/.

llms.txt follows https://llmstxt.org: a title, a summary, then one section per part of the docs with
each page's link and its first sentence. llms-full.txt is every page in the same order, one after
another, so a model can read all of Rusty's docs at once.

usage: python -I scripts/llms.py [--check]   (--check fails when the files are out of date)
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / 'docs'
SITE = 'https://github.com/Rusty-Discord/Rusty/blob/main/docs/'

# Sections in reading order; pages in a folder follow its README, then the listed ones, then the rest
# alphabetically.
SECTIONS = [
    ('User guide', 'guide', ['README.md', 'features.md', 'install-android.md', 'install-ios.md', 'addons.md',
                             'updating-plugins.md', 'themes.md', 'updating.md', 'safety.md',
                             'troubleshooting.md', 'support.md']),
    ('Plugin development', 'plugins', ['README.md', 'getting-started.md', 'template.md', 'manifest.md',
                                       'lifecycle.md', 'testing.md', 'api-overview.md', 'api-reference.md',
                                       'settings.md', 'pages.md', 'themes.md', 'component-plugins.md',
                                       'publishing.md', 'repositories.md', 'shared-code.md', 'safety.md',
                                       'porting-with-ai.md', 'valenced-migration.md', 'ai-step-by-step.md']),
    ('Plugin API reference', 'plugins/api', ['README.md', 'core.md', 'timers.md', 'settings.md', 'storage.md',
                                             'ui.md', 'commands.md', 'gateway.md', 'stores.md', 'discord.md',
                                             'messages.md', 'fetch.md', 'theme-packs.md', 'bridge.md',
                                             'native.md', 'wit.md']),
    ('Core development', 'core', ['README.md', 'loader.md', 'patcher.md', 'runtime.md', 'ui-ops.md',
                                  'repositories-updates.md', 'theming.md', 'recovery.md', 'build-release.md',
                                  'contributing.md', 'license.md', 'code-of-conduct.md']),
]


def pages(folder: str, order: list[str]) -> list[Path]:
    directory = DOCS / folder
    found = sorted(path.name for path in directory.glob('*.md'))
    listed = [name for name in order if name in found]
    rest = [name for name in found if name not in listed]
    return [directory / name for name in listed + rest]


def title(text: str, path: Path) -> str:
    match = re.search(r'^# (.+)$', text, re.MULTILINE)
    return match.group(1).strip() if match else path.stem


def summary(text: str) -> str:
    """The first sentence of the first paragraph after the title."""
    body = re.sub(r'^# .+$', '', text, count=1, flags=re.MULTILINE)
    for block in re.split(r'\n\s*\n', body):
        block = block.strip()
        if not block or block.startswith(('#', '|', '```', '-', '*', '<', '>', '1.')):
            continue
        plain = re.sub(r'\[([^\]]+)\]\([^)]+\)', r'\1', ' '.join(block.split()))
        plain = plain.replace('**', '')
        sentence = re.match(r'(.+?\.)(\s|$)', plain)
        return (sentence.group(1) if sentence else plain)[:240]
    return ''


def build() -> tuple[str, str]:
    index = [
        '# Rusty',
        '',
        "> Rusty is a Discord client mod for Android and iOS that runs inside Phoenix, Discord's native Rust "
        'client. It adds plugins (TypeScript on QuickJS, or Rust compiled to WebAssembly), color themes, fonts, '
        'icon and emoji packs, Valenced-style plugin repositories, a plugin scanner and Block Telemetry. It is a '
        'fork of Sunbird, licensed EUPL-1.2, and not affiliated with Discord.',
        '',
        'Plugins reach the app only through the `phoenix` global typed in crates/runtime/phoenix.d.ts; Valenced '
        '(React Native) plugins must be ported. Rusty Manager installs it on Android; iOS uses a sideloaded IPA.',
        '',
    ]
    full = ['# Rusty documentation (all pages)', '']
    for section, folder, order in SECTIONS:
        index += [f'## {section}', '']
        for path in pages(folder, order):
            text = path.read_text(encoding='utf-8')
            rel = path.relative_to(DOCS).as_posix()
            line = f'- [{title(text, path)}]({SITE}{rel})'
            note = summary(text)
            index.append(f'{line}: {note}' if note else line)
            full += [f'<!-- docs/{rel} -->', '', text.rstrip(), '', '']
        index.append('')
    index += [
        '## Optional',
        '',
        f'- [Plugin API types]({SITE.replace("docs/", "")}crates/runtime/phoenix.d.ts): the source of truth for '
        'every `phoenix` member.',
        f'- [WIT interfaces]({SITE.replace("blob/main/docs/", "tree/main/")}wit): the component plugin API.',
        f'- [Phoenix schema]({SITE}phoenix-356207.md): views, props, host modules and icons of Discord build '
        '356207.',
        f'- [AGENTS.md]({SITE.replace("docs/", "")}AGENTS.md): crates, build and debug loops, host facts and '
        'code style.',
        '',
    ]
    return '\n'.join(index), '\n'.join(full).rstrip() + '\n'


def main() -> int:
    index, full = build()
    targets = {DOCS / 'llms.txt': index, DOCS / 'llms-full.txt': full}
    if '--check' in sys.argv[1:]:
        stale = [path.name for path, text in targets.items()
                 if not path.exists() or path.read_text(encoding='utf-8') != text]
        if stale:
            print(f'out of date: {", ".join(stale)}; run python -I scripts/llms.py', file=sys.stderr)
            return 1
        return 0
    for path, text in targets.items():
        path.write_text(text, encoding='utf-8', newline='\n')
        print(f'wrote {path.relative_to(ROOT).as_posix()} ({len(text.encode())} bytes)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
