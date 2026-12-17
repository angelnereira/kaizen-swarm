decision_id: DEC-001
topic: firmar-declaracion-y-abrir-f1
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-17T00:34:06Z
status: proposed
human_owner: El Presidente
---

# Decisión: firmar-declaracion-y-abrir-f1

## Evidencia
- Fuentes verificadas: 4
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Decisión de El Presidente (2026-12-16), en respuesta a las cuatro preguntas del equipo:** (1) firma la declaración ejecutora y los ADR-0050/0051 y autoriza abrir la Fase 1; (2) en modo `auto` el agente puede editar `KAIZEN-CORE.md` **totalmente libre** —se registran las salvaguardas de auditoría y revert que acompañan esa decisión, no se elimina el ratchet triple—; (3) el primer nodo `auto` vive en **esta máquina** (acepta explícitamente el riesgo frente a la recomendación de VM aislada); (4) el backend de la cola del reloj será **el más Rust-First**, interpretado como `redb` (crate Rust puro) frente a SQLite. Estas decisiones son del humano; ningún agente las firmó por él.

## Incertidumbre y escalado
La edición libre del núcleo en `auto` y el nodo único en esta máquina incrementan el riesgo de degradación y de exposición con credenciales del usuario: quedan registrados como aceptación expresa de riesgo por El Presidente. `security` mantiene su hallazgo y veto hasta que F5 (0 acciones inducidas) y los ratchets estén probados; la activación del interruptor `auto` no se ejecuta en este cambio porque el mecanismo aún no existe.

## Conflicto registrado (S-11, 2026-12-17)
La respuesta (2) del Presidente («edición totalmente libre» del núcleo en `auto`) contradice el texto **aceptado** de ADR-0050 §§1/4/11, que mantiene el núcleo protegido incluso en `auto` (solo propuesta + restauración desde el repositorio). El coordinador **no alteró** el bloque `KAIZEN-CORE.md`: sigue vigente la redacción aceptada, con hash `73645c5d...`. Requiere decisión humana expresa para enmendar ADR-0050 y el bloque en el mismo lote. No se resuelve por iniciativa del agente (K-10, L-3).

## Resolución del conflicto (El Presidente, 2026-12-17) — opción A
El Presidente eligió la **opción A**: ADR-0050 queda **tal cual**, sin enmienda. La frase «edición totalmente libre» de la respuesta (2) se aclara como **libertad para proponer cambios al núcleo sin esperar aprobación humana previa**; la aplicación sigue sujeta al texto aceptado de ADR-0050 §§1/4/11 (registro de la propuesta, hash canónico, restauración desde el repositorio y activación por decisión humana/ADR). En consecuencia **no se modifica** `.kaizen/org/core/KAIZEN-CORE.md` ni `CORE.sha256` (`73645c5d539125d9b86a7827bb62bdd48becea48e018439bf9f7a49903350ec7`) y **no se regeneran** las 97 definiciones. Decisiones (3) nodo en esta máquina y (4) backend `redb` permanecen registradas; `auto` sigue sin activar mientras ADR-0053 no se firme y F5 no esté en verde.
