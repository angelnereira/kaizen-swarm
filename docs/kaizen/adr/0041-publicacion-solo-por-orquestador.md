# ADR-0041: Publicacion solo por el orquestador (sustituye a ADR-0023)

Estado: aceptado
Fecha: 2026-12-06
Aprobado por: El Presidente (respuesta a las preguntas D-1..D-4 del Equipo B)
Proyecto: `equipo-b-plataforma-unificada`

## Contexto
El ADR-0023 permitia a los agentes hacer commit, push a ramas `kaizen/*` y abrir PRs por iniciativa propia. El analisis del Equipo B encontro que la configuracion ejecutable (`opencode.json:36-38`) permite ademas `git push*`, `git merge*` y `git rebase*` sin excluir `main`, mientras `README.md`, `PROTOCOL.md`, `CLAUDE.md` y `GEMINI.md` sostienen otra regla. El plan de plataforma pedia ademas una prueba de "el agente no hace push", incompatible con el ADR-0023. Security emitio un hallazgo CRITICAL con veto BLOCK (outbox `equipo-b-opencode-push-merge-allow-vs-k12.md`).

El Presidente decidio el 2026-12-06, en respuesta a D-1: **sustituir ADR-0023 por publicacion solo por el orquestador**. Es un cambio de autonomia y por eso queda en ADR nuevo (L-3/L-4).

## Decision
1. **Este ADR sustituye al ADR-0023.** Los agentes no hacen commit/push ni abren PR por iniciativa propia. La publicacion la ejecuta el orquestador, como via auditada.
2. Se mantiene la prohibicion absoluta de push directo a `main` y de fusion sin gates, ahora aplicada a todo push de agente.
3. Las correcciones proactivas siguen existiendo como propuestas con evidencia (`source_ids` o comando reproducible, K-10); el orquestador las publica tras los gates.
4. La implementacion toca rutas protegidas y exige el lote `F0-08` con alcance, caducidad y revocacion, en un solo PR. Hasta entonces ningun archivo protegido se modifica.
5. La capa de permisos debe negar `git push*`, `git merge*` y `git rebase*` a los agentes; la denylist de `contrib/fastpath/kaizen-authorize.sh` se mantiene como denegacion incondicional que ninguna politica puede anular.

## Alternativas consideradas
- Mantener ADR-0023 y solo excluir `main`, merge y rebase en `opencode.json`: era la recomendacion de facilitador y architect. Descartada por El Presidente.
- Aplazar y mantener el BLOCK: descartada; dejaba el proyecto sin poder iniciar F0.

## Consecuencias
- Los agentes pierden la capacidad de publicar por iniciativa propia; la proactividad se canaliza como propuesta con evidencia y publicacion orquestada.
- Hay que alinear `opencode.json`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `README.md`, `.kaizen/RULES.md` (K-12), `.kaizen/loop/LOOP.md` (L-3) y las pruebas que afirmaban autonomia de push. `PROTOCOL.md` ya decia que el push esta denegado al agente.
- Los tests que verificaban "push autonomo gobernado" deben sustituirse por pruebas de denegacion, con referencia a este ADR; no se borran para hacer pasar CI (L-10).
- Queda bloqueada cualquier fusion de F2-03, F2-06, F6-03 y F6-05 hasta que las pruebas de denegacion y de DLP fail-closed existan (veto de security).

## Como se verificara
- Prueba de tabla de verdad: `git push`, `git merge` y `git rebase` desde un agente son denegados; falla con la configuracion actual y pasa despues.
- `bash tests/run.sh` y `./scripts/kaizen check` en verde con la nueva regla; ningun test eliminado.
- Lote `F0-08` con alcance por comando, caducidad de 7 dias, revocable, y registro con hash verificado en lectura.

## Referencias
- `decisions/DEC-002-*` (decision de El Presidente); `research/security.md`, `research/facilitador-equipo.md` (tres posturas).
- Fuentes verificadas: `ISO-001`, `NIST-001`, `OWASP-001` (corte 2026-11-21), como marco de control de acceso; no sustituyen la revision humana de seguridad.


## Excepcion unica acotada (2026-12-11)

El Presidente autorizo, como excepcion unica y no como cambio general de esta regla, la publicacion directa a `origin/main` del arbol auditado del Equipo B (rama `kaizen/equipo-b-f0-08-gates` + commit companero saneado), con ejecutor humano (El Presidente como orquestador), gates en verde sobre ese tip y alcance limitado al proyecto equipo-b. Quedan excluidos los proyectos locales ajenos y los cambios fuera del lote F0-08. Registro: decision `DEC-006-excepcion-publicacion-directa-ma.md` del proyecto equipo-b, auditoria `research/publicacion-audit.md` (BLOCK al barrido, con condiciones) y entrada de diario del 2026-12-11. ADR-0041 sigue vigente sin cambios para todo lo demas; rollback por revert, nunca force push.
