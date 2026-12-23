# Misión 1 (v2) — Validar contratos Runtime, Memory Writer y `kaizen ui`

**Referencia arquitectónica:** `docs/kaizen/KAIZEN_SWARM_NEUROPLASTIC_RUNTIME_ARCHITECTURE.md` (v2, 2026-12-22)  
**Proyecto equipo:** `.kaizen/team/projects/neuroplastic-runtime-v2/`  
**Estado:** definida (sin activar neuroplasticidad adaptativa)

## Objetivo

Usar una escuadra de 20 agentes de implementación para construir/validar la arquitectura v2. Primera misión: validar los contratos del Runtime, del Memory Writer y de `kaizen ui` antes de activar la neuroplasticidad adaptativa. Ningún agente activa adaptación neuroplástica en esta misión.

## Aclaración de capacidad (decisión del Presidente)

- Los **20 agentes** son la escuadra de implementación (Kaizen Swarm), no un número fijo de agentes del runtime.
- El runtime debe dimensionar sus agentes/trabajadores **proporcionalmente al rendimiento y especificaciones de la máquina** (CPU, RAM, disco, GPU si aplica, carga).
- Kaizen-Swarm debe **leer características del sistema con claridad** y exponerlas como evidencia.
- Kaizen-Swarm debe poder **acceder a la red y modificar configuración de red cuando sea necesario**, bajo gates de seguridad, registro de auditoría y rollback (sin exponer secretos).

## Alcance (solo contratos)

### A. Contrato Runtime (Rust, binario único `kaizen`)
- Agentes de runtime dimensionados por perfil de máquina (proporcional a CPU/RAM/disco/carga); sin número fijo hardcodeado.
- Descubrimiento de sistema: lectura clara de características de máquina y red (interfaces, rutas, DNS, puertos, gateway, latencia) como evidencia estructurada.
- Capacidad de red: acceso a red permitido; modificaciones de red solo por contrato auditado (plan, comando, diff/estado antes-después, rollback).
- Lifecycle: `shadow|off|active` explícito; esta misión no habilita `active` para neuroplasticidad.
- Reloj inyectable único (Clock) compartido por runtime/scheduler/memory.
- Event bus: eventos tipados, dedupe, append-only `events.jsonl` (o equivalente definido), sin ejecución oculta.
- Adapter OpenCode: contrato estable (HTTP/SSE o sidecar supervisado) documentado por ADR; SDK TS no enlazado como crate Rust.
- Criterio de salida: pruebas de contrato (schema/eventos/estados/perfil de máquina) fallan antes y pasan después; no hay sesiones huérfanas.

### B. Contrato Memory Writer (único escritor)
- Única ruta de mutación: agentes/UI no escriben Markdown canónico directo; todo pasa por MemoryWriter.
- Vault plano: notas Markdown solo en raíz de `brain/`; sin subcarpetas de notas ni `.obsidian/`.
- Operaciones: create/update/promote/demote/link/unlink con validación, lock, hash, versión y escritura atómica.
- Rechazos: path traversal, nota fuera de raíz, frontmatter inválido, conflicto de versión/hash, escritura directa detectada.
- Criterio de salida: pruebas de contrato para happy path + rechazos; índice reconstruible fuera del vault.

### C. Contrato `kaizen ui` (embebida en binario)
- Servida por Axum + assets embebidos (`rust-embed`); sin CDN/runtime Node en release.
- Loopback-only por defecto; auth local, CSRF, CSP.
- API REST snapshots + SSE deltas; UI cliente sin segundo grafo canónico ni escritura directa.
- `--readonly` deshabilita rutas mutables en backend (no solo UI).
- Criterio de salida: prueba de arranque local, snapshot/stream, modo readonly bloquea mutación, sin escritura fuera de MemoryWriter.

## Fuera de alcance (bloqueado en esta misión)

- Activar neuroplasticidad adaptativa (refuerzo/debilitamiento/consolidación automática en producción).
- Promover claims a verdad sin evidencia verificada.
- Exponer UI fuera de loopback.
- Escritura directa de agentes/UI sobre `brain/`.

## Plan de validación (orden)

1. **Arquitecto + systems:** congelar contratos (schemas Rust/JSON) de eventos runtime, comandos MemoryWriter y API UI.
2. **Dev1-core/dev2-api:** implementar/ajustar validadores de contrato y pruebas que fallen antes.
3. **Security:** revisar auth local, CSRF, CSP, path traversal, loopback-only, sin secretos.
4. **QA:** ejecutar pruebas de contrato y registrar evidencia (comandos/salida).
5. **Verificador-evidencias:** confirmar evidencia y bloquear cualquier claim sin fuente.

## Criterio de aceptación de la misión

- [ ] Contratos versionados y documentados (runtime, MemoryWriter, kaizen ui).
- [ ] Pruebas de contrato en rojo→verde con salida real.
- [ ] `kaizen ui` readonly y loopback verificados.
- [ ] MemoryWriter rechaza escrituras inválidas/directas.
- [ ] 0 activaciones de neuroplasticidad adaptativa.
- [ ] Evidencia registrada en blackboard del proyecto.

## Riesgos / decisiones abiertas

- ADR pendiente: adapter OpenCode (HTTP/SSE oficial vs cliente Rust no-SDK) por restricción de binario único.
- `unsafe`/`flock` en prototipo runtime-rust-eventos: resolver antes de promover a workspace.
- Licencias UI (Cytoscape/Mermaid/CodeMirror/D3/cargo-deny) deben pasar gate MIT/Apache-2.0.
