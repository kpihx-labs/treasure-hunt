#!/usr/bin/env python3
"""Exercise both real terminal entry points in a PTY and optionally save casts."""

import argparse
import codecs
import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time

BEGIN = b"\x1b[?2026h"
END = b"\x1b[?2026l"
CLEAR = re.compile(rb"\x1b\[0?2J")
FRAME = re.compile(re.escape(BEGIN) + b"(.*?)" + re.escape(END), re.S)


class Terminal:
    def __init__(self, command, home):
        self.fd, slave = pty.openpty()
        self.resize(100, 26)
        env = dict(os.environ, TERM="xterm-256color", COLORTERM="truecolor", XDG_DATA_HOME=home)
        env.pop("NO_COLOR", None)
        self.start = time.monotonic()
        self.events = []
        self.output = bytearray()
        try:
            self.process = subprocess.Popen(
                command, stdin=slave, stdout=slave, stderr=slave, env=env,
                start_new_session=True,
            )
        finally:
            os.close(slave)

    def resize(self, width, height):
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))

    def capture(self, seconds, until=None):
        data = bytearray()
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if not select.select([self.fd], [], [], max(0, deadline - time.monotonic()))[0]:
                break
            try:
                chunk = os.read(self.fd, 65536)
            except OSError as error:
                if error.errno == errno.EIO:
                    break
                raise
            if not chunk:
                break
            self.events.append([round(time.monotonic() - self.start, 6), "o", chunk])
            data.extend(chunk)
            self.output.extend(chunk)
            if until and until(data):
                break
        return bytes(data)

    def action(self, keys, expected=None):
        os.write(self.fd, keys)
        data = self.capture(2, lambda value: END in value)
        frames = FRAME.findall(data)
        assert len(frames) == 1 and frames[0], data
        assert data == BEGIN + frames[0] + END, data
        if expected is not None:
            assert expected in frames[0], data
        return frames[0]

    def close(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()
        os.close(self.fd)

    def save(self, path):
        # PTY reads can split a UTF-8 character, so decode the stream incrementally.
        decoder = codecs.getincrementaldecoder("utf-8")()
        with path.open("w", encoding="utf-8") as file:
            print(json.dumps({"version": 2, "width": 100, "height": 26}), file=file)
            for stamp, kind, chunk in self.events:
                text = decoder.decode(chunk)
                if text:
                    print(json.dumps([stamp, kind, text], ensure_ascii=False), file=file)
            assert not decoder.decode(b"", final=True)


def prove(command, adventure, home, proofs):
    terminal = Terminal(command, home)
    try:
        boot = terminal.capture(3, lambda data: END in data)
        assert len(FRAME.findall(boot)) == 1, boot
        assert terminal.capture(1.25) == b"", "idle terminal wrote bytes"

        if adventure:
            terminal.action(b"\x1b[C")
            assert terminal.capture(1.25) == b"", "untimed HUD redrew while exploring"
            terminal.action(b"\x1b[1;2C")
            terminal.action(b"v", b"Full map")
            terminal.action(b"v", b"Lantern fog")
        else:
            terminal.action(b"?", b"MINES HELP")
            restored = terminal.action(b"?")
            assert "·".encode() in restored and not restored.startswith(b"\x1b[1;1H"), restored
            terminal.action(b"l")
            terminal.action(b" ")
            timer = terminal.capture(2, lambda data: END in data)
            frame, = FRAME.findall(timer)
            assert frame.startswith(b"\x1b[1;1H") and frame.count(b"H") == 1, timer
            assert b"00:01" in frame, timer

        before_resize = len(terminal.events)
        terminal.resize(92, 24)
        os.kill(terminal.process.pid, signal.SIGWINCH)
        resize = terminal.capture(2, lambda data: END in data)
        assert b"\x1b[24;1H" in resize and b"\x1b[25;1H" not in resize, resize
        after_resize = len(terminal.events)
        os.write(terminal.fd, b"q")
        tail = terminal.capture(2)
        assert terminal.process.wait(timeout=2) == 0
        assert b"\x1b[?1049l" in tail and b"\x1b[?25h" in tail, tail
        assert not CLEAR.search(terminal.output), "found a global clear in the PTY stream"
        mode = "expedition" if adventure else "classic"
        if proofs:
            del terminal.events[before_resize:after_resize]
            terminal.save(proofs / f"tui-{mode}.cast")
        print(f"{mode}: no idle bytes, synchronized actions, no global clear, terminal restored")
    finally:
        terminal.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="target/release/treasure-hunt")
    parser.add_argument("--proof-dir", type=Path)
    args = parser.parse_args()
    if args.proof_dir:
        args.proof_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as home:
        prove([args.binary, "-d", "beginner", "--seed", "42"], False, home, args.proof_dir)
        prove([args.binary, "--adventure", "config/presets/adventure-classic.json",
               "--seed", "42"], True, home, args.proof_dir)


if __name__ == "__main__":
    main()
