"""Обёртка для запуска скриптов в Blender без окна.

Blender из Microsoft Store запускается через алиас blender-launcher.exe, который не отдаёт
вывод консоли. Поэтому обёртка сама пишет лог и маркер завершения (`.done`), а run.ps1 их читает.

Вызов: blender --background --python _runner.py -- <script.py> <log> <done>
"""
import contextlib
import io
import sys
import traceback

script, log_path, done_path = sys.argv[sys.argv.index("--") + 1:][:3]

buf = io.StringIO()
status = "ok"
with contextlib.redirect_stdout(buf), contextlib.redirect_stderr(buf):
    try:
        with open(script, encoding="utf-8") as f:
            source = f.read()
        exec(compile(source, script, "exec"), {"__name__": "__main__", "__file__": script})
    except BaseException:
        traceback.print_exc()
        status = "error"

with open(log_path, "w", encoding="utf-8") as f:
    f.write(buf.getvalue())
with open(done_path, "w", encoding="utf-8") as f:
    f.write(status)
