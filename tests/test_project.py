import json
import os
from pathlib import Path
import re
import struct
import subprocess
import tarfile
import tempfile
import tomllib
import unittest
import xml.etree.ElementTree as xml

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'src-tauri'
CONFIG = json.loads((NATIVE / 'tauri.conf.json').read_text())


class TestProject(unittest.TestCase):
    def test_tauri_schema(self):
        import jsonschema
        schema = ROOT / 'node_modules/@tauri-apps/cli/config.schema.json'
        jsonschema.validate(CONFIG, json.loads(schema.read_text()))

    def test_windows_config(self):
        import jsonschema
        schema = ROOT / 'node_modules/@tauri-apps/cli/config.schema.json'
        override = json.loads((NATIVE / 'tauri.windows.conf.json').read_text())
        bundle = CONFIG['bundle'] | override['bundle']
        jsonschema.validate(CONFIG | {'bundle': bundle}, json.loads(schema.read_text()))
        self.assertEqual(set(bundle['targets']), {'msi', 'nsis'})
        self.assertNotIn('Linux', bundle['shortDescription'])
        self.assertNotIn('WebKitGTK', bundle['longDescription'])
        options = bundle['windows']
        self.assertEqual(options['webviewInstallMode']['type'], 'embedBootstrapper')
        self.assertEqual(options['nsis']['installMode'], 'currentUser')
        self.assertFalse(options['allowDowngrades'])
        self.assertEqual(options['wix']['upgradeCode'], '4cabeb6b-edd3-5eae-bef8-5333d54c8d91')
        version = options['minimumWebview2Version'].split('.')[0]
        self.assertIn(f'MIN_RUNTIME_MAJOR: u32 = {version};',
                      (NATIVE / 'src/windows/state.rs').read_text())
        data = (NATIVE / bundle['icon'][0]).read_bytes()
        reserved, kind, count = struct.unpack_from('<HHH', data)
        self.assertEqual((reserved, kind), (0, 1))
        sizes = set()
        for index in range(count):
            width, height, _, _, _, bits, length, offset = struct.unpack_from('<BBBBHHII', data, 6 + index * 16)
            image = data[offset:offset + length]
            self.assertEqual(len(image), length)
            self.assertEqual(image[:8], b'\x89PNG\r\n\x1a\n')
            self.assertEqual(bits, 32)
            self.assertEqual(struct.unpack_from('>II', image, 16), (width or 256, height or 256))
            sizes.add(width or 256)
        self.assertTrue({16, 20, 24, 32, 40, 48, 64, 128, 256} <= sizes)

    def test_bundled_licenses(self):
        for resource in CONFIG['bundle']['resources']:
            self.assertTrue((NATIVE / resource).is_file(), resource)
        react = (ROOT / 'node_modules/react/LICENSE').read_bytes()
        for package in ['react-dom', 'scheduler']:
            self.assertEqual(react, (ROOT / 'node_modules' / package / 'LICENSE').read_bytes())

    def test_acknowledgment_matches_about(self):
        statement = next(line for line in (ROOT / 'README.md').read_text().splitlines()
                         if line.startswith('This project was made possible'))
        self.assertIn('$50 worth of API tokens', statement)
        self.assertIn('not officially supported, sponsored, maintained or endorsed', statement)
        self.assertIn(statement, (ROOT / 'src/main.tsx').read_text())

    def test_documentation_links(self):
        for document in ROOT.rglob('*.md'):
            if any(part in document.parts for part in ['node_modules', 'target', 'dist']):
                continue
            for link in re.findall(r'\]\(([^)]+)\)', document.read_text()):
                if not link.startswith('https://'):
                    destination = document.parent / link.split('#')[0]
                    self.assertTrue(destination.exists(), f'{document.name}: {link}')

    def test_versions(self):
        package = json.loads((ROOT / 'package.json').read_text())
        version = package['version']
        self.assertEqual(package['name'], 'arena-desktop')
        lock = json.loads((ROOT / 'package-lock.json').read_text())
        self.assertEqual(lock['packages']['']['version'], version)
        cargo = tomllib.loads((NATIVE / 'Cargo.lock').read_text())
        self.assertEqual([entry['version'] for entry in cargo['package']
                          if entry['name'] == package['name']], [version])
        self.assertRegex(version, r'^\d+\.\d+\.\d+$')
        self.assertEqual(CONFIG['version'], version)
        manifest = tomllib.loads((NATIVE / 'Cargo.toml').read_text())
        self.assertEqual(manifest['package']['name'], package['name'])
        self.assertEqual(manifest['package']['version'], version)
        if os.getenv('GITHUB_REF_TYPE') == 'tag':
            self.assertEqual(os.environ['GITHUB_REF_NAME'], 'v' + version)

    def test_local_only(self):
        security = CONFIG['app']['security']
        self.assertEqual(security['capabilities'], ['local-shell'])
        capabilities = list((NATIVE / 'capabilities').glob('*.json'))
        self.assertEqual(len(capabilities), 1)
        scope = json.loads(capabilities[0].read_text())
        self.assertNotIn('remote', scope)
        self.assertEqual(scope['windows'], ['main'])
        self.assertTrue(all(permission.startswith('core:') for permission in scope['permissions']))
        policy = security['csp']
        for directive in ["default-src 'none'", "frame-src 'none'", "object-src 'none'"]:
            self.assertIn(directive, policy)
        for forbidden in ['unsafe-eval', 'unsafe-inline', '*', 'arena.ai']:
            self.assertNotIn(forbidden, policy)

    def test_icons_and_targets(self):
        xml.parse(ROOT / 'public/mark.svg')
        self.assertEqual(set(CONFIG['bundle']['targets']), {'appimage', 'deb', 'rpm'})
        icons = CONFIG['bundle']['icon']
        self.assertEqual(len(icons), 4)
        for path, size in zip(icons, [32, 128, 256, 512]):
            data = (NATIVE / path).read_bytes()
            self.assertEqual(data[:8], b'\x89PNG\r\n\x1a\n')
            self.assertEqual(struct.unpack('>IIBB', data[16:26]), (size, size, 8, 6))

    def test_verifier_rejects_absent_packages(self):
        with tempfile.TemporaryDirectory() as directory:
            result = subprocess.run(['bash', ROOT / 'scripts/verify.sh', directory],
                                    capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('Expected one package', result.stderr)

    def test_arch_sources_are_repeatable_and_self_contained(self):
        version = CONFIG['version']
        prefix = f'arena-desktop-{version}'
        with tempfile.TemporaryDirectory() as folder:
            outputs = [Path(folder, name) for name in ('first', 'second')]
            for output in outputs:
                subprocess.run(['bash', ROOT / 'scripts/arch-source.sh', output],
                               cwd=ROOT, check=True, stdout=subprocess.PIPE)
            first, second = [output / f'{prefix}.tar.gz' for output in outputs]
            self.assertEqual(first.read_bytes(), second.read_bytes())
            with tarfile.open(first) as archive:
                members = archive.getmembers()
                files = {item.name.removeprefix(f'{prefix}/') for item in members}
                self.assertTrue(all(item.isfile() and item.mtime == item.uid == item.gid == 0
                                    and item.name.startswith(f'{prefix}/') for item in members))
                self.assertTrue({'src-tauri/Cargo.lock', 'package-lock.json', 'LICENSE',
                                 'src-tauri/src/main.rs', 'src/main.tsx', 'public/mark.svg'} <= files)
                for filename in files:
                    self.assertFalse(set(Path(filename).parts) & {'.git', 'node_modules', 'target', 'dist'})
            recipe = (outputs[0] / 'PKGBUILD').read_text()
            self.assertNotIn('SKIP', recipe)
            self.assertNotIn('.deb', recipe)
            self.assertEqual(len(re.findall(r"'[0-9a-f]{64}'", recipe)), 3)
            self.assertIn(f'pkgver={version}\n', recipe)

    def test_arch_desktop_metadata(self):
        identifier = CONFIG['identifier']
        arch = ROOT / 'packaging/arch'
        entry = arch / f'{identifier}.desktop'
        meta = xml.parse(arch / f'{identifier}.metainfo.xml')
        self.assertEqual(meta.findtext('id'), identifier)
        self.assertEqual(meta.findtext('launchable'), entry.name)
        self.assertEqual(meta.findtext('project_license'), CONFIG['bundle']['license'])
        self.assertEqual(meta.findtext('provides/binary'), 'arena-desktop')
        for line in ['Exec=arena-desktop', 'Icon=arena-desktop', 'Terminal=false']:
            self.assertIn(line, entry.read_text().splitlines())

    def test_preferences_contrast(self):
        def luminance(color):
            channels = [component / 255 for component in bytes.fromhex(color)]
            linear = [value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4
                      for value in channels]
            return sum(value * weight for value, weight in zip(linear, (0.2126, 0.7152, 0.0722)))

        css = (ROOT / 'src/styles.css').read_text()
        themes = re.findall(r'^:root[^{}]*\{([^}]+)\}', css, re.MULTILINE)
        self.assertEqual(len(themes), 2)
        for theme in themes:
            values = {key: luminance(color) for key, color in re.findall(r'--([\w-]+): #([0-9a-f]{6});', theme)}
            for text, background in [('text', 'bg'), ('muted', 'surface'), ('muted', 'bg'),
                                     ('text', 'hover'), ('on-selected', 'selected'),
                                     ('on-accent', 'accent'), ('on-accent', 'accent-hover')]:
                low, high = sorted((values[text], values[background]))
                self.assertGreaterEqual((high + 0.05) / (low + 0.05), 4.5, (text, background))

    def test_workflow_permissions(self):
        import yaml
        for config in (ROOT / '.github').rglob('*.yml'):
            self.assertIsInstance(yaml.load(config.read_text(), Loader=yaml.BaseLoader), dict)
        workflows = list((ROOT / '.github/workflows').glob('*.yml'))
        self.assertEqual({path.name for path in workflows}, {'ci.yml', 'linux.yml', 'windows.yml', 'release.yml'})
        for path in workflows:
            workflow = yaml.load(path.read_text(), Loader=yaml.BaseLoader)
            self.assertIn('on', workflow)
            self.assertEqual(workflow['permissions'], {'contents': 'read'})
            if path.name == 'windows.yml':
                self.assertIn('workflow_call', workflow['on'])
                for job in workflow['jobs'].values():
                    self.assertEqual(job['runs-on'], 'windows-latest')
                install = workflow['jobs']['install']
                self.assertEqual(install['needs'], 'build')
                self.assertEqual(set(install['strategy']['matrix']['installer']), {'msi', 'exe'})
                self.assertIn('npm run package:windows', path.read_text())
            if path.name == 'linux.yml':
                arch = workflow['jobs']['arch']
                self.assertEqual(arch['needs'], 'checks')
                self.assertTrue(any(step.get('run') == 'npm run package -- arch' for step in arch['steps']))
                self.assertTrue(any('*.pkg.tar.zst' in step.get('with', {}).get('path', '')
                                    for step in arch['steps']))
            if path.name == 'release.yml':
                self.assertEqual(set(workflow['on']), {'workflow_dispatch'})
                draft = workflow['jobs']['draft']
                self.assertEqual(draft['permissions'], {'contents': 'write'})
                self.assertIn('--draft --verify-tag', draft['steps'][-1]['run'])
                self.assertIn('*.pkg.tar.zst', draft['steps'][-1]['run'])
                self.assertEqual(workflow['on']['workflow_dispatch']['inputs']['include_windows']['default'], 'false')
                self.assertIn("needs.windows.result == 'success'", draft['if'])
                self.assertIn('x64.msi', draft['steps'][-1]['run'])
                self.assertIn('x64.exe', draft['steps'][-1]['run'])
                self.assertNotIn('--draft=false', path.read_text())
            for name, job in workflow['jobs'].items():
                if job.get('permissions', {}).get('contents') == 'write':
                    self.assertEqual((path.name, name), ('release.yml', 'draft'))
                    self.assertEqual(job['environment'], 'production')
                    self.assertEqual(set(job['needs']), {'packages', 'windows'})


if __name__ == '__main__':
    unittest.main()
