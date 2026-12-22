"""Optional A11. Use an isolated CLI server, no login or model turn."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from websockets.sync.client import unix_connect
from agents import dashboard, get


def call(ws, method, number=None, **params):
    request = dict(method=method, params=params)
    if number is not None:
        request["id"] = number
    ws.send(json.dumps(request))
    if number is not None:
        for _ in range(32):
            response = json.loads(ws.recv(timeout=5))
            if response.get("id") == number:
                return response["result"]
        raise TimeoutError(method)


with tempfile.TemporaryDirectory() as tmp:
    home = Path(tmp).resolve()
    root = home / "project"
    subprocess.run(["git", "init", "-q", root], check=True)
    (home / "private").mkdir(mode=0o700)
    socket = str(home / "private" / "test.sock")
    env = dict(os.environ, CODEX_HOME=str(home))
    for key in ("OPENAI_API_KEY", "CODEX_API_KEY", "CODEX_THREAD_ID"):
        env.pop(key, None)
    subprocess.run(["codex", "--version"], env=env, check=True)
    server = subprocess.Popen(["codex", "app-server", "--listen", "unix://" + socket],
                              cwd=root, env=env, stderr=subprocess.DEVNULL)
    try:
        for _ in range(100):
            if server.poll() is not None:
                raise RuntimeError("Isolated CLI failed to start")
            if Path(socket).exists():
                break
            time.sleep(.05)
        with unix_connect(socket, open_timeout=5, close_timeout=1) as ws:
            call(ws, "initialize", 1, clientInfo=dict(name="test", version="1"))
            call(ws, "initialized")
            thread = call(ws, "thread/start", 2, ephemeral=True,
                          sandbox="read-only", cwd=str(root))["thread"]
            # The disposable CLI can advertise a symlink. Give Athanor the actual socket.
            with dashboard(root, "--codex-socket", Path(socket).resolve(strict=True)) as url:
                batch = get(url, get(url)["snapshot"])
                print(batch["coverage"], [t["activity"] for t in batch["threads"]])
                assert batch["coverage"] == "complete"
                assert any(t["id"] == thread["id"] and t["activity"] == "idle"
                           for t in batch["threads"])
    finally:
        server.terminate()
        server.wait(timeout=5)
