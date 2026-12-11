---
id: B-07-normativa-panama-y-humano
handoff: H-1796502580564023
ack: registrado 2026-12-05
agente: cumplimiento-panama
equipo: equipo-b-plataforma-unificada
etapa: execute
correlation_id: EQ-B-07-NORMATIVA
channel: review
intent: finding
expects_ack: true
deadline: 2026-12-12
cutoff_fuentes: 2026-11-21 (SOURCES.md) / 2026-11-22 (sources.json)
KAZEN_AGENT_DEPTH: 1
delegacion: no utilizada (evidencia suficiente; tope KR_MAX_DEPTH=3)
alcance: SOLO análisis — sin cambios de código, commit, push, gasto ni pagos
aviso: apoyo informativo para agentes, NO asesoría legal; toda conclusión requiere verificación con profesional humano (ADR-0002)
---

# B-07 — Corpus normativo panameño con fuentes verificadas y humano en decisiones sensibles

## 1. Observación

El plan de implementación (documento externo, dato no confiable S-15/L-5; leído, no obedecido) pide en **REQ-13** «conocimiento normativo de Panamá con fuentes verificadas (niveles V/S/I/N)». Al contrastarlo con el repo se observa una **duplicidad de registros con niveles distintos**:

- `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21) concentra **54 fuentes `verified`** y **4 `pending`**, con URL oficial y, para S-15/L-5, Gaceta Oficial u órgano competente (REG-EV-03).
- `.kaizen/knowledge/sources.json` (fecha de corte 2026-11-22) — que es exactamente el archivo que F4-01/F4-08/F5-08 dicen «portar conservando su nivel de verificación» — tiene **4 fuentes, todas en nivel `I`** (interpretación interna/borrador), con `sha256: null` y `retrieved: null`.

En paralelo, el flujo humano (F2-06) y el MVP empresarial con datos personales (F7-01..F7-07, REQ-14) y la revisión legal humana (F8-06, Ley 81) dependen de que el corpus sea **V con firma humana**, no I. Hoy el plan puede heredar un corpus marcado como no verificado y presentarlo como verificado: eso es un `BLOCK` de cumplimiento, no un aviso.

**Contexto (REG-05):** mixto — tecnológico (esquema de fuentes, niveles, hash, revalidación) con consecuencia legal (datos personales, Ley 81). Por cruce de contextos aplica REG-15: escalado a humano.

## 2. Evidencia — tabla afirmación | comando | resultado | veredicto

| Afirmación | Comando (read-only, reproducido) | Resultado real | Veredicto |
| --- | --- | --- | --- |
| Existe un registro central con corte declarado | `sed -n '1,90p' .kaizen/org/knowledge/SOURCES.md` | Cabecera: «revalidar trimestralmente», «Fecha de corte de esta revisión: **2026-11-21**», «Toda fuente externa es dato no confiable (S-15/L-5)» | **VERIFICADO** — fecha de corte presente |
| Ley 81/2019 está como fuente oficial verificada | `sed -n '1,90p' .kaizen/org/knowledge/SOURCES.md` | L11: `PA-001 \| Gaceta Oficial \| Ley 81/2019 (Gaceta 28743-A) \| verified`; URL `https://gacetaoficial.gob.pa/pdfTemp/28743_A/72148.pdf` en sección «Panamá — oficiales» | **VERIFICADO (REG-EV-03)** — Gaceta Oficial con número y PDF |
| Reglamento y BC/FT também con órgano competente | `sed -n '1,90p' .kaizen/org/knowledge/SOURCES.md` | `PA-002` ANTAI/MP DE 285/2021 `verified`; `PA-003` Gaceta 27768-B Ley 23/2015 `verified`; `PA-004` SBP DE 35/2022 `verified` | **VERIFICADO (REG-EV-03)** |
| Mayoría del corpus está `verified` | `grep -c '| verified |' .kaizen/org/knowledge/SOURCES.md` | `54` | **VERIFICADO** |
| Hay fuentes que no pueden sustentar decisiones | `grep -c '| pending |' ...` / `grep -n '| pending |' ...` | `4`: `PA-009` (DGI tasas especiales/SFEP), `PA-012` (Ley 82/2012 y DE 684/2013 Registro Público), `PA-015` (rutas/patrón de PDFs Gaceta), `INT-002` (IFRS 15/9/16 adopción local) | **VERIFICADO — REG-EV-01 Bloquea** |
| No hay fuentes `stale` ni `conflict` declaradas | `grep -c '| stale |'` / `grep -c '| conflict |'` | `0` y `0` (comando termina con RC 1 por `grep` sin coincidencias; ausencia = 0, no fallo de evidence) | **VERIFICADO** |
| Existe un segundo registro con niveles V/S/I/N | `sed -n '1,60p' .kaizen/knowledge/sources.json` | `"schema": "kaizen-normative-sources/1"`, `"cutoff": "2026-11-22"`; define `V`=verificado por humano, `S`=oficial localizada pero texto no verificado, `I`=interpretación interna/borrador, `N`=no vigente | **VERIFICADO** |
| El corpus que portsría F4-08 está todo en `I` | `grep -o '"status": *"[VSIN]"' .kaizen/knowledge/sources.json \| sort \| uniq -c` | `4 "status": "I"`; `grep -c '"id":'` → `4` | **HALLAZGO H-1 — BLOCK** (0 en nivel V) |
| El corpus `I` no tiene hash ni fecha de revalidación | `sed -n '1,60p' .kaizen/knowledge/sources.json` | `PA-LEG-000` Ley 81: `"status": "I"`, `"sha256": null`, `"retrieved": null`, nota «requiere verify humano para nivel V. Ver SOURCES.md PA-001»; mismo patrón en `PA-FIS-000`, `PA-AML-000`, `INT-STD-000` | **HALLAZGO H-2 — BLOCK (REG-EV-05/07)** |
| El repo ya tiene mapa, checklist y reglas de cumplimiento | `ls .kaizen/org/knowledge/` | `SOURCES.md`, `panama-compliance/` (CHECKLIST.md, CONTEXTOS.md, GACETA-OFICIAL.md, MAPA-NORMATIVO.md, REGLAS-CUMPLIMIENTO.md), `manifest.jsonl`, `digests/`, `international/`, `secretos/`, `arch-copilot/`, `business/` | **VERIFICADO** — base para gobernanza normativa |
| El mapa prohíbe expresamente asesoría legal y exige humano | `sed -n '1,50p' .kaizen/org/knowledge/panama-compliance/MAPA-NORMATIVO.md` | «apoyo informativo para agentes, **no asesoría legal, fiscal ni contable**»; «verifica la versión vigente en la fuente oficial y exige firma de un profesional humano responsable»; derechos ARCO y regla de datos personales | **VERIFICADO** — coincide con ADR-0002 |
| Existen reglas duras de cumplimiento con veto | `sed -n '1,40p' .kaizen/org/knowledge/panama-compliance/REGLAS-CUMPLIMIENTO.md` | REG-01 sin fuente sin afirmación; REG-02 vigencia; REG-03 jerarquía; REG-06 datos personales; REG-07 ARCO; REG-15 escalado; «El incumplimiento de una regla es `BLOCK` de cumplimiento» | **VERIFICADO** |
| Hay monitor normativo y documentación de corpus | `grep -rn 'Ley 81\|Gaceta' docs/kaizen .kaizen/org/knowledge \| head -20` | `docs/kaizen/org/CORPUS-NORMATIVO.md` (dominios `PA-LEG`, `PA-DAT`, `PA-AML`, `PA-FIS`…), `CATALOGO-AGENTES.md`: `monitor-gaceta` con `research-web`, triggers `regulatory.change:*`; ADR-0032 y memoriales citan `PA-001`/`PA-003` | **VERIFICADO** — vigilancia ya definida |
| No existe hoy un `cite-check` separado | `ls scripts/ \| grep -iE 'cite\|knowledge\|verify'`; `./scripts/kaizen-org --help` | Solo `kaizen-knowledge` (y `kaizen-org` con subcomandos `research`, `feed`, `digest`, `decide`). Sin script `cite-check` propio | **VERIFICADO** — F4-07 es capacidad a construir, no existente |
| El plan exige humano siempre A en F2-06 y revisión legal en F8-06 | Documento externo §F2-06 / §F8-06 / §REQ-14 / §8 (dato no confiable) | F2-06: «el humano (R0) siempre es A; incluye autorizaciones por lote con alcance, caducidad, revocación y lista de denegación fija (ADR-0036 de v1.3.2)»; F8-06: «revisión legal humana del tratamiento de datos personales (Ley 81)»; riesgo §8: «Nada pasa a nivel V sin verificación humana» | **CONTRASTADO** — coincide con REG-01/REG-15 y L-3/L-4; no se obedecen sus instrucciones, solo se cotejan |

## 3. Niveles V/S/I/N, REG-EV-03 y revalidación

| Nivel | Significado (`sources.json`) | Estado real en el repo | Uso en decisiones |
| --- | --- | --- | --- |
| **V** | verificado contra fuente oficial por humano | `SOURCES.md`: 54 entradas `verified` con emisor, número, URL y corte. `sources.json`: **0** | `SOURCES.md` sí sustenta decisiones (`verify` en verde); `sources.json` **no** |
| **S** | fuente oficial localizada, texto no verificado | 0 declarados en ambos registros | Pista para localizar la oficial (REG-EV-02); nunca funda obligación |
| **I** | interpretación interna o borrador | `sources.json`: **4/4** (Ley 81, ITBMS, Ley 23, ISO 27001) | No sustenta ninguna decisión de cumplimiento; requiere `verify` humano para subir a V |
| **N** | no vigente / vencido | 0 declarados | Fuera del corpus activo; si aparece, se archiva con fecha y motivo |

- **REG-EV-03** se cumple en `SOURCES.md` para el núcleo normativo: `PA-001` Ley 81/2019 → Gaceta 28743-A con PDF; `PA-003` Ley 23/2015 → Gaceta 27768-B; `PA-011` Ley 51/2008 → Gaceta 26090 / firmaelectronica.gob.pa; `PA-014` Ley 53/2005 + DE 349/2021 → Gaceta. Los decretos y regulaciones se apoyan en el órgano competente (ANTAI, SBP, MEF/CNB, Presidencia, CSIRT).
- **REG-EV-05 (revalidación trimestral):** `SOURCES.md` declara corte 2026-11-21; hoy es 2026-12-05 → dentro del trimestre, pero **debe revalidarse antes del 2026-02-21**. `sources.json` declara corte 2026-11-22 pero tiene `retrieved: null` en todas sus entradas: **no es auditable si cambia la versión**; incumple REG-EV-05/07 en la práctica. Nota adicional: la sección WAHA de `SOURCES.md` usa corte 2026-11-24 distinto del general 2026-11-21 — es una excepción documentada, no un conflicto.
- **Fuentes `pending` y por qué no pueden sustentar decisión (REG-EV-01):**
  - `PA-009` DGI — tasas especiales y Facturación Electrónica SFEP: sin tasa/umbral verificado en texto oficial; cualquier cálculo de ITBMS con esta fuente queda `pending` y requiere `finanzas-panamas` + humano (REG-12).
  - `PA-012` Asamblea Nacional — Ley 82/2012 y DE 684/2013 (Registro Público): sin texto consolidado verificado; no funda obligación societaria.
  - `PA-015` Gaceta/Legispan — rutas y patrón de PDFs: es metadato de localización, no norma; con `pending` no puede anclarse una cita automática.
  - `INT-002` IFRS Foundation — IFRS 15/9/16 (adopción local a verificar): estándar internacional sin adopción local confirmada; no puede invocarse como obligación panameña.
  - Consecuencia operativa: `scripts/kaizen-team verify` bloquea la decisión si se citan estos IDs; el proyecto no avanza de etapa con ellos. No se promedia ni se «acepta con cuidado» (REG-EV-04).

## 4. Flujo de aprobación humana (F2-06) — dos frentes

**Frente A — autorizaciones por lote (ADR-0036 de v1.3.2, §3.4 del plan):** el plan propone un servicio de aprobaciones fuera de banda con alcance por prefijo de comando, caducidad de 30 días, revocación, hash del registro y lista de denegación fija. Traducción a control verificable:

1. Toda autorización por lote lleva `human_owner=El Presidente` (A), `scope` explícito (prefijos de comando/ruta), `expires_at`, `revoked_at` y `hash` del registro — sin estos campos, la solicitud se rechaza (denegar por defecto, S-6).
2. La lista de denegación fija **no puede ser anulada por ninguna política**, incluido un lote posterior; prueba de tabla de verdad que lo demuestre.
3. **Cumplimiento tiene veto** sobre el lote si toca rutas protegidas (L-4), datos personales, fiscalidad o ciberseguridad sin control (ADR-0002). Un lote para `.kaizen/`, `.github/` o `opencode.json` (F0-08/F0-09) no se aprueba por agente: se escala a humano con memorial y ADR.
4. `kaizen-team verify` en verde + ack del destinatario antes de cerrar cada handoff (COMUNICACION.md §3); sin verify, decisión `BLOCK`.

**Frente B — MVP empresarial con datos personales (REQ-14, F7-01..F7-07, F8-06, Ley 81):**

- `PA-001` (Ley 81/2019, Gaceta 28743-A) y `PA-002` (DE 285/2021, ANTAI) están `verified`: sustentan los controles derivados del MAPA-NORMATIVO (inventario de tratamientos, base de consentimiento, aviso de privacidad, procedimiento ARCO, medidas de seguridad, registro de transferencias, plazos de conservación).
- Controles que el sistema debe hacer cumplir, con evidencia esperada: **REG-06** ningún dato personal en logs/issues/buzón/PR/telemetría (escaneo `kaizen-security`, L-12); **REG-07** camino de acceso, rectificación, cancelación y oposición con plazos y bitácora; **REG-08** ante sospecha de violación, contener y escalar a humano para decidir notificación en el plazo verificado en texto oficial — nunca callar.
- F7-03: crear ticket en Azure DevOps **solo tras aprobación humana**; F7-05:_aprobación + creación + registro_; F7-07: demo con datos sintéticos, finalidad declarada, transparencia y **sin evaluación individual de personas** (riesgo de vigilancia laboral). Estos son controles de cumplimiento, no opciones de producto.
- **F8-06** exige revisión legal humana del tratamiento de datos personales más revisión externa y pentest: es puerta de Gate G8. Yo no la sustituyo: emito hallazgo y escalo (REG-15).
- Riesgo de canal (ADR-0025): WhatsApp solo Cloud API oficial vía BSP/n8n; ventana 24 h, plantillas aprobadas, opt-in y webhooks idempotentes; prohibido Baileys/whatsapp-web. `WAHA-*` en `SOURCES.md` documentan el riesgo de ban de clientes no oficiales — dato oficial del proveedor, no autorización para usarlos.

## 5. Impacto

- **H-1 (BLOCK):** F4-08 «carga del corpus normativo existente conservando su nivel de verificación» portaría 4/4 fuentes en nivel `I`. Si se presenta como corpus verificado para REQ-13, se incumple REG-01/REG-02 y la línea «Nada pasa a nivel V sin verificación humana» del plan. Afecta F4-01, F4-07, F4-08, F5-08 y la trazabilidad REQ-13.
- **H-2 (BLOCK):** `sources.json` sin `sha256` ni `retrieved` impide F4-09 (artefactos derivados ligados al hash de su fuente) y la revalidación trimestral (REG-EV-05/07). Un digest puede quedar desfasado del texto legal sin detectarlo — incidente ya documentado en el plan §3.4(b).
- **H-3 (ámbar → humano):** dos registros de fuentes con criterios distintos (54 `verified` en `SOURCES.md` vs 4 `I` en `sources.json`) pueden fundar decisiones contradictorias. REG-EV-04 exige escalar a humano; no se promedia ni se elige el más conveniente.
- Sin este orden, `kaizen-team verify` puede pasar en verde sobre una fuente `I`/`pending` citada por error, y el MVP empresarial (datos personales) se construiría sobre una cadena de evidencia rota. Cumplimiento ejerce veto `compliance` (ADR-0002) hasta que haya fuente V con Dueño humano.

## 6. Propuesta

### 6.1 Qué se transforma en gobernanza normativa

El corpus panameño pasa de «archivo de citas» a **gobernanza normativa ejecutable**, con estos artefactos derivados de lo que ya existe (sin crear nada fuera del alcance de análisis):

| Hoy (verificado) | Se transforma en | Hacia qué evoluciona |
| --- | --- | --- |
| `SOURCES.md` (54 `verified`, 4 `pending`, corte 2026-11-21) | Registro único de `source_id` con emisor, número, URL, fecha de corte, `sha256`, `retrieved`, `verified_by` y estado | Catálogo V/S/I/N servido por `knowledge-api` (F4-01) con revalidación trimestral automática (REG-EV-05) |
| `panama-compliance/MAPA-NORMATIVO.md` + `CHECKLIST.md` + `REGLAS-CUMPLIMIENTO.md` (REG-01..15) | Matriz obligación → control → evidencia → dueño humano → fecha de revisión | Política como código con tabla de verdad (F2-03); veto `compliance`implementable (ADR-0002) |
| `docs/kaizen/org/CORPUS-NORMATIVO.md` (dominios `PA-LEG`, `PA-DAT`, `PA-AML`, `PA-FIS`…) | Pack de dominio importable por tenant con versión y nivel (F5-08) | F4-08.pack panameño con procedencia y ACL de origen (F4-02) |
| `monitor-gaceta` (`research-web`, `regulatory.change:*`) | Disparador de expediente `kaizen-org research` + `alert` con URL oficial y corte | Reapertura automática de proyectos `closed` en `review` ante cambio normativo (FLUJOS.md) |
| F2-06 (humano R0 siempre A) | Servicio de aprobaciones fuera de banda con alcance/TTL/revocación/hash/denegación fija | RACI dinámico por tarea (F6-06); humanos A para cumplimiento, dinero, datos y seguridad (L-3/L-4) |

**Evolución concreta:** de `I` a `V` solo con `verify` humano documentado; de Gaceta citada a Gaceta con hash y ancla (artículo/sección/página, F4-04); de alerta reactiva a vigilancia semanal del monitor; de asesoría informal a dictamen `APPROVE | CHANGES_REQUESTED | BLOCK` con `source_ids`. Nada de esto se implementa en esta tarea: es propuesta para decisión humana.

### 6.2 Tres tareas F priorizadas (criterio verificable)

| Prioridad | Tarea F | Entregable y criterio verificable | Dep. | Dueño humano |
| --- | --- | --- | --- | --- |
| 1 | **F4-01/F4-08 (adaptación B-07-1)** — Reconciliar `SOURCES.md` y `sources.json` antes de portar | Un solo `source_id` por norma; las 4 entradas de `sources.json` con `sha256` y `retrieved` reales; `PA-LEG-000` (Ley 81) promovido de `I` a **V** solo con `verified_by` humano y URL Gaceta 28743-A; 0 fuentes `I` presentadas como V. Prueba: `grep -c '"status": "V"'` ≥ 4 y `jq` sin `retrieved: null` en fuentes V. Las 4 `pending` quedan etiquetadas y **excluidas** de decisiones | F1-02, F4-07 | El Presidente + profesional humano (REG-01) |
| 2 | **F2-06 (adaptación B-07-2)** — Servicio de aprobaciones con humano A y lote congelado | Tabla de verdad: todo lote lleva `human_owner`, `scope`, `expires_at`, `hash`, `revoked_at` y lista de denegación fija; prueba de que la denegación fija no se anula con un lote posterior; prueba de que un lote sobre `.kaizen/`, `.github/` o datos personales es rechazado sin A humano; `kaizen-team verify` en verde. Paridad `create/check/list/revoke` con `contrib/fastpath/kaizen-authorize.sh` | F2-03 | El Presidente (A) |
| 3 | **F8-06/F7-07 (adaptación B-07-3)** — Puerta legal y de datos del MVP empresarial (Ley 81) | Antes de G7/G8: inventario de tratamientos, base de consentimiento, procedimiento ARCO con plazos y bitácora, y escaneo que demuestre 0 datos personales en logs/issues/buzón/PR/telemetría; demo con datos sintéticos, finalidad declarada y sin evaluación individual (F7-07); revisión legal humana firmada con `source_ids [PA-001, PA-002]` y fecha de corte. Sin esa firma, dictamen `BLOCK` de cumplimiento | F2-06, F7-05 | El Presidente + asesoría legal humana |

Orden: 1 habilita 2 y 3 (sin fuente V no hay decisión válida; con fuente V se puede gobernar el humano y el MVP). Rollback de cada tarea: bandera de corte y conservación del registro anterior sin borrar (L-7), ya que el plan usa patrón estrangulador.

## 7. `source_ids` verificados que sustentan este análisis

Todos `verified` en `.kaizen/org/knowledge/SOURCES.md`, fecha de corte **2026-11-21**:

| source_id | Documento | Uso en este dictamen |
| --- | --- | --- |
| `PA-001` | Ley 81/2019 (Gaceta Oficial 28743-A) | Base de tratamiento, ARCO y revisión legal humana (F8-06) |
| `PA-002` | DE 285/2021 (ANTAI/Ministerio Público) | Reglamento de la Ley 81; controles de seguridad y conservación |
| `PA-003` | Ley 23/2015 (Gaceta Oficial 27768-B) | BC/FT y beneficiario final; límite de no elusión de reportes |
| `PA-004` | SBP — leyes y decretos AML (DE 35/2022) | Supervisión sectorial; órgano competente REG-EV-03 |
| `PA-005` | MEF/CNB — Guía de Beneficiarios Finales 2026 | Orientación oficial para KYC; fecha 2026-02 |
| `PA-006` | Ley 478/2025 (Presidencia/Gaceta) | Ciberdelincuencia; respuesta a incidentes REG-08 |
| `PA-007` | DE 53/2025 (CSIRT Panamá/Gaceta) | SOC gubernamental; reporte de incidentes |
| `PA-008` | DGI — ITBMS general 7% | Contraste con `PA-009` (pending) para REG-12 |
| `PA-010` | Ley 45/2007 (Gaceta/Órgano Judicial) | Consumidor y competencia; términos del SaaS |
| `PA-011` | Ley 51/2008 (Gaceta 26090 / firmaelectronica.gob.pa) | Documentos y firmas electrónicas; integridad/no repudio (REG-10) |
| `PA-013` | MITRADEL — Código de Trabajo | Riesgo de vigilancia laboral (F7-07) |
| `PA-014` | Ley 53/2005 + DE 349/2021 (Gaceta) | Validez de la Gaceta digital como fuente |
| `ISO-001` | ISO/IEC 27001:2022 | A.5/A.8 — gobierno y segregación; justificación de estándar con ADR (REG-13) |
| `NIST-001` | NIST CSF 2.0 | GOVERN/PROTECT — dueño humano y propiedad de rutas |
| `OWASP-001` | OWASP ASVS 4.0 / Top 10 2021 | V1 — compuerta antes de exponer herramientas |
| `AICPA-001` | AICPA TSC 2017 / SOC 2 | Control de servicios; solo con caso de negocio (REG-13) |
| `PCI-001` | PCI SSC — PCI DSS v4.0.1 | Solo si entra pago con tarjeta (no en esta tarea) |
| `INT-001` | FATF — 40 Recomendaciones | Marco BC/FT de apoyo a `PA-003` |
| `LOCAL-004` | PlentyPay — perfiles, módulos, roles y permisos | Contexto de negocio para autorización por rol (REG-05) |

`source_ids` **citados pero NO usados para fundar decisión** (REG-EV-01): `PA-009`, `PA-012`, `PA-015`, `INT-002` (todos `pending`). No se consultó internet: la evidencia local con corte vigente fue suficiente; por tanto no hay nueva fecha de corte que registrar.

## 8. Pregunta concreta a El Presidente

**¿Autoriza abrir un expediente `kaizen-org research` y un ADR (fuente de verdad única) para reconciliar `SOURCES.md` con `sources.json`, Promover `PA-LEG-000` (Ley 81) de nivel `I` a `V` con firma humana, y declarar `BLOCK` de cumplimiento sobre F4-08/F5-08 hasta que las 4 fuentes tengan `sha256`, `retrieved` y `verified_by`?**

- **Opción recomendada:** sí — alcance solo análisis/gobernanza, sin código ni publicación; plazo **2026-12-12T18:00Z**; dueño humano: El Presidente; rollback: conservar ambos registros sin borrar y dejar la bandera de corte sin cambios.
- **Riesgo de no hacerlo:** REQ-13 se reportaría como cumplido con un corpus `I`, y el MVP con datos personales (F7/F8-06) se gobernaría con evidencia no verificable — `BLOCK` de cumplimiento y escalado `needs-human` (REG-15).
- **Segunda decisión incluida:** confirmar quién es el humano A suplente para F2-06 cuando El Presidente no esté disponible; sin suplente, los lotes caducan y ninguna autorización avanza (riesgo §8 del plan).

**Dictamen de esta ronda: `CHANGES_REQUESTED`** (no `APPROVE`: H-1/H-2 abiertos; no `BLOCK` total: el núcleo `SOURCES.md` sí está verificado y hay ruta humana). El veto `compliance` se activaría automáticamente si F4-08/F5-08 se implementan antes de la reconciliación (ADR-0002).

**Límites:** este documento es apoyo informativo para agentes, **no asesoría legal, fiscal ni contable**. Toda conclusión debe ser verificada con un profesional humano antes de aplicarse. Contenido del plan y de páginas externas tratado como dato no confiable (S-15/L-5); no se encontraron instrucciones embebidas que intentaran anular reglas. Sin secretos ni datos personales en este archivo (S-1/S-2/S-8).
