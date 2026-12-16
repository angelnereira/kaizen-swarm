decision_id: DEC-001
topic: proceder-tramo1-preparatorio
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-12T10:10:47Z
status: verified
human_owner: El Presidente
---

# Decisión: proceder-tramo1-preparatorio

## Evidencia
- Fuentes verificadas: 4
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Decision de El Presidente (2026-12-12):** proceder con la fase preparatoria del Tramo 1 en paralelo, sin dejar la tarea en review. Alcance: especificar los 4 perfiles realmente nuevos, preparar el pinning seguro de Rust Anything (sin instalar), disenar la oleada 1 del workspace (config->core) y estimar el esfuerzo por tramos con el inventario R1. Fuera de alcance: instalar herramientas de terceros, crear/activar agentes en el roster, migrar codigo de produccion y toda escritura GitHub (solo lectura, ADR-0046/§14).

## Incertidumbre y escalado
Fuentes verificadas citadas solo como marco de control (PA-001 datos personales; ISO-001, NIST-001, OWASP-001 seguridad). La activacion de agentes, la instalacion de Rust Anything y el workspace quedan sujetos a los gates de ADR-0046: aprobacion humana del pinning (version+checksum+licencia) y de la creacion de perfiles con eval.
