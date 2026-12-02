# Blackboard — direccion-ejecutiva

Solo hechos verificados (`source_ids` o comandos reproducibles). Fecha de corte: 2026-11-21.

| Hecho | Evidencia | Estado |
| --- | --- | --- |
| Veto `architecture` abierto: aislamiento, profundidad, buzón, check | `.kaizen/loop/outbox/arquitectura-block-adopcion.md` H-1..H-11 | abierto |
| ADR-0011..0015 no existen en disco (numeración 0010→0017) | `acks/architect.md` OT-BLOCK-ARCH-001 · `ls docs/kaizen/adr/` | verificado |
| `kaizen check` sin resultado hermético: NO verificado (ni verde ni rojo) | outbox H-9 | no verificado (K-10) |
| `kaizen-meta drift` crashea: `TypeError: 'int' object is not subscriptable`, rc=1 | comando ejecutado · outbox `kaizen-meta-drift-crash.md` | verificado |
| 5 fuentes `verified` para la decisión | `.kaizen/org/knowledge/SOURCES.md` ISO-001/NIST-001/AICPA-001/OWASP-001/TOOL-001 | verificado |
| `governance.json` prohíbe push/PR al gerente; prompt lo autoriza | `.kaizen/gov/governance.json#agents/gerente/obligations` vs prompt | conflicto → humano |
| Sin impacto monetario/regulatorio en DEC-001 | DEC-001 §6 | verificado (no aplica) |

- Ninguna afirmación de que el BLOCK esté resuelto: no lo está.
- Los dictámenes legal/financiero son borradores hasta firma humana (ADR-0029).
