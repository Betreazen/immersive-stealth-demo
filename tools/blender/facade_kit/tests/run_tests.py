"""Раннер тестов генератора фасадов в Blender: импортирует все test_*.py из своей папки и гоняет
функции test_*. Код выхода 1 при падении (Blender передаёт его при --python-exit-code 1).

    "$BLENDER" --background --factory-startup --python-exit-code 1 --python tools/blender/facade_kit/tests/run_tests.py
    [-- <подстрока имени теста>]
"""
import importlib
import os
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))  # kit_lib
sys.path.insert(0, HERE)


def main(argv: list) -> int:
    only = argv[0] if argv else ""
    fails = 0
    for fname in sorted(os.listdir(HERE)):
        if not (fname.startswith("test_") and fname.endswith(".py")):
            continue
        mod = importlib.import_module(fname[:-3])
        for name, fn in vars(mod).items():
            if not (name.startswith("test_") and callable(fn)) or only not in name:
                continue
            t0 = time.time()
            try:
                fn()
                print("ok   %-60s %5.1f с" % (name, time.time() - t0))
            except Exception:  # noqa: BLE001 — раннер печатает любое падение теста и идёт дальше
                fails += 1
                print("FAIL %s" % name)
                traceback.print_exc()
    print("итого: %s" % ("падений %d" % fails if fails else "всё зелёное"))
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []))
