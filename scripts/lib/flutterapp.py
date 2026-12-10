"""Fail-closed development isolation using a reviewed Gradle token allowlist.

Arbitrary Kotlin cannot be safely inferred by substring checks. Only the reviewed
configuration is accepted, across every Gradle entry point. Token fingerprints
ignore whitespace/comments but retain strings, nesting and executable statements.
Any configuration change requires reviewing/updating the allowlist, including
variant APIs, plugin/source-set changes, applied scripts and path redirections.
"""
import hashlib
import re
import xml.etree.ElementTree as ET
from pathlib import Path
from . import common, flutterandroid

# Gradle configuration is a small closed form, not a general Kotlin interpreter.
GRADLE = {'app/build.gradle.kts': '6183e1f3a0adc0158939e0faedcf4a8faa48caed6ca318ac6de77906fc0790af',
 'build.gradle.kts': 'f569ad5519913c0c17f50b675a272bbc70161d0ad9c9bc983fda2fa2fee28e1c',
 'settings.gradle.kts': '3af3de5d62ea8e19daf77297df8cc7c4b7451b3a20ef4de3d7c9ddc1a40b160a'}
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|//[^\n]*|/\*.*?\*/|\s+|[A-Za-z0-9_]+|.', re.S)


def fingerprint(text):
    lexemes = TOKEN.findall(text)
    if any(t.startswith("/*") and "/*" in t[2:] for t in lexemes):
        return ""  # Nested Kotlin comments require a parser; fail closed.
    tokens = [t for t in lexemes if not t.isspace() and not t.startswith(('//', '/*'))]
    return hashlib.sha256('\0'.join(tokens).encode()).hexdigest()


def problems(root):
    app = Path(root) / 'app/flutter'
    if not app.exists():
        return []
    errors = []
    # Follow the default Dart entry point's local source graph. Network-only
    # manual-send presentation must not enter reference/default builds.
    pending, visited = [app / 'lib/main.dart'], set()
    while pending:
        source = pending.pop().resolve()
        if source in visited:
            continue
        visited.add(source)
        if not source.is_relative_to((app / 'lib').resolve()) or not source.is_file():
            errors.append('default Dart source graph escapes approved app sources')
            continue
        if source.name in {'network_main.dart', 'network_session.dart'}:
            errors.append('network manual-send UI reachable from default entry point')
        # Include conditional import/export branches too; conservative scanning
        # may reject a commented import, which is safe for this closed graph.
        directives = re.findall(r"(?:import|export|part)\s+([^;]+);", source.read_text())
        for uri in re.findall(r"['\"]([^'\"]+\.dart)['\"]", ' '.join(directives)):
            if ':' not in uri:
                pending.append(source.parent / uri)
            elif uri.startswith('package:sigrelay_memory/'):
                pending.append(app / 'lib' / uri.split('/', 1)[1])
    android = app / 'android'
    scripts = {str(p.relative_to(android)): p for p in android.rglob('*')
               if p.is_file() and p.suffix in ('.gradle', '.kts') and '.gradle' not in p.parts}
    if scripts.keys() != GRADLE.keys() or any(fingerprint(scripts[p].read_text()) != digest
                                             for p, digest in GRADLE.items() if p in scripts):
        errors.append('Gradle structure differs from reviewed release-disabled configuration')
    # All source sets, including future flavors, assets/res/raw and app/libs.
    for base in (android / 'app/src', android / 'app/libs'):
        for path in base.rglob('*'):
            if path.is_symlink():
                errors.append('source-set symlink is not approved')
                continue
            if not path.is_file():
                continue
            rel = path.relative_to(android / 'app')
            code = path.suffix == '.kt' and 'kotlin' in path.parts and rel.parts[:2] == ('src', 'main')
            manifest = rel.as_posix() in ('src/main/AndroidManifest.xml', 'src/debug/AndroidManifest.xml',
                                         'src/profile/AndroidManifest.xml')
            # Reviewed normal resources are allowed by exact content digest below.
            resource = RESOURCES.get(rel.as_posix()) == hashlib.sha256(path.read_bytes()).hexdigest()
            if not (code or manifest or resource) or path.is_symlink():
                errors.append('unapproved source-set/native/fixture/CA input')
    try:
        manifest = ET.parse(android / 'app/src/main/AndroidManifest.xml').getroot()
        applications = manifest.findall('application')
        expected = {'allowBackup': 'false', 'fullBackupContent': '@xml/backup_rules',
                    'dataExtractionRules': '@xml/data_extraction_rules'}
        if len(applications) != 1 or any(applications[0].get('{http://schemas.android.com/apk/res/android}' + key) != value for key, value in expected.items()):
            errors.append('Android backup exclusion differs from reviewed policy')
    except (ET.ParseError, OSError):
        errors.append('Android manifest invalid')
    if 'assets:' in (app / 'pubspec.yaml').read_text():
        errors.append('development app has no release-approved assets')
    try:
        errors.extend(flutterandroid.problems(root))
    except (OSError, ValueError, KeyError, TypeError):
        errors.append('Android freeze missing or invalid')
    return sorted(set(errors))


RESOURCES = {
'src/main/res/xml/backup_rules.xml': '865cae97840e81b9950d70457a05c5c1125a68364b0a83f44cd3daa030bc7e96',
'src/main/res/xml/data_extraction_rules.xml': 'cb029b35db0e976c087100424e16e14a6256b46962398887520e51508c3b5842',
'src/main/java/io/flutter/plugins/GeneratedPluginRegistrant.java': '462f4a19778f3fe486674c6ab64b62f555095bddb6dfb6690a1d63ad92ef0f54',
'src/main/res/drawable-v21/launch_background.xml': '7ca6d5cec2169c5a98661a119db23a6f3399c8fef2256ff04f3a642831282478',
 'src/main/res/drawable/launch_background.xml': '94433756fe10005ddd6fc55cc5c0b1e9f3c10b66a08ceac795ece6713d34e28a',
 'src/main/res/mipmap-hdpi/ic_launcher.png': 'e1f4bcfdab7bb939d675a5a5d47fd3e9459bcd4baf0a2a28c68edb400ae3e6bf',
 'src/main/res/mipmap-mdpi/ic_launcher.png': '43a9e7a522617d47a66a702ae168b7fd36fbf6633be8d81106c6a8629a25766c',
 'src/main/res/mipmap-xhdpi/ic_launcher.png': '2d162c16684d216f5c771e53b396a8c2120bdba974e6dde2111ba0797cc58974',
 'src/main/res/mipmap-xxhdpi/ic_launcher.png': '134ad75577119706805509bea98ac0261b71add9e986bc3280a8e644f0bdec80',
 'src/main/res/mipmap-xxxhdpi/ic_launcher.png': 'b0e765b5e22f729063e2cbc3f3feb00e63e868f12c9118dc0c8e7fe216dd6f5f',
 'src/main/res/values-night/styles.xml': '8c5bad5152f217e837519f9c15211d19f39bd45f5f67faf6dd81cb4b299e518f',
 'src/main/res/values/styles.xml': '937d7c82f539c72eb94fd3a3773f29b3d3fef1997213c92cb632298cedf4bda9'}


def check():
    in_scope = (Path(common.ROOT) / 'app/flutter').exists()
    errors = problems(common.ROOT)
    return common.Result('flutter:release-isolation', 'fail' if errors else 'pass',
                         '; '.join(errors) if errors else 'reviewed release-disabled structure and Android pins match',
                         {'problems': errors, 'in_scope': in_scope})
