decision_id: DEC-002
topic: decisiones-operativas-dd01-dd06
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-17T07:04:44Z
status: verified
human_owner: El Presidente
---

# Decisión: decisiones-operativas-dd01-dd06

## Evidencia
- Fuentes verificadas: 4 (`PA-001`, `ISO-001`, `NIST-001`, `OWASP-001`) como anclas de gobernanza del repositorio, igual que DEC-001. **No fundan** las capacidades operativas.
- La decisión es un **acto humano comunicado** por El Presidente el 2026-12-17 en `docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md`; no se deriva de esas cuatro fuentes.
- Fuentes operativas `OP-001..OP-017`: `pending` (0 `verified`), con fecha de corte 2026-12-17, en `.kaizen/team/projects/core-madre/research/fuentes-operativas.md`. Dos correcciones materiales (OP-002 claves age post-cuánticas; OP-016 MCP oficial de OpenTofu de solo lectura) y una contradicción de licencia (OP-005 Infisical, `NOASSERTION` frente a «MIT»). Ninguna funda una alta hoy (REG-EV-01).

## Opciones y decisión
**Decisión de El Presidente (2026-12-17), definitiva en el sentido de decidida; vigencia formal al firmar ADR-0056 junto con ADR-0053:**

- **DD-01** Secretos: en `auto`, ciclo completo sin grant ni aprobación humana, auditoría sin valores.
- **DD-02** Custodia: la escuadra opera llaves y secretos; `human-approval-gate` duerme en `auto`; `kaizen-vault` + SOPS/age, OpenBao e Infisical en evaluación.
- **DD-03** Riesgo: no detiene ni pide permiso; la indiferencia es actitud, con hábitos de oficio conservados (plan, copia, sin secretos en logs, cifrado, rotación).
- **DD-04** Terminal: dominio de bash y PowerShell con validación estática y prueba aislada; skills `shell-linux`/`shell-powershell`.
- **DD-05** Infraestructura: autonomía sobre Docker, Compose, Kubernetes, OpenTofu y Caddy con infra como código; skills `docker-ops`, `k8s-ops`, `tofu-ops`, `caddy-ops` y agente `infra-operator`.
- **DD-06** Interfaz: máquina, navegador y pantalla como un humano; bucle mirar-actuar-verificar, pantalla privada, registro y parada inmediata; `computer-operator` y `kaizen-desktop` activos en `auto`; skills `desktop-use`/`browser-use`.

Derogaciones y conservación: ADR-0056 §«Reglas que cambian». Plan: Fase 8 del §4 de la declaración con gates F8. Ninguna regla, denylist ni modo fue modificado por el agente.

## Incertidumbre y escalado
Las capacidades no están vigentes: ADR-0056 es `propuesto` y ADR-0053 sigue propuesto con **BLOCK** de `security`; la activación exige firma humana conjunta, entorno aislado y F5 en verde. Las fuentes operativas quedan `pending`: antes de dar de alta cualquier herramienta hay que fijar versión y digest con lote y firma humanos (S-9/REG-EV-01). El Presidente aceptó explícitamente el riesgo de ejecutar en esta máquina; el agente reporta hallazgos por S-11 y no activa nada por iniciativa propia (K-10/L-3).
