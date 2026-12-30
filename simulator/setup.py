"""Build the simulator in build/: patched Ruffle, plus the Eternalfest game files it loads."""
import hashlib, io, json, shutil, subprocess, tarfile, urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUILD = HERE.parent / "build"
WWW = BUILD / "www"
RUFFLE = BUILD / "ruffle"
RUFFLE_TAG = "v0.8.0"
TYPES = "0.5.0"  # @eternalfest-types/game, for the names of the obfuscated game
NPM = "https://npm.eternal-twin.net"
RUN_ID = "11111111-1111-4111-8111-111111111111"
OPTIONS = ["nightmare", "boost", "noeffect"]


def download(url):
    with urllib.request.urlopen(url) as r:
        return r.read()


def package_file(url, path):
    with tarfile.open(fileobj=io.BytesIO(download(url))) as tar:
        return tar.extractfile(path).read()


def put(path, content):
    path = WWW / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content if isinstance(content, bytes) else json.dumps(content).encode())


def game_files():
    """Lay out the files the loader requests, as the Eternalfest server would serve them."""
    game = json.loads((HERE / "game.json").read_text())
    build = game["channels"]["active"]["build"]
    # The loader refuses modes and options that the player has not unlocked yet.
    for mode in build["modes"].values():
        for item in (mode, *mode["options"].values()):
            item.update(is_visible=True, is_enabled=True)
    for blob in (build["engine"]["blob"], build["patcher"]["blob"], build["content"], build["content_i18n"]):
        data = download(f"https://eternalfest.net/api/v1/blobs/{blob['id']}/raw")
        if hashlib.sha256(data).hexdigest() != blob["digest"]["sha2_256"]:
            raise SystemExit(f"blob {blob['id']} does not match simulator/game.json")
        put(f"api/v1/blobs/{blob['id']}/raw", data)
    settings = dict(detail=True, shake=True, sound=True, music=False, volume=100, locale="fr-FR")
    run = dict(
        id=RUN_ID, created_at="2026-10-04T19:33:39.000Z", started_at=None, result=None,
        game=dict(type="Game", id=game["id"], display_name=build["display_name"]),
        channel=dict(type="GameChannel", key="main"), build=build,
        user=dict(type="User", id="00000000-0000-0000-0000-000000000000", display_name="Igor"),
        game_mode="deluxe", game_options=OPTIONS, settings=settings,
    )
    put(f"api/v1/runs/{RUN_ID}.json", run)
    put(f"api/v1/runs/{RUN_ID}/start", dict(run=dict(id=RUN_ID), key=RUN_ID, families=FAMILIES, items={}))
    put(f"api/v1/games/{game['id']}", game)
    loader = build["loader"]
    put("assets/loader.swf", package_file(f"{NPM}/@eternalfest/loader/-/loader-{loader}.tgz", "package/build/lib/loader.flash8.swf"))
    options = dict(mode="deluxe", options=OPTIONS, settings=settings, locale="fr-FR")
    compact = dict(separators=(",", ":"))
    put("params.json", dict(object_id="swf1234", run=json.dumps(run, **compact), game=game["id"], options=json.dumps(options, **compact)))


def name_map():
    """The game is obfuscated: map readable names to the names in the SWF."""
    names = json.loads(package_file(f"{NPM}/@eternalfest-types/game/-/game-{TYPES}.tgz", "package/hf.map.json"))
    if "GameManager" not in names:
        names = {readable: obfuscated for obfuscated, readable in names.items()}
    (BUILD / "map.json").write_text(json.dumps(names))


def ruffle():
    if not RUFFLE.exists():
        subprocess.run(["git", "clone", "-q", "--depth", "1", "-b", RUFFLE_TAG, "https://github.com/ruffle-rs/ruffle", RUFFLE], check=True)
        subprocess.run(["git", "apply", HERE / "ruffle-core.patch"], cwd=RUFFLE, check=True)
        manifest = RUFFLE / "Cargo.toml"
        manifest.write_text(manifest.read_text().replace("members = [\n", 'members = [\n    "tasprobe",\n', 1))
    shutil.copytree(HERE / "harness", RUFFLE / "tasprobe", dirs_exist_ok=True)
    subprocess.run(["cargo", "build", "--release", "-p", "tasprobe"], cwd=RUFFLE, check=True)
    shutil.copy2(RUFFLE / "target/release/tasprobe", BUILD / "tasprobe")


FAMILIES = "0,1,2,3,4,10,11,12,19,100,101,102,103,104,105,106,107,108,109,110,111,112,113,1000,1001,1002,1003,1004,1005,1006,1007,1008,1009,1010,1011,1012,1013,1014,1015,1016,1017,1018,1023,1025,1026,1030,5000,5001,5002,5003,5004,5005,5006,5007,5008,5009,5010,5011,5012,5013,5014,5015"

if __name__ == "__main__":
    BUILD.mkdir(exist_ok=True)
    game_files()
    name_map()
    ruffle()
    print("Simulator ready:", BUILD / "tasprobe")
