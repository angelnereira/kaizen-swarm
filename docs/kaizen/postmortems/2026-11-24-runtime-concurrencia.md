# Postmortem — Colision de instancias del runtime y decisiones duplicadas (2026-11-24)

- **Fecha del incidente:** 2026-11-24, entre 05:02Z y 05:05Z y corridas previas de la madrugada.
- **Escrito:** 2026-12-05 (vencido el plazo de 5 dias de K-8; se escribe ahora a partir del diario y de los hallazgos del Equipo B).
- **Autores:** kaizen-equipo, con evidencia del rol `systems` del Equipo B (`research/systems.md`).
- **Culpables:** ninguno. Es un postmortem sin culpables (K-8).
- **Estado:** acciones preventivas abiertas; requieren lote autorizado para rutas protegidas y ADR humano antes del cutover.

## Que paso

Varias instancias de `facilitador-equipo` ejecutaron el mismo prompt a la vez y escribieron en el mismo arbol de trabajo. El diario registra tres parejas de procesos (seis PIDs en total) y, tras el commit `ff7f36e`, dos decisiones con el mismo ID en HEAD: dos `DEC-007` y dos `DEC-005`. `kaizen-team verify` devolvio rc=0 sin detectar la colision. El estado `last.json` decia `agents=1` mientras habia seis procesos vivos.

## Donde (evidencia real)

- `docs/kaizen/journal/2026-11-24-equipo-central-facilitador-0502.md`: PIDs 2009737/2009738 y 2013130/2013131, lock vacio, `last.json agents=1`.
- `docs/kaizen/journal/2026-11-24-equipo-central-facilitador-0505.md`: tercera pareja 2098346/2098347; dos `DEC-007` y dos `DEC-005` en HEAD; `verify rc=0` sin detectar duplicados.
- `scripts/kaizen-runtime:49`: el `flock` existe solo en `cmd_once`; `cmd_work` no lo usa.
- `scripts/kaizen-runtime:190`: una tarea pasa a `done` con `rc=0`, sin referencia a evidencia.
- `.kaizen/team/runtime/work-20261124-*.log`: 29 registros con `provider.free-limit`, HTTP 429 y `retryAfterMs` grande.

## Impacto

- Integridad del ledger de decisiones: dos identidades para decisiones distintas; la trazabilidad deja de ser unica.
- Falso verde: `verify` en verde con el ledger ya corrupto (K-10).
- Coste y cuota: reintentos por HTTP 429 sin tope ni espera, coincidiendo con el agotamiento de cuota.
- Escritura concurrente sin append atomico en otros artefactos: tres lineas no JSON en `.kaizen/finops/token-ledger.jsonl` (ver `token-ledger-corrupt-concurrent-write.md`).
- **No verificado:** la cifra "293 lineas borradas" del plan de plataforma no se reproduce en el diario; no se usa como hecho.

## Causa raiz (5 porques)

1. ¿Por que hubo dos decisiones con el mismo ID? Porque el ID se asigna contando archivos existentes y dos procesos contaron lo mismo.
2. ¿Por que dos procesos ejecutaron el mismo prompt? Porque `cmd_work` y `runtime up` no toman el `flock`; el bloqueo solo cubre `cmd_once`.
3. ¿Por que no se detecto? Porque `verify` no comprueba unicidad de `decision_id`, el estado declara `agents=1` sin contar PIDs reales y el exporter expone duracion como `gauge`, sin serie de duplicados.
4. ¿Por que se repitio en el tiempo? Porque los errores 429 del proveedor provocan reintentos sin tope ni espera, y el bucle relanza por equipo.
5. ¿Por que no habia una prueba que lo impidiera? Porque no existia prueba de regresion de concurrencia ni postmortem: el incidente quedo documentado en el diario sin acciones preventivas.

## Acciones preventivas (cada una, un issue)

| ID | Accion | Prueba de cierre | Dueno | Relacion |
| --- | --- | --- | --- | --- |
| A-1 | Bloqueo por `(agente, hash de prompt)` en `cmd_work` y en `runtime up` | Dos instancias con el mismo prompt: solo una corre; la segunda emite `job.duplicate_rejected` | systems + humano (ruta protegida) | F0-10 / F3-01 |
| A-2 | IDs de decision no derivados del conteo de archivos, y `verify` que rechace duplicados | Un `decision_id` repetido hace fallar `verify` | qa + verificador-evidencias | F3-08 |
| A-3 | `done` solo con `evidence_ref` verificada por otro rol | La prueba del cierre falso falla antes del cambio y pasa despues | qa | F0-11 |
| A-4 | Reintentos con tope y backoff; presupuesto por tenant | Un 429 detiene el bucle tras N intentos y queda en el ledger | finops + systems | F3-03 / F3-06 |
| A-5 | Serie de duplicados y comparacion `agents` declarados frente a PIDs reales | Alerta si `agents` declarado difiere de los PIDs activos | dx + finops | L-8 |
| A-6 | Prueba de regresion que reproduzca este incidente con datos sinteticos | R1 a R5 de `research/qa.md` en rojo y luego en verde | qa | L-6 |

**Restriccion:** A-1 a A-4 tocan `scripts/kaizen*` y configuracion: requieren el lote autorizado (F0-08) y firma de El Presidente. Ninguna se ejecuto aqui.

## Que aprendimos

- Un `verify` en verde no prueba integridad del ledger si los IDs se asignan por conteo.
- La concurrencia convierte un desfase de conteo en colision de identidades.
- La cuota del proveedor es una condicion de operacion: sin tope de reintentos, un 429 se convierte en duplicados.
