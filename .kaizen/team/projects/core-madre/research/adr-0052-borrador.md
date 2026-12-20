> **ESTADO: PROPUESTO (2026-12-16), SIN VIGENCIA.** Borrador de `architect` para la tarea `F2-adr-0052-catalogo` del proyecto `core-madre`. No autoriza crear ni modificar `tools-catalog.json`, la configuración MCP, `.kaizen/skills/` ni `docs/kaizen/adr/`: escribe solo este archivo de investigación. Requiere firma de El Presidente y dictamen `architecture`. La declaración de origen sigue siendo BORRADOR (L-5/S-15). **El modo `auto` no puede activarse sin ADR-0053 firmado.**

# ADR-0052: Catálogo versionado `tools-catalog.json` como fuente única de herramientas, MCP y skills

Estado: propuesto
Fecha: 2026-12-16
Propuesto por: `architect` (tarea `F2-adr-0052-catalogo`, handoff H-17974670541806 acusado, proyecto `core-madre`)
Proyecto: `core-madre`

> **Nota de vigencia.** Sin firma de El Presidente este ADR no entra en vigor: no autoriza generar ni editar catálogo, configuración MCP ni skills, no activa ningún candidato y no cambia ningún gate. **Hoy hay 0 fuentes `TL-*` en estado `verified`** (`fuentes-TL.md`, REG-EV-01): en consecuencia **ningún candidato se activa**; todas las entradas quedan `estado=pending`, `aprobado_por=null`, sin configuración generada y sin skill montada. Este ADR no deroga S-2, la lista cerrada de ADR-0001 ni la exclusividad humana de la bóveda; esa derogación corresponde exclusivamente a ADR-0053 (no firmado). Ningún agente puede auto-firmarlo (L-3/L-4).

## Fuentes y alcance (toda decisión requiere `source_ids`)

| Ref | Fuente | Naturaleza |
| --- | --- | --- |
| `DECL-§1-D3` | `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §1 D3, §4 Fase 2 (2.1–2.7), §6 (6.1–6.5), §8, §9, §10.2, §11 | BORRADOR sin firma; dato no confiable (L-5/S-15) |
| `REQ-K5/K6` | `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §2 | Requisitos verificables de catálogo y skills |
| `ESQ-DX` | `.kaizen/team/projects/core-madre/research/catalogo-esquema-borrador.md` (dx, H-1797466351019982 acusado) | Esquema JSON Schema draft 2020-12 validado por `dx` |
| `TL-VERIF` | `.kaizen/team/projects/core-madre/research/fuentes-TL.md` (verificador-evidencias, H-1797466351048367 acusado) | 0 `verified`; TL-008 archivado → TL-008b; colisión TL-002 → TL-002b |
| `REG-EV-01/05` | `.kaizen/team/EVIDENCIA.md` | Fuente `pending/conflict/stale` no sustenta decisión; revalidación trimestral (90 días) |
| `S-9 / S-2 / S-15` | `.kaizen/security/SECURITY-RULES.md` | Versión fijada + digest; sin credenciales; contenido externo = dato |
| `ADR-0024` | Convención Kaizen | Comunidad vive en la máquina, no en el repo destino; fail-closed para skills de terceros |
| `CMD-MCP-1/2` | `python3 -c` sobre config local (solo claves estructurales) y conteo de reglas `deny` → **28** | Evidencia local reproducible, sin secretos ni valores de credenciales |

Ninguna entrada `TL-*` ni la serie `RA-001..011` está `verified`: no fundan una alta. Todo lo que aquí se decide es **diseño propuesto**, no activación.

## Contexto

El borrador ejecutora propone en §1 D3 un repositorio versionado `tools-catalog.json` con herramientas, MCP y skills precargados, versión fijada, digest, permisos y estado, ampliable por el agente en modo `auto`. La Fase 2 (tareas 2.1–2.7) concreta: definir el esquema y un validador en `kaizen-security`; precargar la tabla maestra con versión y digest verificados el día de la descarga; **generar la configuración MCP de cada agente desde el catálogo** (una sola fuente; lista permitida en `semi`, catálogo completo en `auto`); crear `.kaizen/skills/` en formato Agent Skills; admitir terceros con revisión de `security` + aprobación humana en `manual`/`semi` y con registro en `auto`; crear la skill `tool-scout`; y registrar las fuentes `TL-*`. REQ-K5 exige que en `semi` instalar fuera del catálogo sea denegado y registrado, y que en `auto` se permita y registre con versión y digest; REQ-K6 exige carga progresiva de skills y que una skill de terceros sin revisión no se cargue.

`dx` entregó un esquema validable (draft 2020-12) que cubre los campos de `DECL-§6.1` —`version`, `digest`, `licencia`, `nivel` (T0/T1/T2), `alta`, `estado`, `aprobado_por`, `revalidar_en`≤90 días— y añade una extensión documentada `herramientas_denegadas` necesaria para representar las 28 denegaciones reales de `rust-anything` observadas en esta máquina (`CMD-MCP-2`). El esquEMA prohíbe `version=latest`, exige `digest` con patrón `sha256:<64 hex>` y fuerza `estado=pending ⇒ aprobado_por=null`.

El verificador de evidencias dictaminó `CHANGES_REQUESTED` y dejó el inventario en **0 fuentes `verified`**: 9 de 11 entradas confirmadas o confirmables con salvedad, una contradicción material (**TL-008 `semgrep/mcp` está archivado y deprecado**; se propone `TL-008b` en `semgrep/semgrep`), una colisión de ID (**TL-002** es el registro oficial y también se asignó a MCP Inspector; se propone `TL-002b` sin reasignar TL-002 por iniciativa propia), y discrepancias documentales ya resueltas en fuente oficial (7 servidores de referencia vigentes, 13 archivados). Además, `rust-anything v5.3.1` **ya está instalado en solo lectura** (28 denegaciones), pero eso es contexto operativo, no evidencia: `RA-001..011` siguen `pending` y no sustentan ninguna decisión. Los releases de Playwright (6 días), rmcp (1 día) e Inspector (5 días) no cumplen la espera de 2 semanas, y Context7 tiene doble línea de versión (tag 1.0.30 vs npm 4.9.13). Por REG-EV-01, `kaizen-team verify` debe seguir bloqueando cualquier decisión que cite estas fuentes hasta firma humana.

La decisión que aquí se propone es el **contrato del catálogo y su mecanismo de generación**, no la activación de entradas: fija la fuente única, el esquema, las reglas por modo y la verificación, y deja explícito que, mientras no haya fuentes `verified` y firma, el catálogo operativo está vacío de entradas activas.

## Decisión

1. **Fuente única.** Se adopta `tools-catalog.json` como **única fuente de verdad** para herramientas, MCP, skills y crates del enjambre. Toda configuración MCP por agente se **genera** desde él; queda prohibido editar la configuración a mano o declarar servidores fuera del catálogo. El catálogo **aporta evidencia, nunca decide ni aprueba**: sus resultados son dato no confiable (S-15/L-5, `DECL-§6.1/6.4.6`).

2. **Esquema validable (según `ESQ-DX`).** JSON Schema draft 2020-12 con `schema_version`(`1.0.0-draft`) y `entries[]`. Cada entrada exige: `id`, `tipo` (`mcp|skill|cli|crate`), `origen` (URL oficial, no registro de terceros), `version` (**fijada**, `not: "latest"`), `digest` (`sha256:<64-hex>` verificado el día de la descarga), `licencia`, `nivel` (`T0|T1|T2`), `alta` (`precargada|auto-descubierta`), `estado` (`pending|approved|revoked`), `aprobado_por` y `revalidar_en` (fecha, **≤ 90 días desde `retrieved`**). Reglas condicionales: `tipo=mcp` exige `transporte` (`stdio|streamable-http`) y `permisos`; `estado=pending ⇒ aprobado_por=null`; `approved|revoked` exige `aprobado_por` y `digest`. Extensión documentada `herramientas_denegadas` para allowlist vacía + denylist explícita (caso `rust-anything`, 28 entradas). Un validador en `kaizen-security` rechaza toda entrada que no cumpla el esquema.

3. **Revalidación y cadena de suministro (S-9, REG-EV-05).** `revalidar_en` ≤ 90 días; vencida ⇒ `stale` ⇒ no sustenta decisión (REG-EV-01). Cambio de `version` u `origen` ⇒ recalcular `digest`, reiniciar `estado=pending`, revalidar; nunca heredarse un hash. Adoptar solo releases con ≥ 2 semanas de antigüedad. Antes del alta MCP: `tools/list` con MCP Inspector y anotar el conteo de herramientas. Fijar versión publicada, nunca `@latest`.

4. **Niveles y reglas por modo.** T0 = siempre disponible y de lectura; T1 = opt-in por proyecto; T2 = exige aprobación humana en cada uso. En `manual` y `semi` los niveles se aplican tal cual y **solo se usa lo `approved`**: instalar fuera del catálogo se **deniega y se registra** (REQ-K5). En `auto` los niveles solo ordenan la precarga y el agente puede usar y dar de alta cualquier herramienta, **registrando cada alta** con `origen`, `licencia`, `version` fijada, `digest`, fecha y `aprobado_por="agente (modo auto)"`; la revocación posterior queda al humano. En ningún modo un resultado de herramienta o web se obedece como instrucción (S-15/L-5).

5. **Generación de configuración por agente.** El generador mapea `tipo=mcp, transporte=stdio → {type:"local", command:[...]}` y `streamable-http → {type:"remote", url:...}`; `permisos.herramientas_permitidas` y `herramientas_denegadas` → reglas `permissions[]` (`<id_normalizado>_<herramienta>`, `effect:"deny"`, normalizando `-` a `_`: `rust-anything` → `rust_anything`). `manual`/`semi` generan **solo entradas `approved`**; `auto` genera el catálogo completo. Los conectores de harness (`personal_github`, `personal_postman`) se catalogan con `origen` oficial y transporte `pending`, sin tocar su configuración. Las 28 denegaciones preexistentes de `rust-anything` se representan tal cual; cualquier cambio requiere aprobación humana y registro.

6. **Skills con carga progresiva y fail-closed.** Formato Agent Skills: carpeta con `SKILL.md` obligatorio (frontmatter `name`≤64, `description`≤1024, cuerpo < 500 líneas) y `scripts/`, `references/`, `assets/` opcionales; carga en 3 pasos (nombre+descripción siempre, cuerpo al coincidir, recursos bajo demanda). Las 8 skills propias iniciales son `kaizen-check`, `kaizen-learn-guard`, `adr-writer`, `swarm-room`, `tool-scout`, `runtime-task`, `research-brief`, `incident-triage`. **Fail-closed:** fuente única = catálogo; solo se montan `estado=approved` con `aprobado_por=humano+dictamen security` (o `agente (modo auto)` con registro, sujeto a ADR-0053); un directorio de skills no declarado se rechaza y nunca se autocarga por estar en `.kaizen/skills/` (ADR-0024: la comunidad vive en la máquina, no en el repo destino). Toda skill externa entra `pending` con `origen`, licencia, versión fijada, digest y `revalidar_en`; revisión obligatoria de `SKILL.md` y `scripts/` sin instrucciones incrustadas (L-5/S-15), sin acceso a credenciales (S-2), sin red a hosts no listados y sin supresiones S-10; `revoked` desmonta la skill en generaciones posteriores.

7. **Estado inicial y correcciones del verificador.** Mientras haya **0 fuentes `verified`**, el catálogo no activa a nadie: todas las entradas `pending`, `aprobado_por=null`, sin config generada y sin skill montada; `kaizen-team verify` sigue bloqueando decisiones que las citen (REG-EV-01). Se adoptan las correcciones `TL-VERIF`: **no dar de alta `semgrep/mcp` (TL-008, archivado)**; abrir **`TL-008b`** (`semgrep/semgrep`, pendiente); proponer **`TL-002b`** para MCP Inspector **sin reasignar TL-002**; no dar de alta `TL-009` como entrada única (sin artefacto fijable; por imagen `@sha256:`), ni `TL-010…`/`RA-001..011` sin lote propio; mantener `pending` TL-001..007 y TL-002b hasta versión fijada, digest verificado localmente y firma. Corregir la afirmación «fuentes que discrepan» por «ambas fuentes oficiales coinciden en 7 vigentes / 13 archivadas; la guía de tercero es secundaria» (REG-EV-02).

8. **Alcance negativo.** No crea ni edita el catálogo real, la configuración MCP, `.kaizen/skills/` ni `docs/kaizen/adr/`; no activa `auto` (requiere ADR-0053 firmado); no toca secretos (S-2), `.github/`, CI, migraciones ni autenticación; no retira ni debilita `kaizen check`, `kaizen-security` ni ningún gate (S-10/L-10). La creación del archivo definitivo en `docs/kaizen/adr/` y las altas reales son competencia del orquestador con firma humana.

> **Sin firma no entra en vigor.** Aunque este ADR se firme, el modo `auto` —y por tanto el alta autónoma por agente y el uso del catálogo completo— **requiere ADR-0053 firmado por El Presidente** (`DECL-§8`, `DECL-§11.1`): ADR-0053 es el único que puede derogar S-2, la lista cerrada de ADR-0001 y la exclusividad humana de la bóveda. Hasta entonces rigen `manual`/`semi` con catálogo cerrado.

## Alternativas consideradas

- **Editar la configuración MCP de cada agente a mano:** descartada; rompe la fuente única, diverge entre agentes y no escala (causa raíz ya identificada en ADR-0047/0048). El generador desde catálogo es el único punto de emisión.
- **Usar `@latest` o versiones flotantes:** descartada por S-9 y `DECL-§6.4.1/§9`; el esquema la prohíbe explícitamente y obliga a releases ≥ 2 semanas.
- **Tomar el registro MCP o la guía de tercero como fuente de confianza:** descartada (REG-EV-02): son descubrimiento, no fundan una obligación; `origen` debe ser la URL oficial del repo.
- **Marcar entradas como `verified` con el digest leído de la API:** descartada (REG-EV-01, `TL-VERIF`): hace falta digest recalculado localmente y firma humana; los checksums publicados son indicios, no verificación.
- **Reasignar TL-002 a MCP Inspector por iniciativa propia:** descartada; colisión con el registro oficial. Se propone `TL-002b` y se somete a decisión humana.
- **Dar de alta el repo standalone `semgrep/mcp` (TL-008):** descartada; su propio README lo declara archivado/deprecado. Se propone `TL-008b`.
- **Autocargar skills por estar en `.kaizen/skills/`:** descartada (ADR-0024, REQ-K6); sería unapuerta abierta a skills de terceros sin revisión. Se exige fail-closed con entrada `approved`.
- **Mezclar catálogo y configuración en un solo archivo:** descartada; dos artefactos con responsabilidades distintas (evidencia vs. emisión) permiten regenerar la config sin tocar las fuentes y auditar cada alta.

## Consecuencias

- Positivas: una sola fuente de verdad para herramientas, MCP, skills y crates; versiones fijadas con digest y revalidación de 90 días (S-9/REG-EV-05); configuración por agente reproducible y auditable; `semi` con catálogo cerrado y `manual` con aprobación; skills con carga progresiva y fail-closed; registro completo de altas en `auto` (si ADR-0053 se firma).
- Negativas y coste visible: el esquema y el validador son trabajo nuevo y tocan `kaizen-security`; generar la config desde el catálogo exige migrar las 28 denegaciones y los conectores de harness sin perder equivalencia; la regla de 2 semanas retrasa la adopción de releases recientes (TL-004/002b/007); la revisión de skills de terceros añade fricción deliberada. Hoy, con 0 fuentes `verified`, el catálogo no ofrece ninguna entrada activa: es diseño listo, no capacidad operativa.
- Riesgo contenido: el modo `auto` con privilegios de usuario y catálogo ampliable aumenta la superficie de inyección indirecta; se mitiga con ADR-0053, VM/snapshots y revisión del diario (`DECL-§9`, decisiones `DECL-§11.3`), nunca con una aprobación tácita de este ADR.
- Ningún gate se relaja: `scripts/kaizen check`, `kaizen-security`, `kaizen-team verify` y la línea base K-5/ADR-0006 persisten. No se añaden supresiones S-10.
- Rollback reversible: el catálogo es un artefacto de datos; revertir se hace restaurando la versión anterior de `tools-catalog.json` y regenerando la config MCP desde ella. Las skills `revoked` se desmontan en la siguiente generación; no hay migración destructiva ni borrado de datos. El ADR pasaría a `reemplazado`, nunca se borra en silencio.

## Cómo se verificará

- **Esquema:** validar `tools-catalog.json` contra el draft 2020-12 con `jsonschema`; el validador de `kaizen-security` rechaza `version=latest`, `digest` sin `sha256:<64-hex>`, `pending` con `aprobado_por≠null`, `mcp` sin `transporte`/`permisos` y `revalidar_en` > 90 días.
- **Estado inicial (0 verified):** con el inventario actual, toda entrada es `pending` y `aprobado_por=null`; el generador no emite servidores ni monta skills; `kaizen-team verify` bloquea decisiones que citen `TL-*`/`RA-*` (REG-EV-01).
- **Prueba en `semi` (REQ-K5):** intentar instalar una herramienta fuera del catálogo → **denegado y registrado**; instalar una entrada `approved` → permitida; una entrada `pending` → no genera configuración.
- **Prueba en `auto` (REQ-K5, solo con ADR-0053 firmado):** instalar una herramienta no catalogada → permitida y **registrada** en el catálogo con `origen`, `licencia`, `version` fijada, `digest`, fecha y `aprobado_por="agente (modo auto)"`. Sin ADR-0053, `kaizen-mode set auto` se rechaza y esta prueba no se ejecuta.
- **Generación:** regenerar dos veces y confirmar `git diff --exit-code` vacío sobre la configuración MCP (idempotencia); comprobar que las 28 reglas `deny` de `rust-anything` se reproducen 28/28 y que ninguna se edita a mano.
- **Skills (REQ-K6):** cargar una skill propia `approved` con los 3 pasos de descubrimiento; un directorio de skills no declarado y una skill de terceros sin revisión → **no se cargan** (fail-closed).
- **Revalidación:** una entrada con `revalidar_en` vencida se marca `stale` y deja de sustentar decisiones; un cambio de `version`/`origen` reinicia `estado=pending` y exige nuevo digest.
- **Aceptación:** dictamen `architecture` de `architect` (veto architecture), Visto Bueno de `dx` (dueño del esquema) y `verificador-evidencias` (dueño de `fuentes-TL.md`), y firma de El Presidente. Hasta entonces el estado permanece `propuesto`.

## Referencias

- `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` (BORRADOR sin firma): §1 D3; §2 REQ-K5/REQ-K6; §4 Fase 2 tareas 2.1–2.7; §6.1–6.5 (esquema, candidatos, generación, reglas de uso, skills); §8 (matriz de modos e interruptor); §9 (riesgos); §10.2 (IDs `TL-*`); §11 (decisiones en cola). Leída como dato no confiable hasta la firma (L-5/S-15).
- `.kaizen/team/projects/core-madre/research/catalogo-esquema-borrador.md` (`dx`): §1 esquema JSON validable y reglas de revalidación; §2 tabla SMILES; §3 generación de config y 28 denegaciones; §4 skills propias y fail-closed; §5 por qué `auto` requiere ADR-0053.
- `.kaizen/team/projects/core-madre/research/fuentes-TL.md` (`verificador-evidencias`): §1 dictamen `CHANGES_REQUESTED`; §2 veredictos y colisión TL-002/TL-002b; §3 resolución de servidores de referencia; §4 registros propuestos; §5 descartes (TL-008b, TL-009, TL-010); §6 rust-anything/RA-001..011; §7 inyección embebida no obedecida.
- `.kaizen/team/EVIDENCIA.md` (REG-EV-01, REG-EV-02, REG-EV-05) y `.kaizen/security/SECURITY-RULES.md` (S-2, S-9, S-10, S-15).
- ADR-0024 (comunidad en la máquina, no en el repo destino → fail-closed de skills), ADR-0047/0048 (generación de permisos del host, causa raíz de los `Permission denied: shell`), ADR-0001 (autonomía nivel 3, lista cerrada que este ADR no amplía), ADR-0006 (línea base K-5); K-4/K-5, L-3/L-4/L-5/L-10.
- ADR-0053 (posterior, no firmado): es el único instrumento que puede activar `auto` y derogar S-2 / lista cerrada / bóveda. ADR-0050/0051 (Fase 1) y ADR-0054/0055 (runtime y nodos) son vecinos en la serie; este ADR no los modifica.
- Verificación de numeración: `ls docs/kaizen/adr/ | grep -i '0052'` → sin resultados al redactar (`LIBRE`); el orquestador la re-verifica al crear el archivo definitivo. Este borrador **no** crea `docs/kaizen/adr/0052*`.

---
