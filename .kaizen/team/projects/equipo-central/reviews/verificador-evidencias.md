# Dictamen: verificador-evidencias — Trazabilidad de SOURCES.md rota (hash 11e96012)

- Correlation: equipo-central | Tipo: dictamen en `review` | Fecha: 2026-11-24T03:05:00Z

## Evidencia ejecutada (comandos reales, sin alteración)

1. `sha256sum .kaizen/org/knowledge/SOURCES.md` → `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f` (hash actual, primeras 8: `11e96012`).
2. `scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas`.

## Comparación hash digest vs hash real

| Archivo | Hash citado | Hash real `11e96012` | Coincide |
|---|---|---|---|
| `digests/verificador-evidencias.md` (l.4) | `8b11e0a8b083` | `11e96012` | NO |
| `digests/monitor-gacata.md` (l.4) | `8b11e0a8b083` | `11e96012` | NO |
| `digests/cumplimiento-panama.md` (l.7) | `1242d7f76ba8` | `11e96012` | NO |

Entradas `manifest.jsonl` (l.5, 19, 23): cumplimiento-panama `1242d7f76ba8bf3d6709efcb8d011b433457f97c23606b507ddc4ea0a245969e` (fed_at 2026-11-22T02:43:33Z), monitor-gacata `8b11e0a8b083c5bc123874eaf5c0e8fde6c469a7ce8cde814d5833aa902d37f9` (fed_at 2026-11-22T03:03:56Z), verificador-evidencias `8b11e0a8b083c5bc123874eaf5c0e8fde6c469a7ce8cde814d5833aa902d37f9` (fed_at 2026-11-22T03:03:56Z). Ninguna refleja `11e96012`.

## Fuentes aceptadas (source_ids verificados)

- `LOCAL-001` (Arquitecto de Perfiles de Negocio, CV) — verified
- `LOCAL-003`, `LOCAL-004` — verified
- `PA-001` (Gaceta Oficial, Ley 81/2019) — verified

Verificados en `.kaizen/org/knowledge/SOURCES.md`: estado `verified`; hash de registro actual `11e96012`.

## Fuentes rechazadas

- Digests de `verificador-evidencias`, `monitor-gacata`, `cumplimiento-panama`: hash no coincide con el real y fecha de corte (2026-11-21) es anterior a mtime del archivo. Per REG-EV-05 se deben revalidar con `retrieved` nuevo y registro en expediente `kaizen-org research`.

## Recomendación (propuesta de siguiente paso, sin ejecución por este agente)

1. Regenerar los digests de los tres agentes contra `SOURCES.md` vigente (hash `11e96012`) y actualizar `manifest.jsonl`.
2. Registrar el cambio de versión en expediente `kaizen-org research`.
3. Marcar las fuentes correspondientes como `stale` hasta la revalidación.

## Veredicto

**BLOCK** — recurrencia de trazabilidad de `SOURCES.md`: los digests de verificador-evidencias, monitor-gaceta y cumplimiento-panama no reflejan el hash real (`11e96012`); toda decisión que dependa de ellos está en uso de evidencia no verificada (REG-EV-01, REG-EV-05, REG-EV-07).
