"""Static Android freeze: no Android SDK or Gradle execution needed in CI."""
import hashlib
import re
import shutil
from pathlib import Path
from . import common, tomlmini


def problems(root):
    app = Path(root) / 'app/flutter/android'
    pins = tomlmini.load(str(Path(root) / 'gates/toolchains.toml'))['android_app']
    settings = (app / 'settings.gradle.kts').read_text()
    build = (app / 'app/build.gradle.kts').read_text()
    wrapper = (app / 'gradle/wrapper/gradle-wrapper.properties').read_text()
    errors = []
    for key, field in (('compile_sdk', 'compileSdk'), ('target_sdk', 'targetSdk'),
                       ('min_sdk', 'minSdk'), ('build_tools', 'buildToolsVersion'), ('ndk', 'ndkVersion')):
        expected = str(pins[key]) if isinstance(pins[key], int) else '"' + pins[key] + '"'
        if re.findall(r'\b' + field + r'\s*=\s*([^\n]+)', build) != [expected]:
            errors.append('Android ' + key + ' differs from freeze')
    for key, plugin in (('agp', 'com.android.application'), ('kotlin', 'org.jetbrains.kotlin.android')):
        if re.findall(r'id\("' + re.escape(plugin) + r'"\) version "([^"]+)"', settings) != [pins[key]]:
            errors.append('Android ' + key + ' differs from freeze')
    props = dict(line.split('=', 1) for line in wrapper.splitlines() if '=' in line and not line.startswith('#'))
    if props.get('distributionUrl') != 'https\\://services.gradle.org/distributions/gradle-' + pins['gradle'] + '-bin.zip':
        errors.append('Gradle distribution differs from freeze')
    if props.get('distributionSha256Sum') != pins['gradle_sha256']:
        errors.append('Gradle distribution checksum differs from freeze')
    metadata = app / 'gradle/verification-metadata.xml'
    if not metadata.is_file() or common.sha384_file(metadata) != pins['gradle_verification_sha384']:
        errors.append('Gradle verification metadata differs from freeze')
    jar = app / 'gradle/wrapper/gradle-wrapper.jar'
    # Wrapper is ignored/generated. On clean CI use the installed pinned SDK's copy.
    if not jar.exists():
        executable = shutil.which('flutter')
        if not executable:
            return errors + ['Flutter wrapper unavailable']
        jar = Path(executable).resolve().parents[1] / 'bin/cache/artifacts/gradle_wrapper/gradle/wrapper/gradle-wrapper.jar'
    if not jar.is_file() or hashlib.sha256(jar.read_bytes()).hexdigest() != pins['wrapper_jar_sha256']:
        errors.append('Gradle wrapper JAR differs from freeze')
    return errors
