# Blackboard: equipo-b-plataforma-unificada

Solo hechos con `source_ids` verificados o salida de comando reproducible.


## Hechos verificados por kaizen-equipo con comandos propios (2026-12-05)

Solo entra aqui lo reejecutado por el coordinador. Lo reportado por un rol y no reejecutado vive en `research/<rol>.md`.

| # | Hecho | Evidencia (comando y salida real) |
| --- | --- | --- |
| H-01 | `opencode.json` permite a los agentes `git push*`, `git merge*` y `git rebase*` | `sed -n '34,39p' opencode.json` muestra las tres reglas con `effect: allow` |
| H-02 | `cmd_redact` de `kaizen-vault` ignora cualquier excepcion al cargar secretos | `sed -n '276,283p' scripts/kaizen-vault` muestra `except Exception: pass` |
| H-03 | `cite-check` no reconoce los IDs de `SOURCES.md` | `./scripts/kaizen-knowledge cite-check .kaizen/org/knowledge/SOURCES.md` devuelve `citas válidas: 0` sobre 54 fuentes `verified` |
| H-04 | Tres cifras distintas de agentes | `ls .opencode/agents` = 82; `ls .kaizen/org/prompts/*.md` = 92; `grep -c '"id"' .kaizen/org/registry.json` = 91 |
| H-05 | `SOURCES.md` tiene 54 fuentes `verified` y 4 `pending`; `sources.json` tiene 4 fuentes, todas nivel `I` | `grep -c '| verified |' .kaizen/org/knowledge/SOURCES.md` devuelve 54 y `grep -c '| pending |'` devuelve 4; `grep -o '"status": *"[VSIN]"' .kaizen/knowledge/sources.json | sort | uniq -c` devuelve 4 con estado `I` |
| H-06 | La misma ley aparece con dos IDs y dos niveles | `SOURCES.md`: `PA-001` Ley 81/2019 `verified`; `sources.json:12`: `PA-LEG-000` con estado `I` |
| H-07 | `flock` existe en una sola linea de `kaizen-runtime`, dentro de `cmd_once` | `grep -n 'flock' scripts/kaizen-runtime` devuelve solo la linea 49 |
| H-08 | Una tarea pasa a `done` con `rc=0`, sin campo de evidencia | `sed -n '186,192p' scripts/kaizen-runtime` |
| H-09 | El escaner de secretos da `ok` con cobertura cero cuando `HEAD` igual a `origin/main` | `./scripts/kaizen-security check origin/main HEAD` devuelve `0 commits scanned` y `kaizen-security: ok` |
| H-10 | Numeracion de ADR duplicada de 0031 a 0036 y huecos de 0011 a 0015; ultimo numero 0040 | `ls docs/kaizen/adr | grep -oE '^[0-9]{4}' | sort | uniq -d` |
| H-11 | El ratchet no cubre codigo Rust | `.kaizen/config.env:12` fija `KZ_SRC_GLOBS="scripts tests"`; `scripts/kaizen:8` tiene como defecto `src lib app pkg crates` |
| H-12 | `kaizen-invoke` detecta 3 clientes; `agy` esta instalado y `antigravity` no | `./scripts/kaizen-invoke check` devuelve `count: 3`; `command -v agy` devuelve una ruta |
| H-13 | Ledger de tokens: 15328 registros, 15323 con 0 tokens; coste total autodeclarado | `./scripts/kaizen-tokens snapshot`; conteo con `jq` sobre `.kaizen/finops/token-ledger.jsonl` |
| H-14 | No hay postmortem del incidente del 24 de noviembre | `ls docs/kaizen/postmortems/` devuelve solo `_TEMPLATE.md` |
| H-15 | El hash del registro de autorizacion por lote solo se calcula al crear | `grep -n 'record_sha256\|sha256' contrib/fastpath/kaizen-authorize.sh` devuelve solo las lineas 54 a 56 |
| H-16 | `GEMINI.md` declara precedencia sobre `AGENTS.md` | `sed -n '1p' GEMINI.md` |
| H-17 | Delegacion a profundidad 2 rechazada por el host | Mismo error en 8 informes de `research/`; `KR_MAX_DEPTH=3` en `.kaizen/team/runtime.env` |

Registro de fallos de esta coordinacion, sin omitir: (a) el primer intento de escribir el outbox con una funcion de shell genero 15 archivos invalidos, ya borrados, y ejecuto como comandos varias lineas de evidencia, todas de solo lectura y sin archivos sueltos; se rehizo con un script de Python. (b) La instruccion "escribe unicamente tu archivo" impidio que los especialistas registraran sus hallazgos en el outbox; los registro despues el coordinador. (c) Seis especialistas terminaron por limite de cuota del proveedor; cuatro frentes se relanzaron una sola vez.
