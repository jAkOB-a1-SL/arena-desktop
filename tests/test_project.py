import json
import os
from pathlib import Path
import re
import struct
import subprocess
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

    def test_workflow_permissions(self):
        import yaml
        for config in (ROOT / '.github').rglob('*.yml'):
            self.assertIsInstance(yaml.load(config.read_text(), Loader=yaml.BaseLoader), dict)
        workflows = list((ROOT / '.github/workflows').glob('*.yml'))
        self.assertEqual(len(workflows), 3)
        for path in workflows:
            workflow = yaml.load(path.read_text(), Loader=yaml.BaseLoader)
            self.assertIn('on', workflow)
            self.assertEqual(workflow['permissions'], {'contents': 'read'})
            if path.name == 'release.yml':
                self.assertEqual(set(workflow['on']), {'workflow_dispatch'})
                draft = workflow['jobs']['draft']
                self.assertEqual(draft['permissions'], {'contents': 'write'})
                self.assertIn('--draft --verify-tag', draft['steps'][-1]['run'])
                self.assertNotIn('--draft=false', path.read_text())
            for name, job in workflow['jobs'].items():
                if job.get('permissions', {}).get('contents') == 'write':
                    self.assertEqual((path.name, name), ('release.yml', 'draft'))
                    self.assertEqual(job['environment'], 'production')
                    self.assertEqual(job['needs'], 'packages')


if __name__ == '__main__':
    unittest.main()
