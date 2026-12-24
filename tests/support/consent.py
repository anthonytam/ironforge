"""One-shot local HTTPS callback. Input and output are private pipes to the test."""
import hashlib
import secrets
import ssl
import subprocess
import sys
import tempfile
import time
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import urlsplit

ORIGIN = "https://localhost:8765"


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass  # Request paths contain the authorization code.

    def do_GET(self):
        if self.headers.get("Host") != "localhost:8765":
            self.send_error(400)
            return
        if self.path == "/":
            self.send_response(302)
            self.send_header("Location", self.server.authorization)
            self.send_header("Set-Cookie", self.server.cookie + "; Secure; HttpOnly; SameSite=Lax; Path=/")
        elif urlsplit(self.path).path == "/callback" and self.server.cookie in self.headers.get("Cookie", "").split("; "):
            self.server.result = ORIGIN + self.path
            self.send_response(303)
            self.send_header("Location", "/done")
        elif self.path == "/done" and self.server.result:
            self.send_response(200)
            self.send_header("Content-Type", "text/plain")
            self.server.done = True
        else:
            self.send_error(404)
            return
        self.send_header("Cache-Control", "no-store")
        self.send_header("Referrer-Policy", "no-referrer")
        self.end_headers()
        if self.server.done:
            self.wfile.write(b"Callback received. Close this tab and check the test result.")


class Receiver(HTTPServer):
    # Limit handshake and request time even when the browser preconnects.
    def get_request(self):
        sock, addr = super().get_request()
        sock.settimeout(4)
        return self.context.wrap_socket(sock, server_side=True), addr

    def handle_error(self, *args):
        pass  # A disconnected browser must not expose request details.


def main():
    authorization = sys.stdin.readline().strip()
    if not authorization.startswith("https://oauth.battle.net/authorize?"):
        sys.exit("Expected Battle.net authorization request")
    with Receiver(("127.0.0.1", 8765), Handler) as server:
        server.context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        with tempfile.TemporaryDirectory() as tmp:
            key, cert = Path(tmp, "key.pem"), Path(tmp, "cert.pem")
            subprocess.run([
                "openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                "-keyout", key, "-out", cert, "-days", "1", "-subj", "/CN=localhost",
                "-addext", "subjectAltName=DNS:localhost",
            ], check=True, stderr=subprocess.DEVNULL)
            server.context.load_cert_chain(cert, key)
            der = ssl.PEM_cert_to_DER_cert(cert.read_text())
        server.authorization = authorization
        server.cookie = "__Host-ironforge=" + secrets.token_hex(32)
        server.timeout = 1
        server.result = None
        server.done = False
        print(ORIGIN, "SHA-256", hashlib.sha256(der).hexdigest(), file=sys.stderr, flush=True)
        deadline = time.monotonic() + 300
        while not server.done and time.monotonic() < deadline:
            server.handle_request()
            if server.result:
                deadline = min(deadline, time.monotonic() + 5)
        if not server.result:
            sys.exit("Authorization timed out")
        print(server.result)


if __name__ == "__main__":
    main()
