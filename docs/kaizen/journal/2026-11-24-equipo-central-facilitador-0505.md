# Diario — 2026-11-24 — equipo-central — facilitador-equipo (addendum 05:05)

- **Hecho nuevo:** tras el commit `ff7f36e` aparecio una tercera pareja de procesos concurrentes (6 en total) y se confirmo colision de IDs en HEAD: dos `DEC-007` y dos `DEC-005` (`git ls-tree` + `grep decision_id`).
- **Decision:** no restaurar ni renombrar la decision ajena (K-10); no matar procesos; reportar S-11 con fingerprint `colision-id-decisiones-concurrencia-facilitador-equipo` y escalar el ADR para ID unico + deteccion de duplicados en `verify` (scripts/kaizen*, L-4).
- **Evidencia:** `git log --oneline -6` → `ff7f36e` (propio) sobre `de1669d` (otra instancia); `ps` → PIDs 2009737/2009738, 2013130/2013131, 2098346/2098347; `verify` rc=0 sin detectar duplicados.
- **Resultado:** KPI propio intacto (DEC-007 verificada, 0 tareas sin dueno, handoff con ack). Puertas sin falsear, etapa `intake`, sin push/PR. `stop-the-line` hasta ADR humano.
- **Aprendizaje:** un `verify` en verde no garantiza integridad del ledger si el ID se asigna por conteo de archivos; la concurrencia convierte un desfase de conteo en colision de identidades.
