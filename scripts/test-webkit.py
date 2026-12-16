from http.server import BaseHTTPRequestHandler, HTTPServer
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import threading

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = (ROOT / 'tests/isolated.html').read_bytes()


class Fixture(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path not in ('/seed', '/next', '/restore'):
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header('Content-Type', 'text/html; charset=utf-8')
        self.send_header('Content-Length', str(len(FIXTURE)))
        self.end_headers()
        self.wfile.write(FIXTURE)


def main():
    if not shutil.which('cargo'):
        raise SystemExit('WebKit test requires Linux Cargo on PATH.')
    try:
        listener = HTTPServer(('127.0.0.1', 0), Fixture)
    except OSError as error:
        raise SystemExit(f'Cannot start the loopback WebKit fixture: {error}') from error
    with listener as server, tempfile.TemporaryDirectory() as profile:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            for phase in ('seed', 'restore'):
                env = dict(os.environ, FIXTURE_ROOT=profile, FIXTURE_PHASE=phase,
                           FIXTURE_PORT=str(server.server_port))
                result = subprocess.run([
                    'cargo', 'test', '--locked', '--bin', 'arena-desktop',
                    'browser::tests::profile_round_trip', '--', '--ignored', '--exact',
                ], cwd=ROOT / 'src-tauri', env=env, text=True, stdout=subprocess.PIPE)
                print(result.stdout, flush=True)
                result.check_returncode()
                if '1 passed' not in result.stdout:
                    raise RuntimeError(f'{phase} did not run the WebKit test')
        finally:
            server.shutdown()
            thread.join()


if __name__ == '__main__':
    main()
