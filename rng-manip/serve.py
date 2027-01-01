"""Serves the tool on this computer, and asks Eternalfest for the profile that the page wants.

A browser forbids the page to ask by itself: Eternalfest does not let other sites read its answers.
"""

import re
from functools import partial
from http import HTTPStatus
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.error import URLError
from urllib.request import urlopen

PAGE = Path(__file__).resolve().parent / "site"
HAMMERFEST = "0dc0d559-de83-4e0c-982d-fc56100dfdd5"
PROFILE = re.compile(r"/profile/([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})")
PORT = 8000
SECONDS_TO_ANSWER = 15


def address_of_the_items(path: str) -> str | None:
    """Of the player that the page asks for. None when it asks for one of its own files."""
    asked = PROFILE.fullmatch(path)
    return f"https://eternalfest.net/api/v1/users/{asked[1]}/profiles/{HAMMERFEST}" if asked else None


class Page(SimpleHTTPRequestHandler):
    def do_GET(self) -> None:
        address = address_of_the_items(self.path)
        if address is None:
            super().do_GET()
        else:
            self._send_what_eternalfest_answers(address)

    def _send_what_eternalfest_answers(self, address: str) -> None:
        try:
            with urlopen(address, timeout=SECONDS_TO_ANSWER) as answer:
                items = answer.read()
        except URLError:
            self.send_error(HTTPStatus.BAD_GATEWAY)
            return
        self.send_response(HTTPStatus.OK)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(items)


if __name__ == "__main__":
    print(f"http://localhost:{PORT}")
    ThreadingHTTPServer(("127.0.0.1", PORT), partial(Page, directory=PAGE)).serve_forever()
