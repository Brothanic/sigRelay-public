"""Mutate a clean tracked app copy: isolation and Android pins fail closed."""
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import common, flutterapp, flutterandroid


class ReleaseIsolation(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.app = self.root / 'app/flutter'
        shutil.copytree(Path(common.ROOT) / 'app/flutter', self.app,
                        ignore=shutil.ignore_patterns('build', '.dart_tool', '.gradle', 'local.properties'))
        (self.root / 'gates').mkdir()
        shutil.copy2(Path(common.ROOT) / 'gates/toolchains.toml', self.root / 'gates/toolchains.toml')
        # Wrapper digest validation is tested separately; no real SDK needed here.
        patch = mock.patch.object(flutterandroid, 'problems', return_value=[])
        patch.start()
        self.addCleanup(patch.stop)

    def test_clean_structure_and_comment_mutations(self):
        self.assertFalse(flutterapp.problems(self.root))
        p = self.app / 'android/app/build.gradle.kts'
        original = p.read_text()
        for changed in (original.replace('androidComponents {', '/* /* */ androidComponents {').replace(
                            'tasks.register', '// */\ntasks.register'),
                        original.replace('variant.enable = false', '// variant.enable = false'),
                        original.replace('androidComponents {', '/* androidComponents {').replace(
                            'tasks.register', '*/ tasks.register'),
                        original + '\nandroid { sourceSets.getByName("main").jniLibs.srcDir("src/profile/jniLibs") }',
                        original.replace('withBuildType("release")', 'withBuildType("profile")')):
            p.write_text(changed)
            self.assertTrue(flutterapp.problems(self.root))
        p.write_text(original)
        self.assertFalse(flutterapp.problems(self.root))

    def test_default_entry_point_excludes_network_manual_feedback(self):
        source = self.app / 'lib/bridge.dart'
        original = source.read_text()
        for directive in ("import 'network_session.dart';",
                          "export 'package:sigrelay_memory/network_session.dart';",
                          "import 'session.dart' if (dart.library.io) 'network_session.dart';"):
            source.write_text(directive + '\n' + original)
            self.assertIn('network manual-send UI reachable from default entry point',
                          flutterapp.problems(self.root))
        source.write_text(original)
        self.assertFalse(flutterapp.problems(self.root))

    def test_all_source_sets_and_neutral_asset_names_rejected(self):
        for name in ('src/main/res/raw/data', 'src/profile/assets/data', 'src/newFlavor/assets/data',
                     'libs/neutral.so', 'src/profile/jniLibs/arm64-v8a/libsigrelay_native.so',
                     'src/release/fixture.bin', 'src/main/test_ca.pem'):
            p = self.app / 'android/app' / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text('synthetic')
            self.assertTrue(flutterapp.problems(self.root), name)
            p.unlink()

    def test_android_pin_and_wrapper_drift(self):
        # Use the real cross-check with a synthetic SDK wrapper, then mutate each pin.
        jar = self.app / 'android/gradle/wrapper/gradle-wrapper.jar'
        jar.parent.mkdir(parents=True, exist_ok=True)
        jar.write_bytes(b'synthetic')
        import hashlib
        pins = self.root / 'gates/toolchains.toml'
        pins.write_text(pins.read_text().replace('16caeaf66d57a0d1d2087fef6a97efa62de8da69afa5b908f40db35afc4342da', hashlib.sha256(b'synthetic').hexdigest()))
        # Call the saved real check while the isolation tests keep its mock.
        self.assertFalse(ANDROID_PROBLEMS(self.root))
        for rel, old, new in (
            ('app/build.gradle.kts', 'compileSdk = 36', 'compileSdk = 35'),
            ('app/build.gradle.kts', 'targetSdk = 36', 'targetSdk = 35'),
            ('app/build.gradle.kts', 'minSdk = 28', 'minSdk = 27'),
            ('app/build.gradle.kts', '36.0.0', '35.0.0'),
            ('app/build.gradle.kts', '28.2.13676358', '28.1.0'),
            ('settings.gradle.kts', '8.11.1', '8.11.2'),
            ('settings.gradle.kts', '2.2.20', '2.2.21'),
            ('gradle/wrapper/gradle-wrapper.properties', 'gradle-8.14', 'gradle-8.15'),
            ('gradle/wrapper/gradle-wrapper.properties', '61ad310d', '00000000')):
            p = self.app / 'android' / rel
            original = p.read_text()
            p.write_text(original.replace(old, new))
            self.assertTrue(ANDROID_PROBLEMS(self.root), rel + old)
            p.write_text(original)
        metadata = self.app / 'android/gradle/verification-metadata.xml'
        original = metadata.read_bytes()
        metadata.write_bytes(original + b'\n')
        self.assertIn('Gradle verification metadata differs from freeze', ANDROID_PROBLEMS(self.root))
        metadata.write_bytes(original)
        jar.write_bytes(b'changed')
        self.assertTrue(ANDROID_PROBLEMS(self.root))

    def test_backup_exclusions_cannot_be_removed(self):
        manifest = self.app / 'android/app/src/main/AndroidManifest.xml'
        original = manifest.read_text()
        for setting in ('android:allowBackup="false"', 'android:fullBackupContent="@xml/backup_rules"', 'android:dataExtractionRules="@xml/data_extraction_rules"'):
            manifest.write_text(original.replace(setting, ''))
            self.assertTrue(flutterapp.problems(self.root))
        manifest.write_text(original.replace('android:allowBackup="false"', '') + '<!-- android:allowBackup="false" -->')
        self.assertTrue(flutterapp.problems(self.root))
        manifest.write_text(original)
        rules = self.app / 'android/app/src/main/res/xml/data_extraction_rules.xml'
        rules.write_text(rules.read_text().replace('<device-transfer>', '<device-transfer><include domain="root" path="." />'))
        self.assertTrue(flutterapp.problems(self.root))


ANDROID_PROBLEMS = flutterandroid.problems
