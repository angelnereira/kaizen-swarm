# Diario — verificador-evidencias — 2026-11-24T03:58Z

## Tarea

`Recurrencia — trazabilidad de SOURCES.md rota tras nueva modificación (hash 11e96012)` — proyecto `equipo-central`, KPI `una decisión verificada por ciclo`, ciclo `EQC-2026-11-24-C8`.

## Decisión

Dictamen **BLOCK** (`REV-VERIF-TRAZ-2026-11-24`) sobre el uso como evidencia vigente de los digests de `verificador-evidencias`, `monitor-gaceta` y `cumplimiento-panama`; los marco como `stale`. Decisión verificada `DEC-006` cierra el KPI del ciclo con `source_ids`, fecha de corte y responsable, **sin** `kaizen-team verify` (auto-marca, S-11 `kt-verify-auto-verified-1`). La regeneración se escala a ADR humano (L-4): este rol solo valida y reporta (K-10).

## Evidencia (comandos y resultados reales)

| Comando | Resultado |
| --- | --- |
| `sha256sum .kaizen/org/knowledge/SOURCES.md` | `11e960129d7e6f6f…` (RC 0) |
| `stat -c '%y' .kaizen/org/knowledge/SOURCES.md` | `2026-11-24T03:12:11Z` (RC 0) — nueva modificación frente al `2026-11-22T06:39:39Z` previo |
| `grep -rniE '11e96012\|8b11e0a8\|1242d7f7' .kaizen/org/knowledge/digests/*.md` | `verificador-evidencias.md:4` y `monitor-gaceta.md:4` → `8b11e0a8b083`; `cumplimiento-panama.md:7` → `1242d7f76ba8` (RC 0) |
| `grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl` | líneas 5/19/23 obsoletas, `fed_at` 2026-11-22; sin `11e96012` (RC 0) |
| `grep -nE '^\| *(LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001) *\|' .kaizen/org/knowledge/SOURCES.md` | 4 filas `verified` (RC 0) |
| `scripts/kaizen-eval check \| tail -3` | `agentes=81 promedio=99.3 minimo=70 bajo_minimo=0` (RC 0) |
| `scripts/kaizen-team check` | verde, 25 fuentes verificadas (RC 0) |
| `scripts/kaizen-team sync equipo-central` | `etapa=plan \| acuses=0 \| tareas=2 \| verificadas=4 \| bloqueadas=0` (RC 0) |
| `scripts/kaizen-gov can verificador-evidencias recommend` | `True` (RC 0) |

Comandos ejecutados en serie, sin concurrencia (lección `2637121106`). No se ejecutaron `kaizen-team verify`, `kaizen-meta drift` (stop-the-line) ni `kaizen-team assign`. No se leyeron credenciales (S-1/S-2).

## Resultado

- Recurrencia **confirmada y agravada**: mismo hash `11e96012…`, `mtime` más reciente, digests y manifest sin revalidar. REG-EV-05/07 violadas; REG-EV-01 bloquea su uso.
- Artefactos: `reviews/verificador-evidencias-recurrencia-sources-2026-11-24.md`, `decisions/DEC-006-Trazabilidad-SOURCES-hash-11e96012.md`, `handoff-recurrencia-sources-2026-11-24.md` + acuse propio `acks/MSG-FAC-2026-11-24-004-ack-verificador.md`, handoff saliente `MSG-VERIF-2026-11-24-001` (acuse de `knowledge-curator` pendiente, no fabricado), outbox S-11 `verificador-trazabilidad-sources-nueva-modificacion-20261124.md`.
- `tasks.json`: tarea en `ready`, lista para `knowledge-curator`/`qa` con deadline `2026-11-26T18:00:00Z`.
- Sin levantamiento: BLOCK técnico de arquitectura (ADR-0002), `stop-the-line`, aprobación humana de `DEC-001`; etapa `plan` sin cambio (L-17). Profundidad en tope (`KR_MAX_DEPTH=3`), sin delegación.

## Aprendizaje

Lección fingerprint **`1221879548`** aplicada y ahora en `occurrences: 2`. Registro `kaizen-learn record` y fallo conocido `3808492994`. Regla reforzada: un `mtime` nuevo con hash estable también invalida la fecha de corte; comparar siempre hash **y** `stat` contra digests y manifest. Un primer `grep 'sha256.*SOURCES'` falló por orden del patrón; se reportó sin disfrazarlo. La promoción a regla de la definición (`kaizen-learn apply`) queda **pendiente de ADR** (no se aplica sin humano). Sin secretos ni datos personales.
