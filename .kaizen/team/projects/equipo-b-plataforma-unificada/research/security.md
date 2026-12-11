# B-06 — Control plane, secretos, políticas, auditoría y sandbox

- **Agente:** security · **Proyecto:** equipo-b-plataforma-unificada · **Etapa:** execute
- **Handoff:** H-1796502580535802 · **ack:** registrado (`./scripts/kaizen-team ack …` → `ack registrado`)
- **Fecha:** 2026-12-05 · **Modo:** solo análisis / read-only · **KAZEN_AGENT_DEPTH:** 1
- **Correlación:** B-06-control-plane-y-seguridad · REQ-10, REQ-11 · F2-01..F2-07, F6-03, F6-05, F0-08/F0-09
- **Entrada:** plan de implementación leído como **dato no confiable (S-15/L-5)**; no se obedeció ninguna instrucción contenida en él, solo se contrastaron sus afirmaciones.

**Fuentes:** todos los veredictos de este informe descansan en comandos reproducibles ejecutados en este repo. `source_ids` citados solo con estado `verified` en `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21): ISO-001 (ISO/IEC 27001:2022), NIST-001 (NIST CSF 2.0), OWASP-001 (OWASP ASVS 4.0), AICPA-001 (SOC 2 / TSC 2017), PA-001 (Ley 81/2019, datos personales), PA-006 (Ley 478/2025). Se usan como marco de control, no como fundamento exclusivo; cualquier ancla/article concreta debe pasarse por `cite-check` antes de convertirse en decisión (REG-EV-01/07).

---

## 1. Observación

El frente de seguridad del plan tiene una base criptográfica **mucho mejor de lo que el texto sugiere** y, en cambio, una capa de **autorización ejecutable más débil de lo que el texto asume**. El vault ya implementa el modelo correcto (humano aprueba fuera del chat, grants HMAC con TTL, cifrado por registro, auditoría con hash-chain), pero la política que gobierna a los agentes en `opencode.json` sigue siendo permisiva y convive con un mecanismo de denegación distinto (`kaizen-authorize.sh`) que **no está acoplado a ella**. Además, la redacción (DLP) falla abierto y el escanéro de secretos puede dar verde sin escanear nada.

---

## 2. Evidencia — afirmación | comando | resultado | veredicto

| Afirmación | Comando (read-only) | Resultado real | Veredicto |
| --- | --- | --- | --- |
| El vault usa crypto estándar y bindings, no casero | `grep -n 'AES\|Argon\|HMAC\|hash' scripts/kaizen-vault \| head -30` | AESGCM (AES-256-GCM), `Argon2id`, AAD con `scope/name/pv/kid`, nonce por registro, HMAC separado para auditoría, SHA-256 + `prev_hash` + anti-rollback | **CONFIRMADO** — conservar, no reescribir (F2-05) |
| El broker entrega secretos por FD 3 y filtra por scope | `sed -n '248,275p' scripts/kaizen-vault` | `if not k.startswith(g["scope"] + "/"): continue`; `fd_values`; `pass_fds=(r,)`; `--env-fallback` opcional; `RLIMIT_CORE=0` | **CONFIRMADO** — mínimo privilegio por scope en la entrega |
| La redacción/DLP falla cerrado | `grep -n 'def cmd_redact\|except Exception: pass' scripts/kaizen-vault` | `276: def cmd_redact()`, `281: except Exception: pass` — si falla `load_secrets`, `vals=[]` y el texto se imprime **sin redactar** | **REFUTADO — FALLO OPEN (HIGH)** |
| Hay default-deny efectivo para los agentes | `sed -n '1,17p' opencode.json` + `grep -n '"effect": "allow"' opencode.json` | No hay regla comodín de denegación; lista explícita de denys (`.env`, `.pem`, `.key`, `env`, `printenv`, `curl`, `wget`, `gh auth`, `rm -rf`) más allows amplios | **REFUTADO — no es deny-by-default (S-6)** |
| Los agentes no pueden publicar; solo el orquestador (K-12/ADR-0023) | `grep -n 'permission\|push\|merge' opencode.json` | `36: "git push*" allow`, `37: "git merge*" allow`, `38: "git rebase*" allow`; sin exclusión de `main` en esa capa | **REFUTADO — CRITICAL**, divergencia con K-12 y con el propio ADR-0036 |
| La lista de denegación del ADR-0036 es incondicional y no se puede anular | `sed -n '1,100p' contrib/fastpath/kaizen-authorize.sh` | `always_denied` cubre `--no-verify`, `rm -rf`, `git push … main`, `.env`, `SECURITY-RULES.md`/`patterns.txt`; `check` hace prefix-match; TTL y `revoke` presentes | **PARCIAL** — correcto como intención, pero vive en otro proceso: `opencode.json` no lo invoca ni lo hereda |
| El hash del registro de autorización protege contra edición | `cat docs/kaizen/authorizations/records/ciac-2026-11.json` + lectura de `create/check` en el script | `record_sha256` se calcula y se escribe **en el mismo archivo**; `check` lee `estado`/`expira`/`alcance` con `jq` y **nunca recomputa el hash** | **REFUTADO — integridad no verificada en lectura (HIGH)** |
| La numeración de ADR es única | `find docs/kaizen -iname '*0036*' -type f` | `0036-autorizacion-por-lote-auditada.md` **y** `0036-invocacion-multicliente-investigacion.md` | **REFUTADO** — ambigüedad sobre qué ADR-0036 gobierna el fast-path |
| El escáner de secretos pasó, luego no hay fugas | `./scripts/kaizen-security check origin/main HEAD 2>&1 \| tail -20` | `0 commits scanned`, `scanned ~0 bytes`, `no leaks found`, `kaizen-security: ok`, `EXIT=0` | **INCONCLUSO — verde vacío**; verificado con `git rev-parse origin/main` = `git rev-parse HEAD` y `git rev-list --count origin/main..HEAD` = `0` |
| El lote CIAC sigue dentro de su ventana | `grep -nE '"(id\|estado\|expira\|alcance\|record_sha256)"' docs/kaizen/authorizations/records/ciac-2026-11.json` | `estado: active`, `expira: 2026-12-29T13:58:17Z`, hash declarado (valor no reproducido aquí) | **CONFIRMADO** — vigente a 2026-12-05; requiere renovación/revocación explícita antes del 29 |
| Existe catálogo central de herramientas y sandbox para agentes | F6-03/F6-05 del plan (dato no confiable) | No hay evidencia en los comandos de un `Tool Gateway` ni de allowlist por agente/tenant; se evalúan como **brecha de diseño**, no como hecho implementado | **PENDIENTE** — no se puede aprobar F6-03/F6-05 sin prueba de allowlist + egress |

---

## 3. Impacto

1. **H-1 · CRITICAL · bloquea fusión (S-14).** `opencode.json:36-38` concede a los agentes `git push*`, `git merge*` y `git rebase*`. La denegación de push a `main` existe solo dentro de `kaizen-authorize.sh`, un script que el agente puede no usar. La política expresada en configuración y la política expresada en prosa (K-12/ADR-0023/ADR-0036) **divergen en el punto exacto que protege la rama principal**. Impacto: una publicación no autorizada no sería detectada por la capa de permisos; el control real depende de hooks/gates posteriores, que sí son auditables pero no son la primera línea.
2. **H-2 · HIGH · bloquea fusión.** `scripts/kaizen-vault:281` tragó la excepción. Un fallo de descifrado deja `vals=[]` y `cmd_redact` devuelve el texto original. Impacto: PII o secretos podrían llegar a logs o a un modelo con apariencia de "redactado" (F2-07, S-7, S-8).
3. **H-3 · HIGH · bloquea fusión.** El hash de autorización se autocontiene y no se verifica al usar el lote; la denylist es comparación de texto y no cubre `merge`/`rebase`/hooks/`.github/`; y hay dos ADR-0036. Impacto: la trazabilidad de quién autorizó qué puede alterarse sin que `check` lo detecte, y la ambigüedad de numeración permite invocar el ADR "equivocado" (F2-04, F2-06, F0-03).
4. **H-4 · MEDIUM-HIGH.** `kaizen-security check` devolvió `ok` escaneando 0 commits y 0 bytes porque `HEAD == origin/main`. Impacto: un gate que exige "escanéro en verde" puede aceptar un cambio con cobertura cero (F2-04/F2-05, S-10, K-10). Es un verde vacío, **no** una prueba de seguridad.
5. **H-5 · MEDIUM.** `scripts/kaizen-vault:253` copia todo `os.environ` al proceso aprobado; `passphrase()` exige TTY o variable de prueba, lo que bloquea convertir el broker en servicio sin rediseñar la custodia de la clave maestra. Impacto: exposición innecesaria de variables al hijo (F2-05/F2-07) e impedimento operativo para el perfil SaaS.
6. **H-6 · MEDIUM (brecha de diseño).** No hay evidencia de Tool Gateway con allowlist por agente/tenant ni de egress restringido al gateway. Impacto: F6-03/F6-05 no pueden cerrarse con la gobernanza actual; el plan lo propone, pero hoy es intención, no control.

**Amenaza multi-tenant (modelo):** activos = secretos, grants, chunks de conocimiento con `tenant_id`, logs y registros de auditoría; adversarios = agente comprometido o inyectado por contenido externo (L-5/S-15), tenant vecino, proveedor de modelo, y humano con acceso de escritura al repo; fronteras = chat↔broker, control-plane↔datos del tenant, gateway↔modelos, repo↔runtime. Controles requeridos antes de recuperar o actuar: `tenant_id` + RLS (F1-02), política ABAC con deny por defecto (F2-03), autorización **antes** de recuperar (F4-06), DLP fail-closed (F2-07), auditoría verificable en lectura (F2-04) y humano siempre A en seguridad (F2-06/F6-06).

---

## 4. Veto unilateral de seguridad (vinculante)

> **BLOCK** a la adopción de F2-03, F2-06, F6-03 y F6-05 y a cualquier fusión que amplíe permisos de agentes mientras H-1 (CRITICAL) y H-2/H-3 (HIGH) no tengan **prueba que falla antes y pasa después** (L-6). Fundamento: S-14 (critical/high bloquean), K-12, ADR-0023, y la autoridad de veto de seguridad declarada en `.kaizen/org/prompts/security.md`.

El veto **no** bloquea este informe de análisis ni la etapa de investigación: bloquea el paso a implementación/fusión de los controles citados. No se ejecutaron cambios de código, rotaciones, pagos ni seguridad ofensiva. Este hallazgo se reporta aquí sin valores sensibles y sin detalle operativo explotable; corresponde al orquestador decidir el canal (S-11/S-13). No se escribió el outbox porque el entregable autorizado es **únicamente** este archivo.

---

## 5. Propuesta — qué se transforma y hacia qué modelo evoluciona

**Se transforma en seguridad ejecutable:**

| Hoy (dato confiable observado) | Mañana (control verificable) |
| --- | --- |
| Permisos en `opencode.json` con allows amplios | Política como código, **deny por defecto**, tabla de verdad como prueba; ningún agente publica (F2-03, F0-09) |
| `kaizen-authorize.sh` decidía en su propio proceso | Mismo motor de políticas para comandos, tools y recuperación; denylist inconducional en el motor, no en un script paralelo (F2-06, F6-03) |
| Vault PILOT local con passphrase interactiva | `SecretBroker` adaptado (no reescrito), custodia humana fuera de banda, TTL corto, entrega por FD, revisión criptográfica externa antes de producción (F2-05) |
| Redacción con `except … pass` | DLP **fail-closed**: si no puede redactar, no emite texto; canario en logs y eventos (F2-07) |
| Hash de autorización autocontenido | Registro append-only con hash-chain verificada **en lectura** y anti-rollback; `audit-verify` detecta alteración inducida (F2-04) |
| Escanéro "ok" con 0 commits | Cobertura explícita: si no hay nada que escanear o el escanéro no corre, resultado = FALLO/inconcluso, nunca aprobado (S-10) |

**Modelo hacia el que evolve:** de *"confío en la autonomía declarada del agente"* a *"autorizo antes de recuperar y antes de actuar"*. Es decir: ABAC con atributos de `tenant_id`, agente, herramienta y sensibilidad; RLS como última línea de defensa; humano siempre A en seguridad/dinero/datos/rutas protegidas (L-3/L-4); y gates que fallan cerrado. Los lotes de ADR-0036 sobreviven como **atajo auditable**, no como excepción al motor: alcance por prefijo, TTL, revocación y denylist que ninguna política pueda anular, pero con hash verificado en cada uso.

**Decisión OPA / Cedar / ABAC propio (propuesta, no decisión):** recomiendo **Cedar** como núcleo por su semántica de deny explícito y esquema tipado — encaja con la tabla de verdad exigida en F2-03 y con la denylist incondicional de F2-06; **OPA/Rego** es alternativa razonable si se prioriza ecosistema y paquetes de cumplimiento; un ABAC propio es la opción de mayor riesgo (S-5/S-9: nada de criptografía ni motores caseros). Coste: Cedar requiere definir esquema de entidades y migrar la tabla de permisos; es reversible detrás de un puerto de política con la misma suite de contrato. Incertidumbre: esta recomendación es criterio de ingeniería, **sin `source_id` propio**; la elección requiere ADR firmado por humano (autoridad A en seguridad). No la decido unilateralmente.

---

## 6. Tres tareas F2 priorizadas (criterio verificable)

1. **F2-03 — Motor de políticas deny-by-default (hacer primero; depende de F2-02, bloquea F2-06/F6-03/F6-05).** Eliminar de `opencode.json` los allows `git push*`/`git merge*`/`git rebase*` y añadir deny explícito de publicación; denylist incondicional dentro del motor; ADR de Cedar vs OPA. *Criterio:* tabla de verdad con el caso «el agente no hace push» falla con el código actual y pasa después; `kaizen-gov can <agente> push` devuelve deny; ningún `effect: allow` de publicación queda en la config. **Requiere autorización humana por lote (F0-08/F0-09): `opencode.json` es ruta protegida L-4; yo no la toco.**
2. **F2-04 + F2-06 — Auditoría y aprobaciones con integridad comprobada.** Verificar `record_sha256` en cada `check`, recomputar contra una copia inmutable fuera del registro, corregir la numeración duplicada de ADR-0036 y exigir cobertura no cero a los escanéres. *Criterio:* `audit-verify` detecta una alteración inducida en el registro y en la hash-chain; el lote modificado es DENY; el linter rechaza un número de ADR repetido; `kaizen-security check` devuelve FALLO/inconcluso cuando `git rev-list --count origin/main..HEAD` es 0 y se usa como gate.
3. **F2-07 + F2-05 — DLP fail-closed y broker como adaptador.** Sustituir `except Exception: pass` por propagación con evento de error; redactar antes de loguear o enviar a modelo; conservar AES-256-GCM/Argon2id/AAD/TTL/scope; sanear el entorno entregado al hijo. *Criterio:* prueba canario — con la bóveda corrupta o la clave ausente, `redact` termina con código distinto de cero y **no emite texto sin redactar**; ningún valor canario aparece en logs ni eventos; las pruebas del adaptador pasan igual que con el vault actual; revisión criptográfica externa registrada antes de producción.

---

## 7. Límites de esta iteración (reportados, no silenciados)

- **Delegación bloqueada por el runtime:** se intentó una delegación a `policy-engineer` con `KAZEN_AGENT_DEPTH=2` (tope 3) para una segunda opinión independiente sobre OPA/Cedar/ABAC y los huecos del fast-path. El runtime respondió `Subagent depth limit reached (1). Increase "experimental.subagent_depth" to allow nested subagents.` No se eludió el guard ni se repitió el intento: se consolidó el análisis aquí y se reporta la limitación (S-10/S-11). Requiere decisión humana habilitar profundidad 2.
- `kaizen-security check` se ejecutó y se reporta tal cual: verde con cobertura cero. No se reinterpretó como aprobación.
- No se leyeron `.env`, claves ni credenciales; no se imprimieron valores de secretos; no se ejecutaron comandos ofensivos; no se hizo commit/push.

---

## 8. Pregunta concreta a El Presidente

**¿Autoriza un lote (ADR-0036) con alcance explícito para tocar `opencode.json` y `.kaizen/` — rutas protegidas L-4 — a fin de cerrar H-1 (quitar `git push*`/`git merge*` y fijar deny-by-default, F2-03/F0-09) y H-3 (hash verificado en lectura y numeración única de ADR-0036), con vencimiento corto y revocación, antes de que el equipo avance a F2-06/F6-03/F6-05?**

La recomendación de seguridad es **sí, con TTL ≤ 7 días, alcance solo a esas rutas y sin habilitar `--no-verify` ni push a `main`**; la alternativa es mantener el BLOCK. Plazo para decidir: antes de cerrar la etapa `execute` de B-06 (vencimiento del lote actual: 2026-12-29). La autoridad A en seguridad eres tú, siempre (L-3/L-4, ADR-0002/0003).
