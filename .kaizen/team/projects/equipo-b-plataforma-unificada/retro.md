# Retrospectiva equipo-b-plataforma-unificada — 2026-12-05

- Tareas: 12 (hechas: 12; una por sustitucion y pendiente de dictamen independiente).
- Decisiones verificadas: 1 (DEC-001, propuesta con `source_ids` verificados).
- Mensajes con ack pendiente: 0.
- Artefactos: 12 informes, 1 cobertura adicional, 39 entradas S-11, 17 hechos en pizarra, 16 capturas, 1 postmortem.

## Que funciono
- El reparto por frentes permitio que 11 especialistas trabajaran en paralelo con evidencia propia, sin pisarse archivos.
- La contrastacion con comandos reales evito adoptar cinco afirmaciones falsas del plan (ratchet, ADR, prototipo Rust, instrucciones y cifras).
- La objecion de `facilitador-equipo` sobre la entrada del outbox de permisos de push corrigio un error del coordinador antes de publicarlo.

## Que no funciono
- El coordinador limito la escritura a un solo archivo por rol y con eso impidio que los hallazgos llegaran al outbox S-11 en tiempo; se registraron despues.
- Doce subagentes en paralelo agotaron la cuota gratuita y luego el limite de 5 horas del proveedor; seis agentes cayeron.
- El primer intento de escribir el outbox con heredocs de bash genero 15 archivos invalidos y ejecuto lineas de evidencia como comandos; se rehizo con Python.
- El KPI inicial no tenia denominador ni artefacto para el escalado humano: no era verificable tal como se escribio.

## Hasta 3 mejoras (dueno, issue, fecha)
| Mejora | Dueno | Issue | Fecha |
| --- | --- | --- | --- |
| Handoffs con `acked_by` y puerta de etapa que exija entregables con `evidence_ref` verificada por otro rol | qa + facilitador-equipo | pendiente de issue; incluir en el lote F0-08 | antes de G0 |
| Lanzar subagentes por lotes con presupuesto y registrar `free-limit` como condicion de operacion, no como ruido | finops + kaizen-equipo | pendiente de issue | proximo ciclo |
| Instrucciones con rutas absolutas de proyecto y escritura del outbox delegada al orquestador con formato validado | dx + kaizen-equipo | pendiente de issue | proximo ciclo |

## Lecciones registradas
Se registraron con `kaizen-learn record` para `facilitador-equipo` y `verificador-evidencias`; el postmortem del incidente del 24 de noviembre queda en `docs/kaizen/postmortems/2026-11-24-runtime-concurrencia.md`.
