---
fingerprint: 3330317066
agent: facilitador-equipo
kind: decision
title: verify en rojo ajeno no autoriza auto-marcar la decision propia
occurrences: 1
applied: false
created: 2026-11-24T04:07:35Z
last_seen: 2026-11-24T04:07:35Z
cycle: EQC-2026-11-24-C9
---

# Lección: verify en rojo ajeno no autoriza auto-marcar la decisión propia

## Qué pasó
En el ciclo C9, `kaizen-team verify equipo-central` devolvió RC 1 por pseudo-`source_ids` (`CMD:…`, `artifact:…`) en `DEC-006`, decisión de otro rol.

## Qué aprendimos
Ante un `verify` en rojo causado por una decisión ajena, cerrar la decisión propia con IDs formales `XX-NNN` verificados + hash + fecha de corte + responsable, reportar el fallo por S-11 y mantener la etapa. No usar `kaizen-team verify` para auto-marcar (lección `2919529681`), no fabricar acuses de receptor ajenos (lección `556633705`) y no regenerar evidencia para que pase (K-10).

## Evidencia / fuente
PA-001, LOCAL-001, LOCAL-003, LOCAL-004

## Acción propuesta
- [ ] Convertir en regla o verificar en la próxima retro (K-9).
