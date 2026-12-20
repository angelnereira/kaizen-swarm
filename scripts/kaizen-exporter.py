#!/usr/bin/env python3
"""Exporter Prometheus del estado real de la comunidad Kaizen.

Lee archivos versionados/de estado del framework; no ejecuta agentes, no lee secretos.
Expone /metrics y /health en 127.0.0.1 por defecto.
"""
import datetime
import glob
import http.server
import json
import os
import re
import sys
import time

ROOT = os.environ.get("KAZEN_ROOT", os.getcwd())


def conf():
    d = {}
    p = os.path.join(ROOT, ".kaizen/observability/observability.env")
    if os.path.exists(p):
        for line in open(p, encoding="utf-8"):
            line = line.strip()
            if line and not line.startswith("#") and "=" in line:
                k, v = line.split("=", 1)
                d[k] = v.strip().strip('"')
    return d


C = conf()
PORT = int(os.environ.get("KO_EXPORTER_PORT", C.get("KO_EXPORTER_PORT", "9101")))
BIND = os.environ.get("KO_EXPORTER_BIND", C.get("KO_EXPORTER_BIND", "127.0.0.1"))


def p(*parts):
    return os.path.join(ROOT, *parts)


def esc(s):
    return str(s).replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")


class Registry:
    def __init__(self):
        self.lines = []

    def gauge(self, name, value, labels=None, help_text=None):
        if help_text and name not in self._help:
            self.lines.append(f"# HELP {name} {help_text}")
            self.lines.append(f"# TYPE {name} gauge")
            self._help.add(name)
        lab = ""
        if labels:
            lab = "{" + ",".join(f'{k}="{esc(v)}"' for k, v in sorted(labels.items())) + "}"
        self.lines.append(f"{name}{lab} {value}")

    _help = set()

    def render(self):
        return "\n".join(self.lines) + "\n"


def jload(path, default):
    try:
        return json.load(open(path, encoding="utf-8"))
    except Exception:
        return default


def load_json_objects(path):
    """Lee JSONL normal o objetos JSON impresos en varias lineas (kaizen-team handoffs)."""
    text = open(path, encoding="utf-8", errors="replace").read()
    dec = json.JSONDecoder()
    out, i = [], 0
    while i < len(text):
        while i < len(text) and text[i].isspace():
            i += 1
        if i >= len(text):
            break
        try:
            obj, end = dec.raw_decode(text, i)
        except ValueError:
            i += 1
            continue
        if isinstance(obj, dict):
            out.append(obj)
        i = end
    return out

def collect():
    r = Registry()
    version = open(p("VERSION"), encoding="utf-8").read().strip() if os.path.exists(p("VERSION")) else "0.0.0"
    r.gauge("kaizen_build_info", 1, {"version": version}, "Build de la comunidad Kaizen")
    prompts = [x for x in glob.glob(p(".kaizen/org/prompts/*.md")) if not x.endswith("_template.md")]
    r.gauge("kaizen_agents_total", len(prompts), help_text="Definiciones de agentes")
    cat = jload(p(C.get("KO_CATALOG", ".kaizen/catalog/catalog.json")), {})
    r.gauge("kaizen_rea_tools_total", cat.get("stats", {}).get("rea_tools", 0), help_text="Herramientas REA del catálogo")
    gov = jload(p(".kaizen/gov/governance.json"), {})
    r.gauge("kaizen_processes_total", len(gov.get("processes", {})), help_text="Procesos de gobernanza")

    projects = []
    for state in glob.glob(p(C.get("KO_TEAM_PROJECTS", ".kaizen/team/projects"), "*", "state.json")):
        s = jload(state, {})
        if not s:
            continue
        slug = s.get("slug", os.path.basename(os.path.dirname(state)))
        projects.append(slug)
        r.gauge("kaizen_project_stage", 1, {"project": slug, "stage": s.get("stage", "?")}, "Etapa actual del proyecto")
        d = os.path.dirname(state)
        tasks = jload(os.path.join(d, "tasks.json"), [])
        by = {}
        for t in tasks if isinstance(tasks, list) else []:
            k = (t.get("owner", "?"), t.get("status", "?"))
            by[k] = by.get(k, 0) + 1
        for (owner, status), n in by.items():
            r.gauge("kaizen_tasks", n, {"project": slug, "owner": owner, "status": status}, "Tareas por agente y estado")
        try:
            hand = load_json_objects(os.path.join(d, "handoffs.jsonl"))
        except Exception:
            hand = []
        hb = {}
        for h in hand:
            hb[h.get("status", "?")] = hb.get(h.get("status", "?"), 0) + 1
        for status, n in hb.items():
            r.gauge("kaizen_handoffs", n, {"project": slug, "status": status}, "Handoffs por estado")
        db = {}
        for f in glob.glob(os.path.join(d, "decisions", "*.md")):
            txt = open(f, encoding="utf-8", errors="replace").read()
            st = re.search(r"^status:\s*(\S+)", txt, re.M)
            db[st.group(1) if st else "unknown"] = db.get(st.group(1) if st else "unknown", 0) + 1
        for status, n in db.items():
            r.gauge("kaizen_decisions", n, {"project": slug, "status": status}, "Decisiones registradas")
    r.gauge("kaizen_projects_total", len(projects), help_text="Proyectos activos del equipo")

    ob = {}
    for f in glob.glob(p(C.get("KO_OUTBOX_DIR", ".kaizen/loop/outbox"), "*.md")):
        txt = open(f, encoding="utf-8", errors="replace").read()
        m = re.search(r"^kind:\s*(\S+)", txt, re.M)
        k = m.group(1) if m else "unknown"
        ob[k] = ob.get(k, 0) + 1
    for kind, n in ob.items():
        r.gauge("kaizen_outbox_findings", n, {"kind": kind}, "Hallazgos del outbox S-11")

    base = jload(p(C.get("KO_EVAL_DIR", ".kaizen/evals"), "baseline.json"), {})
    r.gauge("kaizen_eval_baseline_average", base.get("average", 0), help_text="Promedio de la línea base de calidad")
    for aid, score in (base.get("agents") or {}).items():
        r.gauge("kaizen_eval_score", score, {"agent": aid}, "Puntuación de la definición del agente")

    for f in glob.glob(p(C.get("KO_LEARNING_DIR", ".kaizen/learning"), "lessons", "*", "*.md")):
        aid = os.path.basename(os.path.dirname(f))
        txt = open(f, encoding="utf-8", errors="replace").read()
        m = re.search(r"^occurrences:\s*(\d+)", txt, re.M)
        r.gauge("kaizen_learning_lessons", int(m.group(1)) if m else 1,
                {"agent": aid, "fingerprint": os.path.basename(f)[:-3]}, "Lecciones aprendidas por agente")

    # Incentivo ponderado (score medio por agente).
    inc = os.environ.get("KI_LEDGER", ".kaizen/incentives/ledger.jsonl")
    ipath = inc if os.path.isabs(inc) else p(inc)
    if os.path.exists(ipath):
        agg = {}
        for line in open(ipath, encoding="utf-8"):
            try:
                rec = json.loads(line)
            except Exception:
                continue
            a = rec.get("agent", "?")
            s = agg.setdefault(a, {"sum": 0.0, "n": 0})
            s["sum"] += rec.get("score", 0) or 0
            s["n"] += 1
        for a, s in agg.items():
            r.gauge("kaizen_incentive_score", s["sum"] / max(1, s["n"]), {"agent": a},
                    "Score ponderado de comportamiento proactivo")

    # Economía de tokens (ledger local; sin inventar datos si no hay registros).
    ledger = os.environ.get("KT_LEDGER", ".kaizen/finops/token-ledger.jsonl")
    lpath = ledger if os.path.isabs(ledger) else p(ledger)
    if os.path.exists(lpath):
        agg = {}
        for line in open(lpath, encoding="utf-8"):
            try:
                rec = json.loads(line)
            except Exception:
                continue
            a = rec.get("agent", "?")
            s = agg.setdefault(a, {"in": 0, "out": 0, "cost": 0.0, "saved": 0, "n": 0})
            s["in"] += rec.get("input", 0)
            s["out"] += rec.get("output", 0)
            s["cost"] += rec.get("cost_usd", 0) or 0
            s["saved"] += rec.get("saved_estimate", 0) or 0
            s["n"] += 1
        for a, s in agg.items():
            r.gauge("kaizen_tokens_input_total", s["in"], {"agent": a}, "Tokens de entrada registrados")
            r.gauge("kaizen_tokens_output_total", s["out"], {"agent": a}, "Tokens de salida registrados")
            r.gauge("kaizen_tokens_cost_usd", s["cost"], {"agent": a}, "Coste estimado registrado")
            r.gauge("kaizen_tokens_saved_estimate", s["saved"], {"agent": a}, "Ahorro estimado contra línea base")
            r.gauge("kaizen_token_tasks_total", s["n"], {"agent": a}, "Tareas con consumo medido")


    # Graphify (capa estructural): estado local del grafo, sin ejecutar agentes ni red.
    gmanifest = p("graphify-out", "manifest.json")
    ggraph = p("graphify-out", "graph.json")
    greport = p("graphify-out", "GRAPH_REPORT.md")
    gpresent = 1 if os.path.exists(ggraph) else 0
    r.gauge("kaizen_graph_present", gpresent, help_text="Existe graphify-out/graph.json")
    r.gauge("kaizen_graph_report_present", 1 if os.path.exists(greport) else 0,
            help_text="Existe graphify-out/GRAPH_REPORT.md")
    gm = jload(gmanifest, {})
    if gm:
        r.gauge("kaizen_graph_manifest_present", 1, help_text="Existe manifest.json de Graphify")
        r.gauge("kaizen_graph_nodes_total", gm.get("nodes", 0) or 0, help_text="Nodos en el grafo Graphify")
        r.gauge("kaizen_graph_edges_total", gm.get("edges", 0) or 0, help_text="Aristas en el grafo Graphify")
        gen = gm.get("generated_at", "")
        age = 0
        if gen:
            try:
                t0 = datetime.datetime.fromisoformat(str(gen).replace("Z", "+00:00"))
                age = max(0, (datetime.datetime.now(datetime.timezone.utc) - t0).total_seconds())
            except Exception:
                age = 0
        r.gauge("kaizen_graph_age_seconds", age, help_text="Edad del grafo Graphify en segundos")
        r.gauge("kaizen_graph_build_info", 1, {
            "commit": str(gm.get("git_commit", ""))[:12],
            "branch": str(gm.get("git_branch", "")),
            "backend": str(gm.get("backend", ""))
        }, "Metadata del último build de Graphify")
    else:
        r.gauge("kaizen_graph_manifest_present", 0, help_text="Existe manifest.json de Graphify")

    # Proyectos hermanos: monitoreo central de otros repos con Kaizen instalado.
    if C.get("KO_MONITOR_SIBLINGS", "1") == "1":
        parent = os.path.dirname(ROOT)
        for repo in sorted(glob.glob(os.path.join(parent, "*"))):
            if not os.path.isdir(repo) or os.path.abspath(repo) == os.path.abspath(ROOT):
                continue
            if not os.path.isdir(os.path.join(repo, ".kaizen")):
                continue
            label = os.path.basename(repo)
            for state in glob.glob(os.path.join(repo, ".kaizen/team/projects", "*", "state.json")):
                s = jload(state, {})
                if not s:
                    continue
                slug = s.get("slug", os.path.basename(os.path.dirname(state)))
                r.gauge("kaizen_sibling_project_stage", 1,
                        {"repo": label, "project": slug, "stage": s.get("stage", "?")},
                        "Etapa de proyectos en repos hermanos")
                d = os.path.dirname(state)
                tasks = jload(os.path.join(d, "tasks.json"), [])
                for t in tasks if isinstance(tasks, list) else []:
                    r.gauge("kaizen_sibling_tasks", 1,
                            {"repo": label, "project": slug, "owner": t.get("owner", "?"),
                             "status": t.get("status", "?")}, "Tareas en repos hermanos")
            kinds = {}
            for f in glob.glob(os.path.join(repo, ".kaizen/loop/outbox", "*.md")):
                txt = open(f, encoding="utf-8", errors="replace").read()
                m = re.search(r"^kind:\s*(\S+)", txt, re.M)
                k = m.group(1) if m else "unknown"
                kinds[k] = kinds.get(k, 0) + 1
            for kind, n in kinds.items():
                r.gauge("kaizen_sibling_outbox_findings", n, {"repo": label, "kind": kind},
                        "Hallazgos en repos hermanos")
            base2 = jload(os.path.join(repo, ".kaizen/evals/baseline.json"), {})
            r.gauge("kaizen_sibling_eval_average", base2.get("average", 0), {"repo": label},
                    "Calidad de agentes en repos hermanos")

    # Actividad en tiempo real: último ciclo de cada equipo desde last.json y logs.
    for lf in glob.glob(p(C.get("KO_RUNTIME_DIR", ".kaizen/team/runtime"), "*.log")):
        team = os.path.basename(lf)[16:-4] if len(os.path.basename(lf)) > 20 else "?"
        name = os.path.basename(lf)
        m = re.search(r"^\d{8}-\d{6}-(.+)\.log$", name)
        if m:
            team = m.group(1)
        txt = open(lf, encoding="utf-8", errors="replace").read()
        agents = re.findall(r"agente=(\S+)\s+rc=(-?\d+)", txt)
        for agent, rc in agents:
            r.gauge("kaizen_agent_last_rc", int(rc), {"agent": agent, "team": team}, "Código del último ciclo del agente")
            r.gauge("kaizen_agent_events_total", 1, {"agent": agent, "team": team, "rc": rc},
                    "Eventos de agente observados en logs locales")
        # Duración: desde el inicio del ciclo hasta la línea del agente (solo lectura de timestamps).
        stamped = re.findall(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ).*?agente=(\S+)\s+rc=(-?\d+)", txt, re.M)
        for ts, agent, rc in stamped:
            try:
                t0 = datetime.datetime.fromisoformat(ts.replace("Z", "+00:00"))
                # La duración se deriva del evento previo del mismo ciclo.
                prev = re.search(r"^(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ).*?ciclo equipo=" + re.escape(team), txt, re.M)
                if prev:
                    p0 = datetime.datetime.fromisoformat(prev.group(1).replace("Z", "+00:00"))
                    dur = max(0, (t0 - p0).total_seconds())
                    r.gauge("kaizen_agent_event_duration_seconds", dur, {"agent": agent, "team": team},
                            "Segundos del evento del agente en el ciclo")
            except Exception:
                pass
        age = max(0, int(time.time() - os.path.getmtime(lf)))
        r.gauge("kaizen_team_log_age_seconds", age, {"team": team}, "Segundos desde el último log del equipo")

    for f in glob.glob(p(C.get("KO_RUNTIME_DIR", ".kaizen/team/runtime"), "last.json")):
        try:
            d = json.load(open(f, encoding="utf-8"))
            team = d.get("team", "?")
            r.gauge("kaizen_runtime_cycle_rc", d.get("rc", -1), {"team": team}, "RC del último ciclo")
            ts = d.get("ts", "")
            if ts:
                dt = datetime.datetime.fromisoformat(ts.replace("Z", "+00:00"))
                age = max(0, int((datetime.datetime.now(datetime.timezone.utc) - dt).total_seconds()))
                r.gauge("kaizen_runtime_cycle_age_seconds", age, {"team": team}, "Edad del último ciclo")
        except Exception:
            pass

    # Estado del gate kaizen check desde el artefacto de evidencia, si existe.
    chk = p("docs/kaizen/team/adopcion-kaizen-opencode/check-inicial.md")
    if os.path.exists(chk):
        txt = open(chk, encoding="utf-8", errors="replace").read()
        m = re.search(r"Código de salida:\s*(-?\d+)", txt)
        if m:
            r.gauge("kaizen_check_last_rc", int(m.group(1)), help_text="RC del último kaizen check registrado")
    return r.render()


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path.startswith("/health"):
            body = b'{"ok":true}\n'
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
        elif self.path.startswith("/metrics"):
            body = collect().encode()
            self.send_response(200)
            self.send_header("Content-Type", "text/plain; version=0.0.4; charset=utf-8")
        else:
            body = b"not found\n"
            self.send_response(404)
            self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, fmt, *args):
        sys.stderr.write("[kaizen-exporter] %s %s\n" % (self.command, self.path))


if __name__ == "__main__":
    server = http.server.ThreadingHTTPServer((BIND, PORT), Handler)
    sys.stderr.write(f"[kaizen-exporter] {BIND}:{PORT} /metrics /health\n")
    server.serve_forever()
