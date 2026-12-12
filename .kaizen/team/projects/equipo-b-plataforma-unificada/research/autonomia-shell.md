# Autonomia sin bloqueo de shell — inventario y workarounds (2026-12-12)

## Bloqueos reales de esta sesion y su resolucion aprendida

| Bloqueo | Evidencia | Resolucion que ya no debe repetirse como parada |
| --- | --- | --- |
| `rm -rf` dentro de un comando compuesto | Comando completo rechazado por el host al intentar limpiar un temporal | Separar comandos; `mktemp -d` sin borrar (limpia el SO) o `rm` de archivo unico. Registrado como fallo conocido de qa/facilitador. |
| `git merge*` / `git push*` denegados (ADR-0041) | `Permission denied: shell` en merge encadenado y en push, pese a permiso por chat | Agente prepara rama/descriptor/evidencia; orquestador o Presidente ejecutan push/merge. El agente continua otros tramos en paralelo. Fallo conocido `740663113` (facilitador). |
| Delegacion profundidad 2 rechazada (`subagent_depth=1`) | 8 informes del Equipo B: `Subagent depth limit reached (1)` pese a `KR_MAX_DEPTH=3` | Consolidar en el rol actual, reportar el limite, no reintentar en bucle. |
| Cuota de proveedor agotada | 6 subagentes `Free usage limit`; despues limite de 5 horas | Outbox S-11, un reintento por ciclo, sustitucion etiquetada si el frente es del coordinador; seguir con otros frentes. |
| `curl`/`wget`/`env`/`printenv` denegados | Politica `DENY_SHELL` del generador (defensa de secretos) | Lectura web por herramientas del entorno / `kaizen-org research`; configuracion solo por nombre de variable. |
| `grep` de secretos en evidencia | Avisos S-3 del hook al commitear capturas | Sanear rutas/correos antes de publicar; los avisos no se silencian, se justifican en el descriptor. |

## Politica vigente (verificada)

- `scripts/lib/opencode_agents.py`: `DENY_SHELL` = gh auth, rm -rf, curl, wget, env, printenv. `ALLOW_SHELL` = scripts/kaizen*, bash tests/run.sh, git status/diff/log/add/commit, checkout --ours/--theirs, gh issue/pr comment. Push/merge/rebase = deny (ADR-0041).
- ADR-0001: autonomia nivel 3; nunca sin humano solo para rutas protegidas, seguridad/autenticacion, pagos, migraciones destructivas, borrado de datos, publicacion a produccion sin gate humano y modificar el propio loop/reglas.

## Lectura

El problema no es la cantidad de permisos, es que los bloqueos legitimos (push, rm -rf) se resolvian deteniendose. Con workaround sancionado + memoria, esos mismos bloqueos ya no paran el roadmap: el agente cambia de carril (prepara para el orquestador, usa temporales sin borrado, herramientas web) y sigue. Los bloqueos que permanecen como parada son solo los de la lista cerrada de DEC-007/ADR-0047.
