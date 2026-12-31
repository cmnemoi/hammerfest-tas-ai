"""Stands in for build/tasprobe in the tests: a game where Igor only walks, 5 pixels per frame.

It speaks the same protocol: every moment of the game is a process that waits for orders.
"""

import os
import signal
import socket
import sys


class WalkingGame:
    def __init__(self) -> None:
        self.frame = 0
        self.level = 0
        self.x = 100

    def advance(self, keys: str) -> None:
        self.frame += 1
        self.x += 5 * (("R" in keys) - ("L" in keys))

    def call(self, method: str, numbers: str) -> None:
        if method != "goto":
            raise ValueError(method)
        self.level = int(numbers)

    def picture(self, watched: list[str]) -> str:
        values = {"level": float(self.level), "x": float(self.x), "is_dead": "false"}
        dice = f"AvmRng {{ u_value: {1000 + self.frame} }}"
        return ",".join([str(self.frame), dice, *(str(values.get(path, "undefined")) for path in watched)])


def serve(address: str, watched: list[str]) -> None:
    signal.signal(signal.SIGCHLD, signal.SIG_IGN)
    game, moment, pictures = WalkingGame(), "0", None
    pictures = [game.picture(watched)]
    while True:
        connection = socket.socket(socket.AF_UNIX)
        connection.connect(address)
        with connection.makefile("rw") as orders:
            orders.write(f"{moment}|{';'.join(pictures)}\n")
            orders.flush()
            order = wait_for_an_order_to_follow(orders)
        moment, pictures = order[1], []
        if order[0] == "C":
            game.call(order[2], order[3])
            pictures.append(game.picture(watched))
        else:
            for hold in order[2].split(","):
                keys, frames = hold.split("*")
                for _ in range(int(frames)):
                    game.advance(keys)
                    pictures.append(game.picture(watched))


def wait_for_an_order_to_follow(orders) -> list[str]:
    for line in orders:
        order = line.split()
        if order[0] == "Q":
            break
        if os.fork() == 0:
            return order
    os._exit(0)


if __name__ == "__main__":
    first_watched_path = 8
    serve(sys.argv[5], sys.argv[first_watched_path:])
