# Lote de autorizacion F0-08 — Equipo B (para firmar por El Presidente)

**Estado:** firmado por El Presidente el 2026-12-06 (registro `equipo-b-f0-08`, expira 2026-12-13). Implementados los tramos 1-3 en las ramas `kaizen/equipo-b-f0-08-{dlp,push,gates}`; ver `PLAN-IMPLEMENTACION.md`.
**Motivo:** implementar las decisiones ADR-0041 a ADR-0044 y las correcciones de gates que el analisis identifico como bloqueantes.
**Autoridad:** El Presidente (A), con veto de `security` y `cumplimiento-panama` (ADR-0002). Caducidad propuesta: 7 dias (recomendacion de security). Revocable con `kaizen-authorize.sh revoke`. Un solo PR.

## Alcance por archivo (rutas protegidas L-4)

| Archivo | Cambio previsto | Decision |
| --- | --- | --- |
| `opencode.json` | Retirar `git push*`, `git merge*` y `git rebase*` de los permisos de agente; denegacion explicita | ADR-0041 |
| `AGENTS.md`, `CLAUDE.md`, `GEMINI.md` | Alinear: los agentes no publican; el orquestador publica | ADR-0041 |
| `.kaizen/RULES.md` (K-12), `.kaizen/loop/LOOP.md` (L-3) | Sustituir la autonomia de push por la referencia a ADR-0041 | ADR-0041 |
| `README.md` | Alinear la regla de publicacion y las cifras (293 pruebas, VERSION 1.3.2) | ADR-0041 / F0-04 |
| `docs/kaizen/adr/0023-autonomia-de-push-y-correccion.md` | Marcar como sustituido por ADR-0041 | ADR-0041 |
| `tests/run.sh` | Sustituir las aserciones de autonomia de push por aserciones de denegacion; calcular el numero de agentes en vez de fijar 91 | ADR-0041 / F0-04 |
| `.kaizen/config.env` | Ampliar `KZ_SRC_GLOBS` para cubrir `crates workers schemas deploy` | F0-02 / F0-08 |
| `.github/workflows/kaizen-gates.yml` | Toolchain fijado con Rust y `jq`; reducir `contents: write` | F0-04 |
| `.github/workflows/kaizen-loop.yml` | Corregir la supresion `|| :` sin referencia de issue (S-10) | F0-04 |
| `.github/workflows/kaizen-security.yml` | Fijar `GITLEAKS_VERSION` para que el gate de secretos sea ejecutable | F0-04 |
| `.kaizen/knowledge/sources.json`, `.kaizen/org/knowledge/SOURCES.md` | ID canonico por norma, alias deprecado, `sha256` y `retrieved`; nivel V solo con `verified_by` humano | ADR-0043 |
| `scripts/kaizen-knowledge` | `cite-check` que acepte IDs canonicos, con prueba que falle antes | ADR-0043 |
| `scripts/kaizen-runtime`, `scripts/kaizen-team` | Bloqueo por `(agente, hash de prompt)` y `done` solo con `evidence_ref` de otro rol | F0-10 / F0-11 (postmortem A-1..A-3) |
| `scripts/kaizen-vault` | DLP fail-closed en `cmd_redact` | veto de security / F2-07 |

## Denegaciones que el lote NO habilita

Push a `main` ni a ninguna rama por agente (ADR-0041), `--no-verify`, `rm -rf`, lectura de `.env` o credenciales, modificacion de `SECURITY-RULES.md` o `patterns.txt`, desactivar gates, instalar dependencias nuevas sin S-9, gasto, pagos, despliegues, inferencia externa ni acciones regulatorias.

## Pruebas exigidas en el mismo PR

1. `git push`, `git merge` y `git rebase` desde agente quedan denegados (falla antes, pasa despues).
2. Una tarea no pasa a `done` sin `evidence_ref` verificada por otro rol.
3. Dos instancias con el mismo `(agente, hash de prompt)`: solo una corre.
4. `cite-check` devuelve al menos 1 cita valida con `PA-001`.
5. `cmd_redact` con la boveda no disponible termina con rc distinto de 0 y no emite texto.
6. `bash tests/run.sh` y `./scripts/kaizen check` en verde; ningun test borrado para pasar.

## Comando de referencia para El Presidente (no ejecutado por el equipo)

```
contrib/fastpath/kaizen-authorize.sh create --id equipo-b-f0-08 \
  --scope 'git add ,git commit,scripts/kaizen check,bash tests/run.sh' \
  --days 7 \
  --reason 'Equipo B: implementar ADR-0041..0044 en rutas protegidas' \
  --evidence 'El Presidente, 2026-12-06: D-1 a D-4 aprobadas'
```

El alcance del mecanismo es por prefijo de comando, no por ruta de archivo: el listado de archivos anterior es el compromiso de alcance del PR. **No incluye `git push`** (ADR-0041). Revocacion: `contrib/fastpath/kaizen-authorize.sh revoke --id equipo-b-f0-08`.
