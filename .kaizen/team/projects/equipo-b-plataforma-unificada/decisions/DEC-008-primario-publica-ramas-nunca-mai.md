decision_id: DEC-008
topic: primario-publica-ramas-nunca-main
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-16T01:56:56Z
status: proposed
human_owner: El Presidente
---

# Decisión: primario-publica-ramas-nunca-main

## Evidencia
- Fuentes verificadas: 4
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Instruccion de El Presidente (2026-12-15):** resolver el conflicto de shell en el codigo del proyecto Kaizen y escalarlo a esta maquina, para desplegar a rama remota y que el luego haga el PR. Implementado en el generador: el primario kaizen-equipo permite git push* de ramas y deniega despues git push *main* (ultima coincidencia gana); subagentes intactos en deny. Dictamen de security pendiente para aceptar ADR-0048.

## Incertidumbre y escalado
Limites duros que esta decision no toca: secretos S-1/S-2, rm -rf, merge/rebase de agentes y push a main. Fuentes citadas como marco de control.
