#!/usr/bin/env python3
"""Adaptador OpenCode mínimo (Fase 2). No contiene lógica de negocio de Kaizen."""
from __future__ import annotations
import json, os, shutil, subprocess, sys
from pathlib import Path

def _root():
    try:
        return Path(subprocess.check_output(['git','rev-parse','--show-toplevel'], text=True, stderr=subprocess.DEVNULL).strip())
    except Exception:
        return Path.cwd()

def _run(cmd, timeout=10):
    try:
        cp = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
        return {"ok": cp.returncode == 0, "exit": cp.returncode, "out": (cp.stdout or cp.stderr).strip()[:500]}
    except Exception as e:
        return {"ok": False, "error": str(e)[:300]}

def discover():
    path = shutil.which("opencode")
    return {"runtime": "opencode", "found": bool(path), "path": path}

def health():
    d = discover()
    if not d["found"]:
        return {"runtime":"opencode","ok":False,"status":"missing","detail":"opencode no encontrado en PATH"}
    v = _run([d["path"], "--version"])
    return {"runtime":"opencode","ok":v.get("ok",False),"status":"ok" if v.get("ok") else "error","version":v.get("out"),"path":d["path"]}

def configure():
    # Minimal: ensure runtime config exists; real agent/profile install is environment-specific.
    root = _root()
    cfg = root/".kaizen/runtimes/opencode.json"
    return {"runtime":"opencode","ok":cfg.exists(),"status":"ok" if cfg.exists() else "missing-config","config":str(cfg)}

def start(task=None, context=None):
    # Partial: delegate to opencode run; real orchestration stays in kaizen-runtime/loop.
    d = discover()
    if not d["found"]:
        return {"runtime":"opencode","ok":False,"status":"missing"}
    prompt = (context or {}).get("prompt") or (task or {}).get("prompt") or ""
    if not prompt:
        return {"runtime":"opencode","ok":False,"status":"no-prompt","detail":"start requiere prompt/contexto; usar kaizen-loop/kaizen-runtime"}
    cmd = [d["path"], "run", prompt]
    return {"runtime":"opencode","ok":None,"status":"delegated","cmd":cmd[:2],"note":"ejecucion delegada; resultado real lo reporta el orquestador"}

def status(execution_id=None):
    return {"runtime":"opencode","execution_id":execution_id,"status":"unknown","note":"seguimiento de ejecucion se completa en Fase 7"}

def cancel(execution_id=None):
    return {"runtime":"opencode","execution_id":execution_id,"ok":False,"status":"not-implemented"}

def collect_result(execution_id=None):
    return {"runtime":"opencode","execution_id":execution_id,"status":"not-implemented"}

def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "health"
    fns = {"discover":discover,"health":health,"configure":configure,"start":start,"status":status,"cancel":cancel,"collect_result":collect_result}
    fn = fns.get(cmd)
    if not fn:
        print(json.dumps({"ok":False,"error":"unknown command","commands":list(fns)}))
        sys.exit(2)
    if cmd == "start":
        payload = json.loads(sys.stdin.read() or "{}") if not sys.stdin.isatty() else {}
        print(json.dumps(fn(payload.get("task"), payload.get("context")), ensure_ascii=False))
    elif cmd in ("status","cancel","collect_result"):
        print(json.dumps(fn(sys.argv[2] if len(sys.argv)>2 else None), ensure_ascii=False))
    else:
        print(json.dumps(fn(), ensure_ascii=False))

if __name__ == "__main__":
    main()
