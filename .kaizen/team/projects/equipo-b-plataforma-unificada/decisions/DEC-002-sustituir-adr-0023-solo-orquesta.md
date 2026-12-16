decision_id: DEC-002
topic: sustituir-adr-0023-solo-orquestador
source_ids: ["ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-06T01:50:23Z
status: verified
human_owner: El Presidente
---

# Decisión: sustituir-adr-0023-solo-orquestador

## Evidencia
- Fuentes verificadas: 3
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Decision tomada por El Presidente en este canal el 2026-12-06.**

El Presidente eligio esta opcion en respuesta a D-1. Es un cambio de autonomia y queda en ADR-0041, que sustituye a ADR-0023.

- Retador: security, qa y cumplimiento-panama mantienen sus objeciones documentadas en `research/`; no fueron levantadas por un agente.
- Escriva: kaizen-equipo. `status: verified` certifica fuentes verificadas por `kaizen-team verify`, no una segunda aprobacion.

## Incertidumbre y escalado
Implementacion condicionada al lote F0-08 (rutas protegidas). Prueba exigida: push, merge y rebase desde agente denegados, con fallo antes del cambio. Veto de security vigente hasta DLP fail-closed y hash verificado en lectura.
