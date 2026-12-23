"""Record annotated Rust function entries during a real client smoke run."""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

from porting_map import FUNCTION, MARK, ROOT


def instrument(path):
    lines = path.read_text(encoding="utf8").splitlines(keepends=True)
    changed = False
    for i, line in enumerate(lines):
        mark = MARK.fullmatch(line.rstrip())
        if not mark:
            continue
        if not FUNCTION.match(lines[i+1]):
            raise ValueError(f"{path}:{i+1}: missing function")
        j = i + 1
        while "{" not in lines[j]:
            j += 1
        # A local Once is per function, including functions in separate modules.
        msg = f"HIT {mark[1]} {mark[2]}"
        probe = 'static HIT: std::sync::Once = std::sync::Once::new(); HIT.call_once(|| eprintln!("' + msg + '"));'
        lines[j] = lines[j].replace("{", "{" + probe, 1)
        changed = True
    if changed:
        path.write_bytes("".join(lines).encode())


def trace_dispatch(path):
    """Observe resolved Runtime calls in the temporary build only."""
    source = path.read_text(encoding="utf8")
    site = "return f(self, receiver, args);"
    if source.count(site) != 1:
        raise ValueError("Runtime dispatch changed, update the call probe")
    probe = """
        thread_local! {
            static CALLER: RefCell<String> = RefCell::new("client".into());
        }
        let callee = format!("{class}.{name}");
        let caller = CALLER.replace(callee.clone());
        let result = f(self, receiver, args);
        CALLER.set(caller.clone());
        if result.is_ok() || matches!(result, Err(Flow::Return(_))) {
            eprintln!("LINK {caller} -> {callee}");
        }
        return result;
    """
    path.write_bytes(source.replace(site, probe).encode())


def capture(game):
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as folder:
        work = Path(folder)
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copyfile(ROOT / name, work / name)
        shutil.copytree(ROOT / "crates", work / "crates")
        for path in (work / "crates").glob("*/src/**/*.rs"):
            instrument(path)
        trace_dispatch(work / "crates/remains-logic/src/lib.rs")
        manifest = work / "crates/remains-client/Cargo.toml"
        manifest.write_bytes(manifest.read_bytes().replace(b'"RemainsRust"', b'"IntegrationProbe"'))
        subprocess.run(["cargo", "build", "--release", "--locked", "-p", "remains-client",
                        "--target-dir", target, "--config", "profile.release.package.remains-logic.opt-level=0"],
                       cwd=work, check=True)
        exe = target / "release" / ("IntegrationProbe.exe" if os.name == "nt" else "IntegrationProbe")
        run = subprocess.run([exe, "--game-dir", game, "--smoke-test"], cwd=work,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=180,
                             creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        (target / "integration.log").write_bytes(run.stdout)
        run.check_returncode()
        log = run.stdout.decode("utf8", errors="replace")
        scenes = re.findall(r"^OK (F\d+|G) /", log, re.M)
        if scenes != "F1 F2 F3 F4 F7 F8 F9 F10 F11 G".split():
            raise ValueError(f"Incomplete smoke run {scenes}, see target/integration.log")
        hits = sorted(set(re.findall(r"^HIT (.+)$", log.replace("\r", ""), re.M)))
        if not hits:
            raise ValueError("No function entries recorded")
        links = sorted(set(re.findall(r"^LINK (.+)$", log.replace("\r", ""), re.M)))
        if not links:
            raise ValueError("No Runtime calls recorded")
        (ROOT / "Docs/client-links.txt").write_bytes(("\n".join(links)+"\n").encode())
        (ROOT / "Docs/client-hits.txt").write_bytes(("\n".join(hits)+"\n").encode())
        print(len(hits), "distinct annotation records across", len(scenes), "scenes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("game", type=Path)
    capture(parser.parse_args().game.resolve(strict=True))
