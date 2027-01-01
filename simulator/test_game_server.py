import urllib.request

from game_server import served


def test_the_loader_gets_its_files_whether_it_asks_or_posts(tmp_path):
    (tmp_path / "start").write_bytes(b"the run")

    with served(tmp_path) as url:
        asked = urllib.request.urlopen(f"{url}/start").read()
        posted = urllib.request.urlopen(f"{url}/start", data=b"{}").read()

    assert (asked, posted) == (b"the run", b"the run")
