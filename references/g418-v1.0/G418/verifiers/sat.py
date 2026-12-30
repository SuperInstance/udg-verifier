if not __debug__:
    raise RuntimeError("Run without -O or PYTHONOPTIMIZE")
import os
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess as sp


def check(name):
    f = "cubes/" + name + ".cnf"
    p = Path(f + ".proof")
    a = sp.run(["./cdcl", f, str(p)], capture_output=True, text=True)
    assert a.returncode == 20, (name, a)
    b = sp.run(["./rup_check", f, str(p)], capture_output=True, text=True)
    assert b.returncode == 0 and "VERIFIED" in b.stdout, (name, b)
    print(name, a.stdout.split()[4], b.stdout.splitlines()[0], flush=True)
    p.unlink()


workers = int(os.environ.get("G418_JOBS", "1"))
if workers < 1:
    raise SystemExit("G418_JOBS must be a positive integer")
with ThreadPoolExecutor(workers) as pool:
    list(pool.map(check, ["cover"] + ["c" + str(i) for i in range(4096)]))
