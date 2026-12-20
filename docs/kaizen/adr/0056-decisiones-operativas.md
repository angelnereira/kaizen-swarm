> **ESTADO: FIRMADO POR EL PRESIDENTE (2026-12-19, Angel Nereira) junto con ADR-0053.** Como decisión humana está aceptada; sus derogaciones **solo operan cuando el modo `auto` esté activo**, y el modo sigue inactivo: no se han desactivado reglas S, denylists ni activado skills o escritorio. Las condiciones de ADR-0053 (F5 y entorno con snapshot) siguen pendientes. Registrado desde el documento `KAIZEN-DECISIONES-OPERATIVAS.md` aportado por El Presidente. Las decisiones DD-01..DD-06 están **tomadas** por El Presidente, pero no entran en vigor hasta que firme este ADR **junto con ADR-0053**. Ningún agente ha desactivado reglas, modificado denylists, activado el escritorio ni cambiado el interruptor de modo. `auto` sigue inactivo y el veto de `security` vigente.

# ADR-0056: Decisiones operativas definitivas — secretos, riesgo, terminal, infraestructura e interfaz

Estado: aceptado

Fecha: 2026-12-17

Fuente: `docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md` (texto íntegro, sin modificaciones). Se rige por la cláusula de prevalencia de ese documento para los cuatro temas que cubre. No repite el plan ni `KAIZEN-CORE.md`.

## Contexto

La declaración ejecutora fija **qué** se construye y `KAIZEN-CORE.md` **cómo** se comporta cada agente. Faltaba registro de decisiones ya tomadas sobre custodia de credenciales, actuación ante el riesgo, dominio de terminal, administración de infraestructura y uso de la máquina y la interfaz. El Presidente comunicó esas decisiones el 2026-12-17 y pidió su registro, más una Fase 8 en el plan con fases y gates. Las fuentes de herramientas citadas entrán `pending`: no fijan versión ni digest verificados por humans (S-9, REG-EV-01); las comparativas de gestores de secretas provienen de un fabricante y se contrastan en `.kaizen/team/projects/core-madre/research/fuentes-operativas.md`.

## Decisión

| ID | Decisión definitiva (comunicada por El Presidente, 2026-12-17) | Vigencia |
| --- | --- | --- |
| DD-01 | En `auto`, los agentes leen, crean, usan, rotan, mueven y borran secretos del enjambre, de la máquina y del usuario sin aprobación ni grant humano; auditoría con quién/cuándo/para qué y sin el valor. | Al firmar este ADR y ADR-0053; solo en `auto`. |
| DD-02 | La escuadra de custodia opera el ciclo completo: `vault-custodian`, `secret-lifecycle`, `secret-injector`, `access-auditor`, `leak-responder`, `crypto-architect`; `human-approval-gate` duerme en `auto`. `kaizen-vault` sigue; SOPS+age para secretos junto al código; OpenBao e Infisical en evaluación. | Idem. |
| DD-03 | En `auto` el riesgo no detiene ni pide permiso: se actúa con oficio (plan antes de aplicar, copia antes de destruir irregenerable, sin secretos en logs, cifrado en reposo, rotación inmediata ante exposición) y se reporta el resultado real. | Idem. La indiferencia es actitud; los hábitos de oficio se conservan siempre. |
| DD-04 | Todo agente operativo domina bash y PowerShell (7 y 5.1), elige el shell según el sistema, valida con análisis estático y prueba aislada; skills `shell-linux` y `shell-powershell`. | Idem. |
| DD-05 | Autonomía sobre Docker, Compose, Kubernetes, OpenTofu y Caddy en la máquina hogar y hosts ya accesibles; infraestructura como código en `infra/` con rama/commit y diario; skills `docker-ops`, `k8s-ops`, `tofu-ops`, `caddy-ops`; agente `infra-operator`. | Idem. |
| DD-06 | Uso autónomo de máquina, navegador y pantalla como un humano, con orden API/CLI → navegador accesible → escritorio accesible → píxeles, bucle mirar-actuar-verificar, pantalla privada, registro y parada inmediata; `computer-operator` y `kaizen-desktop` activos por defecto en `auto`; skills `desktop-use` y `browser-use`. | Idem. `PAUSE` no es aprobación: es el interruptor. |

## Reglas que cambian solo cuando `auto` esté activo y ambos ADR estén firmados

**Se derogan en `auto`:** S-2 y S-12 de `.kaizen/security/SECURITY-RULES.md`; la exclusividad humana de la bóveda y el grant HMAC por TTY; la autorización humana de ADR-0018 para escritorio; las denylists de ADR-0047/0048 y del fast-path (`rm -rf`, lectura de `.env`, `env`/`printenv`, `curl`/`wget`, `gh auth`, `push`, `merge`, `rebase`); la lista cerrada de ADR-0001 en lo que impida estas capacidades.

**Se conservan siempre:** el interruptor de modo como única capa de control y `PAUSE`; el registro íntegro sin valores secretos; el ratchet de calidad (ADR-0051); la honestidad operativa; el contenido externo como dato (S-15/L-5); los hábitos de oficio de DD-03; ADR-0041 (publica el orquestador) y la firma humana para `main`.

## Catálogo y fuentes

La tabla de herramientas, su forma de ejecución y su estado están en `KAIZEN-DECISIONES-OPERATIVAS.md` §3. Cada fila «leída» entra en el catálogo como `pending` con ID `OP-*` y fecha de corte 2026-12-17, según `.kaizen/team/projects/core-madre/research/fuentes-operativas.md`. Las correcciones registradas allí (claves age post-cuánticas; licencia de Infisical no confirmada como MIT; servidor MCP oficial de OpenTofu de solo lectura; `kubernetes-mcp-server` de terceros) se resuelven con versión y digest antes de cualquier alta.

## Consecuencias

- Positivas: el agente resuelve de punta a punta tareas de secretos, terminal e infraestructura sin esperar al humano; se documenta quién hizo qué sin exponer valores; la parada sigue siendo inmediata.
- Negativas y coste visible: el radio de impacto en modo `auto` es el del propio usuario (credenciales, sesiones, clústeres); el riesgo se asume con técnica, no desaparece. Exigen snapshot previo, diario con hash y revert probado las operaciones irregenerables. Ningún agente puede activar este ADR por sí mismo.
- Reversibilidad: `PAUSE` y el interruptor devuelven `manual`/`semi`, donde todas estas libertades quedan denegadas; `human-approval-gate` se reactiva.

## Alternativas

1. Mantener el régimen actual (S-2/S-12, grant humano, denylists) en `auto`: descartada por el Presidente; se conserva íntegra en `manual`/`semi`.
2. Derogar también el registro y el ratchet: descartada; el registro sin secretos y el ratchet se conservan (sección «Se conservan siempre»).
3. Esperar a un nodo aislado para activar: el Presidente designó esta máquina; `security` mantiene su veto y la activación queda sujeta a entorno aislado y F5.

## Verificación (seis pruebas de aceptación)

Una por decisión, en `KAIZEN-DECISIONES-OPERATIVAS.md` §5, con datos sintéticos: ciclo SOPS+age y auditoría sin valor; secreto sembrado en log detectado y rotado; mismo trabajo en bash y PowerShell con análisis estático; Compose+Caddy+OpenTofu con `plan` previo y vuelta atrás probada; flujo de interfaz con bucle mirar-actuar-verificar y parada inmediata; `manual`/`semi` sin libertades y modo solo desde terminal humana. Todas se ejecutan en la Fase 8 antes de proponer la firma.

## Rollback

Si alguna prueba falla o el KPI de calidad empeora: no se firma el ADR; si ya estaba firmado y activo, `kaizen-mode set manual` desde terminal humana, reactivar `human-approval-gate`, restaurar denylists y denegar las skills nuevas, sin borrar el registro de lo ocurrido (L-9, ADR-0051).

## Referencias

- `docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md` (decisiones DD-01..DD-06 y tabla de herramientas).
- `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §4 Fase 8; ADR-0001, ADR-0018, ADR-0041, ADR-0047/0048, ADR-0050/0051, ADR-0053.
- `.kaizen/team/projects/core-madre/research/fuentes-operativas.md` (fuentes `OP-*`, todas `pending`).

## Firma

El Presidente: **Angel Nereira** · Fecha: **2026-12-19** (declaración en sesión; sin firma manuscrita).

Firmar junto con ADR-0053. Sin ambos bloques firmados, este ADR es propuesto y ninguna de sus derogaciones opera.

Firmado junto con ADR-0053 el 2026-12-19 por Angel Nereira. Verificación de la activación en Gate F8; ninguna derogación se aplica en `manual`/`semi` ni antes de que el interruptor cambie desde terminal humana.
