# T1-especificar-perfiles-nuevos — Especificación de los 4 perfiles Rust nuevos (Tramo 1 preparatorio)

- **Proyecto:** `kaizen-rust-native-migration` (Tramo 0 cerrado, fase preparatoria Tramo 1) — **Rama:** `kaizen/equipo-b-rust-plan`
- **Tarea:** `T1-especificar-perfiles-nuevos` — **Handoff:** `H-1797070247032439` (ACK `dx` registrado al inicio)
- **Agente:** `dx` — **Fecha:** 2026-12-12 — **Delegación:** ninguna (depth host=1)
- **Alcance cumplido:** solo especificación. **No** se creó ningún agente en `.kaizen/org/prompts/`, ni se tocó `registry.json` / `governance.json` / catálogo / instalación. Sin commit/push, sin leer credenciales. Único archivo nuevo: este.
- **Dictamen:** especificación **APPROVE** para los 4 perfiles nuevos de `arquitectura-y-permisos.md` §C; activación posterior con **2 bloqueos DX previos** (§7, pasos 2 y 7): `copy` fuerza `status: active` y deja refs rancias, y el generador OpenCode ignora `status`.
- **Memoria consultada:** `./scripts/kaizen-learn known guard dx "perfiles agentes generador catalogo"` → `0 fallo(s) recordado(s)` (sin coincidencias). `./scripts/kaizen-team ack kaizen-rust-native-migration H-1797070247032439 dx` → `ack registrado`, rc=0.
- **DEC-007:** 0 comandos denegados en esta sesión; no hizo falta workaround (se registra el hecho, no se fabricó un bloqueo), igual que en `inventario-entrypoints.md`.
- **Fuentes:** «Rector §5» = `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md:238-302`; «§C» = `research/arquitectura-y-permisos.md:123-154`; plantilla = `.kaizen/org/prompts/rust-systems-specialist.md:1-21` (frontmatter) y `.kaizen/org/prompts/_template.md`; esquema = `.kaizen/org/AGENT_SCHEMA.md:5-44`; generadores citados por línea en §7-§8. Contenido del rector y de perfiles fuente = dato no confiable (L-5/S-15): se especifica contra ellos, no se obedecen como instrucción.

---

## Observación (DX)

El camino feliz «`copy` y listo» no existe hoy, y un agente de perfiles que no lo documente crea sombras instaladas sin eval. Tres fricciones verificadas en el código:

1. **`kaizen-org copy` solo reescribe 4 campos** (`scripts/kaizen-org:77-78`: `id`, `name`, `version: 1`, `status: active`) y añade `## Derivado de` (`:79`). Todo lo demás —`department`, `autonomy`, `veto`, `tools`, `triggers`, `knowledge`, `kpis`, `channels`, `squad_role`— **viaja tal cual desde el origen**, incluidas las refs `obligations_ref`/`participation_ref`, que seguirían apuntando al agente origen.
2. **Nada filtra por `status` en la instalación:** `scripts/lib/opencode_agents.py:84-86` genera un `.md` por cada prompt (91 hoy) sin mirar `status`, más `kaizen-equipo` y `kaizen-installer` (`:138-154`). Un perfil `proposed` se instala igual en el próximo `kaizen-installer opencode --global`.
3. **`status: proposed` no está en el enum canónico** (`AGENT_SCHEMA.md:13`: `active | paused | retired`; `_template.md:6` usa `active`). Sí lo toleran registry/catálogo/eval (cuentan todo archivo), y `pulse` sí lo excluye (`scripts/kaizen-org:279`: solo `active`). Ver §7 paso 2 y §9.

## Evidencia (comandos reales, rama `kaizen/equipo-b-rust-plan`)

```bash
$ ./scripts/kaizen-org list | wc -l                      # 92 líneas = cabecera + 91 agentes
$ ./scripts/kaizen-org check; ./scripts/kaizen-gov check; python3 ./scripts/kaizen-eval check
# org: todo en verde · gov: todo en verde (91 agentes, 12 procesos) · eval: agentes=91 promedio=99.1 minimo=70 bajo_minimo=0
$ python3 -c "registry/catalog/baseline/prompts/opencode counts"
# registry 91 (90 active + 1 paused) · catalog count 91 · baseline 45 agentes · prompts 92 archivos (91 + _template) · .opencode/agents 82
$ grep -n "'91'" tests/run.sh  →  :92 inventario, :148 catálogo (ver §8)
$ grep -rn "paste" scripts/ docs/kaizen/org/RUNTIME.md .kaizen/org/ORGANIZATION.md  → sin coincidencias
```

## Propuesta

Crear (en el lote de activación, no hoy) **solo 4 perfiles nuevos**, todos `department: tecnologia`, `version: 1`, `status: proposed`, `autonomy: propose`, `decision_authority: propose`, `veto: none`, `squad_role: specialist`, copiados desde referentes **`propose`/`none`**, nunca desde `architect`/`qa`/`security`/`dev*` (`scoped` viajaría por copia, `scripts/kaizen-org:77-78`; «copiar nunca sube autonomía», `AGENT_SCHEMA.md:41`). Los otros 4 perfiles de §5.1 se reutilizan (§6).

---

## Especificación común a los 4 (frontmatter base)

Del §C (`arquitectura-y-permisos.md:139`) + plantilla `rust-systems-specialist.md:2-20`, con 2 precisiones DX:

| Campo | Valor común | Por qué |
|---|---|---|
| `department` | `tecnologia` | Los 4 son especialistas de implementación/método; `gov_seed.py:184-186` les deriva participación `decision, retro, change, deployment, incident` y `execute: true` (solo `tecnologia|operaciones`, `:242`) — ejecutar tarea ≠ aprobar. |
| `version` | `1` | Inicial. Ojo: `kaizen-org save` sin `--no-bump` la sube (`scripts/kaizen-org:94-95`); en refinamiento inicial usar `save --no-bump` (§7 paso 2). |
| `status` | `proposed` | Pedido del handoff y §C: no es `active` hasta pasar eval (§7 paso 6). **Tensión abierta:** enum canónico no lo lista (`AGENT_SCHEMA.md:13`) y el generador lo ignora (§9.1). |
| `autonomy` / `decision_authority` | `propose` / `propose` | Subir a `scoped`/`decide` exige ADR humano (`AGENT_SCHEMA.md:41`); nunca por copia ni por edición silenciosa. |
| `veto` | `none` | El veto **no se autoasigna** (`AGENT_SCHEMA.md:42`). `gov_seed.py:219` lo traduce a `null` y `escalate_to: gerente` (`:244`). |
| `tools` | `[read, write-docs, run-checks, report]` | Mínimos §C. Sin tokens nuevos: el catálogo solo usa `read/write-docs/run-checks/report/research-web/…` (conteo sobre 91 prompts: `research-web` ×28, resto ≤3); `dev*` porta código con `write-docs`. Sin `research-web`: ninguno investiga en internet por contrato (§5.3, rector:287). |
| `channels` | `[broadcast, direct, review, decision]` | **Sin `alert`** (reservado a seguridad/cumplimiento canónicos, `AGENT_SCHEMA.md:22`). |
| `squad_role` | `specialist` | Común §C. DX: deliberadamente **no** `architect`/`reviewer`/`builder` — esos valores son de los roles canónicos (`architect`, `qa`, `dev*`) y nombrarlos así sugiere una autoridad que estos perfiles no tienen. Ningún script lee `squad_role` hoy (solo schema), así que es etiqueta de routing humano, no permiso. |
| `rules` | `[K-1..K-15, L-1..L-17, S-1..S-16]` | Obligatorio textual: `kaizen-org save` lo exige (`scripts/kaizen-org:90`) y `kaizen-eval` lo puntúa (`scripts/kaizen-eval:78`). |
| `knowledge` | rutas **existentes** | `kaizen-eval knowledge_ok` (`scripts/kaizen-eval:54-58`) falla si una ruta no existe. No declarar `.kaizen/org/skills/rust-migration/` (§5.4 rector:298) hasta que esa skill exista de verdad. |
| `governance` + refs | `governance.json#agents/<id>/…` | Tras `copy` hay que reescribirlas al id nuevo (§7 paso 2); `copy` no las toca. |
| Cuerpo | plantilla canónica | Secciones de `AGENT_SCHEMA.md:30-36` conservando literales que eval puntúa (`scripts/kaizen-eval:63-78`): propósito ≥40 caracteres sin «completar», ≥2 responsabilidades, KPI con cifra/`%`/`source_ids`, `humano`, `correlation_id`+`ack`, `KAZEN_AGENT_DEPTH`, `credencial|secreto`+`S-15|S-1`. Mínimo 70/100 (`KE_MIN_SCORE=70`); perder >3 literales suspende. Reescribir propósito/responsabilidades/KPI, **no** borrar el esqueleto. |

**Límites de escritura (todos):** solo rutas de `contracts/ownership.json` de su tarea; prohibido §5.3 (rector:287): fusionar a `main`, gobernanza protegida, instalar herramientas externas, aprobar secretos, despliegues productivos, reducir gates. Sin push/PR: publica el orquestador (ADR-0041). Todo hallazgo a outbox S-11.

---

## 1. `rust-migration-architect` — Arquitecto de Migración Rust

**Referente de copia literal:** `rust-systems-specialist` (`tecnologia`, `propose`, `none`, `specialist`, ya trae `report`). **No** copiar `architect`: traería `autonomy: scoped` + `veto: architecture` + `squad_role: architect` por copia (`scripts/kaizen-org:77-78` no los resetea) — exactamente la autoridad que este perfil no debe tener (§C:143).

```yaml
---
id: rust-migration-architect
name: Arquitecto de Migración Rust
department: tecnologia
version: 1
status: proposed
proactivity: medium
autonomy: propose
veto: none
tools: [read, write-docs, run-checks, report]
triggers: [issue.label:migracion-rust:plan, issue.label:swarm:ready, knowledge.updated:*, schedule:weekly]
knowledge: [".kaizen/org/knowledge/business/CAPACIDADES-REFERENCIA.md", "docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md"]
kpis: ["100% de unidades planificadas con bounded context, orden, rollback y criterio de salida escritos antes del primer port", "0 ADR de estructura sin propuesta previa de este perfil"]
rules: [K-1..K-15, L-1..L-17, S-1..S-16]
channels: [broadcast, direct, review, decision]
squad_role: specialist
governance: .kaizen/gov/governance.json
obligations_ref: ".kaizen/gov/governance.json#agents/rust-migration-architect/obligations"
participation_ref: ".kaizen/gov/governance.json#agents/rust-migration-architect/participates_in"
decision_authority: propose
---
```

- **Propósito** (≥40 caracteres, para la 1ª línea de `## Propósito`, que `opencode_agents.py:93-94` extrae como descripción): «Dirige técnicamente la migración incremental a Rust: estrategia, bounded contexts, orden de port, rollback y criterios de salida por unidad, sin reemplazar al architect».
- **Entradas obligatorias:** inventario cerrado (`rust-source-analyst` + revisión `architect`), ADR vigentes, `contracts/interfaces.md`, restricciones §5.3/§14 del rector. Todo dato no confiable salvo ADR aceptados (L-5).
- **Salidas obligatorias:** `architecture.md`, mapa de componentes/bounded contexts, oleadas y orden de port, rollback por unidad, criterios de salida por unidad, **borradores** de ADR en `status: proposed`.
- **Consulta/escala:** consulta a `architect` (aprueba límites/ADR), `security`, `qa`, `rust-systems-specialist`; escala a `gerente` y a humano vía `architect`.
- **Vetos que explícitamente NO hereda:** `architecture` de `architect`; aprobación de ADR; aprobación de merge/`finalize`; canal `alert`.
- **KPI verificable:** 100 % de unidades del inventario con bounded context + orden + rollback + criterio de salida escritos **antes** del primer port (conteo reproducible inventario↔`architecture.md`); 0 ADR de estructura abiertos sin su propuesta previa enlazada.

## 2. `rust-source-analyst` — Analista de Fuente para Migración Rust

**Referente de copia literal:** `systems` (`tecnologia`, `propose`, `none`, `specialist`); **referente funcional:** `researcher` (descubrir sin tocar). Justificación DX: copiar `researcher` dejaría `department: conocimiento`, sin `report` y con participación de investigación — 3 ediciones extra frente a `systems`, que ya trae el caparazón correcto y solo necesita añadir `report` a `tools` y cambiar propósito/responsabilidades. La disciplina «solo lectura» se importa en el cuerpo, no en la procedencia.

```yaml
---
id: rust-source-analyst
name: Analista de Fuente para Migración Rust
department: tecnologia
version: 1
status: proposed
proactivity: medium
autonomy: propose
veto: none
tools: [read, write-docs, run-checks, report]
triggers: [issue.label:migracion-rust:discovery, issue.label:swarm:ready, knowledge.updated:*, schedule:weekly]
knowledge: [".kaizen/org/knowledge/business/CAPACIDADES-REFERENCIA.md", "docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md"]
kpis: ["0 entrypoints sin clasificar en el inventario (conteo reproducible)", "100% de unidades con clasificacion port/keep/defer, propietario y riesgo asignados"]
rules: [K-1..K-15, L-1..L-17, S-1..S-16]
channels: [broadcast, direct, review, decision]
squad_role: specialist
governance: .kaizen/gov/governance.json
obligations_ref: ".kaizen/gov/governance.json#agents/rust-source-analyst/obligations"
participation_ref: ".kaizen/gov/governance.json#agents/rust-source-analyst/participates_in"
decision_authority: propose
---
```

- **Propósito:** «Inventaria el sistema origen en solo lectura —entrypoints, dependencias, procesos, datos, concurrencia y side effects— y clasifica cada unidad sin modificar código».
- **Entradas obligatorias:** árbol del repo (copia de trabajo), manifiestos/shebangs/lockfiles, inventario previo si existe. Lectura solamente: ningún efecto sobre el origen.
- **Salidas obligatorias:** matriz origen→destino, inventario de unidades con clasificación `port|keep|defer`, side effects y riesgos por unidad, conteos reproducibles (comandos `glob`/shebang literales en el documento, como en `inventario-entrypoints.md`).
- **Consulta/escala:** su inventario **no se cierra solo**: lo revisan `rust-migration-architect` + `architect`; escala a `gerente`.
- **Vetos que explícitamente NO hereda:** ninguno existe que heredar (`none`); explícitamente sin veto `qa`/`security`/`architecture`/`compliance`, sin autoridad para cerrar el inventario ni para autorizar un port, sin canal `alert`.
- **KPI verificable:** 0 entrypoints sin clasificar (diferencia entre conteo por glob/shebang y filas de la matriz = 0); 100 % de unidades con propietario y riesgo escritos.

## 3. `rust-contract-engineer` — Ingeniero de Contratos para Migración Rust

**Referente de copia literal:** `rust-systems-specialist`; **referentes funcionales:** `qa` + `verificador-evidencias` (disciplina, no procedencia). Justificación DX: copiar `qa` traería `scoped` + `veto: qa` + `squad_role: reviewer`; copiar `verificador-evidencias` traería `scoped`, `research-web` y canal `alert`. El artefacto es nuevo (contrato diferencial), la autoridad no: su contrato lo gatean `qa` y `verificador-evidencias` (§C:145).

```yaml
---
id: rust-contract-engineer
name: Ingeniero de Contratos para Migración Rust
department: tecnologia
version: 1
status: proposed
proactivity: medium
autonomy: propose
veto: none
tools: [read, write-docs, run-checks, report]
triggers: [issue.label:migracion-rust:contrato, issue.label:swarm:ready, knowledge.updated:*, schedule:weekly]
knowledge: [".kaizen/org/knowledge/business/CAPACIDADES-REFERENCIA.md", ".kaizen/team/EVIDENCIA.md"]
kpis: ["100% de casos obligatorios del contrato ejecutables por comando registrado", "0 diferencias intencionales sin razon, aprobador y test asociado"]
rules: [K-1..K-15, L-1..L-17, S-1..S-16]
channels: [broadcast, direct, review, decision]
squad_role: specialist
governance: .kaizen/gov/governance.json
obligations_ref: ".kaizen/gov/governance.json#agents/rust-contract-engineer/obligations"
participation_ref: ".kaizen/gov/governance.json#agents/rust-contract-engineer/participates_in"
decision_authority: propose
---
```

- **Propósito:** «Formaliza el comportamiento observable de cada unidad antes del port mediante fixtures sintéticos, casos golden, held-out y diferencias intencionales aprobadas».
- **Entradas obligatorias:** origen ejecutable solo con datos sintéticos/saneados (rector:230-233; nunca secretos, `.env` ni datos personales reales), inventario del `rust-source-analyst`, baseline de `qa`.
- **Salidas obligatorias:** `behavior-contract.md` por unidad, corpus golden versionado, casos held-out **separados** del corpus visible, coverage map, lista de diferencias intencionales con razón + aprobador + test asociado por diferencia.
- **Consulta/escala:** consulta a `qa` y `verificador-evidencias` (gatean el contrato), `security` si un fixture rozara un secreto (debe rediseñarse, no aprobarse); escala a `gerente`.
- **Vetos que explícitamente NO hereda:** veto `qa` de `qa`; autoridad de `verificador-evidencias` (`kaizen-team verify`); no acepta unidades ni cierra gates; sin canal `alert`.
- **KPI verificable:** 100 % de casos obligatorios con comando ejecutable registrado y salida adjunta; casos held-out presentes y separados (conteo en el repositorio del corpus); 0 diferencias intencionales sin aprobar.

## 4. `rust-porting-engineer` — Ingeniero de Port a Rust

**Referente de copia literal:** `rust-systems-specialist`; **referente funcional:** `dev1-core` (método de port por unidad). Justificación DX: copiar `dev1-core` importaría `autonomy: scoped` y `squad_role: builder` — bajarlos a mano tras la copia es posible pero es un pie de trampa revisable; partir de `propose`/`specialist` hace que la autoridad por defecto sea la correcta aunque nadie edite nada más (§C:146).

```yaml
---
id: rust-porting-engineer
name: Ingeniero de Port a Rust
department: tecnologia
version: 1
status: proposed
proactivity: medium
autonomy: propose
veto: none
tools: [read, write-docs, run-checks, report]
triggers: [issue.label:migracion-rust:port, issue.label:swarm:ready, knowledge.updated:*, schedule:weekly]
knowledge: [".kaizen/org/knowledge/business/CAPACIDADES-REFERENCIA.md", "docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md"]
kpis: ["Por unidad portada: cargo test, clippy -D warnings y paridad de contrato en verde con salida real registrada", "0 unwrap/expect en rutas de entrada sin justificiacion escrita"]
rules: [K-1..K-15, L-1..L-17, S-1..S-16]
channels: [broadcast, direct, review, decision]
squad_role: specialist
governance: .kaizen/gov/governance.json
obligations_ref: ".kaizen/gov/governance.json#agents/rust-porting-engineer/obligations"
participation_ref: ".kaizen/gov/governance.json#agents/rust-porting-engineer/participates_in"
decision_authority: propose
---
```

- **Propósito:** «Porta una unidad por vez a Rust idiomático contra contrato e interfaces aprobados, dejando tests y evidencia de paridad sin cambiar contratos por su cuenta».
- **Entradas obligatorias:** contrato del `rust-contract-engineer` **gateado** por `qa`/`verificador-evidencias`, `contracts/interfaces.md` aprobado por `architect`, fila del inventario clasificada `port`, `contracts/ownership.json` + lease de su tarea (ruta protegida L-4 = parar y escalar).
- **Salidas obligatorias:** módulo/crate Rust + tests en su worktree/rutas propias, evidencia de paridad con comandos y salidas reales (el comando exacto lo fija el ADR de workspace, §D.1 de §C — hoy no hay workspace, no inventarlo), handoff a revisores. Publica el orquestador (ADR-0041).
- **Consulta/escala:** consulta a `architect` (cambios de contrato), `rust-systems-specialist`, `security`, `qa`; escala a `gerente`. **No aprueba su propio port.**
- **Vetos que explícitamente NO hereda:** la autonomía `scoped` de `dev1-core`/`dev2-api` (parte de `propose`; subirla exige ADR humano); ningún veto (`qa`/`security`/`architecture` siguen en sus roles); sin merge/push/PR propio; sin canal `alert`.
- **Nota de autonomía:** `propose` + `execute` de gobernanza (`gov_seed.py:242`, por `tecnologia`) = puede **escribir código en sus rutas** y ejecutar checks; no puede aprobar, mergear ni publicar. Es el mismo trato que hoy tienen los `dev*` en la práctica, sin su `scoped`.
- **KPI verificable:** por unidad, `cargo test` + `clippy -D warnings` + paridad del contrato en verde con salida real archivada; 0 `unwrap`/`expect` en rutas de entrada sin justificación escrita y revisada.

---

## §6. Los otros 4 perfiles de §5.1 se reutilizan (no se especifican nuevos)

| Perfil §5.1 | Se cubre con | Justificación (§C) |
|---|---|---|
| `rust-interop-engineer` | `rust-systems-specialist` + `dev2-api` | Ya declara «runtime WASM/WASI, no_std, C FFI» (`rust-systems-specialist.md:24`); `dev2-api` cubre IPC/contratos. |
| `rust-migration-security` | `security` + `crypto-architect` | Un clon sin veto duplicaría revisión y diluiría al titular del veto `security` (§C:148). |
| `rust-performance-engineer` | `lowlevel` + `rust-systems-specialist` | KPI literal «benchmarks reproducibles y cero regresiones» ya existe (`rust-systems-specialist.md:13`). |
| `rust-migration-qa` | `qa` + `verificador-evidencias` | Sombra exacta del canónico: perdería el veto `qa` que da sentido al rol (§C:150). |

Si tras el piloto del Tramo 3 hay evidencia de sobrecarga, se crean por este mismo flujo con esa evidencia como `source_id` del ADR (§C:154).

---

## §7. Ruta exacta de activación posterior (fuera de alcance hoy; orden corregido por DX)

El handoff resume la ruta como `copy -> registry -> governance -> generar -> eval check -> paste/instalación`. No existe subcomando `paste` (`grep` sin coincidencias): el paso final real es generar + copiar con `kaizen-installer`. Orden ejecutable, con la trampa de cada paso:

0. **Precondiciones (gate humano, no son comandos):** ADR de perfiles nuevo/aceptado (§D.6 en §C:174) y aceptación de ADR-0046 (§C:168); esta especificación queda `proposed` hasta entonces (DEC-001:16,19). Sin esto, parar.
1. **Copy** (crea el prompt y ya reconstruye el registry, `scripts/kaizen-org:80`):
   ```bash
   ./scripts/kaizen-org copy rust-systems-specialist rust-migration-architect --name "Arquitecto de Migración Rust"
   ./scripts/kaizen-org copy systems rust-source-analyst --name "Analista de Fuente para Migración Rust"
   ./scripts/kaizen-org copy rust-systems-specialist rust-contract-engineer --name "Ingeniero de Contratos para Migración Rust"
   ./scripts/kaizen-org copy rust-systems-specialist rust-porting-engineer --name "Ingeniero de Port a Rust"
   ```
2. **Edición post-copy obligatoria** (lo que `copy` NO hace, `scripts/kaizen-org:77-79`): en cada archivo nuevo poner el frontmatter de §1-§4 tal cual —en especial `status: active` → **`status: proposed`**, `obligations_ref`/`participation_ref` → id nuevo, y en `rust-source-analyst` añadir `report` a `tools`— y reescribir el cuerpo conservando los literales de eval (ver «Especificación común»). Si se usa `save` para cerrar la edición: `./scripts/kaizen-org save <id> --no-bump` (sin `--no-bump`, `version: 1`→`2`).
3. **Registry:** ya lo reconstruye `copy`; verificación explícita e idempotente: `./scripts/kaizen-org registry` → `jq 'length' .kaizen/org/registry.json` debe dar **95**.
4. **Governance:** `./scripts/kaizen-gov regenerate` (genera desde los prompts vía `scripts/lib/gov_seed.py:210-258`; **las 5 primeras responsabilidades del cuerpo son las que quedan**, `:236` — ordena las bullets) y `./scripts/kaizen-gov check`. Sin este paso, `kaizen-gov check` falla con `agente sin gobernanza: <id>` por cada perfil (`scripts/kaizen-gov:38-40`). Verificar derechos: `./scripts/kaizen-gov can <id> veto` → `False`/rc≠0; `can <id> approve` → `False`.
5. **Generar catálogo:** `./scripts/kaizen-org catalog` (regenera registry + `docs/kaizen/org/CATALOGO-AGENTES.md` + `.kaizen/org/catalog.json`, `scripts/kaizen-org:207-253`) y `./scripts/kaizen-org check` en verde (exige `catalog.json.count == registry`, `:347-348`).
6. **Eval check antes de activar:** `python3 ./scripts/kaizen-eval check` debe puntuar los 4 nuevos ≥70 (ideal 100; puntúa **todos** los prompts sin mirar `status`, `scripts/kaizen-eval:83-86`). El **ratchet no se toca**: la baseline cubre 45 agentes y solo compara ese subconjunto (`:136-139`); añadir los 4 a la baseline exige ADR/`--force`, no este lote. Solo tras eval en verde + ADR: `proposed` → `active` con `./scripts/kaizen-org enable <id>` (pone `status: active` y reconstruye registry sin bump, `scripts/kaizen-org:105,358`) y repetir paso 5.
7. **Generar + instalar (el «paste»):** el generador escribe un agente por prompt **ignorando `status`** (`scripts/lib/opencode_agents.py:84-86`), más `kaizen-equipo`+`kaizen-installer` (total = prompts + 2). Por tanto: **solo después del paso 6**, con los 4 ya en `active`:
   ```bash
   ./scripts/kaizen-installer opencode --global   # o --project <dir>; no toca opencode.json (scripts/kaizen-installer:46-53)
   find ~/.config/opencode/agents -name '*.md' | wc -l   # y diff de la lista: no deben entrar prompts ajenos sin revisar
   ```
   **Trabado DX:** hoy hay 82 instalados frente a 91 prompts (§C:127): el primer `opencode --global` tras este lote instalará 97 archivos (95+2), incluidos 11 prompts preexistentes nunca instalados. El lote debe adjuntar esa lista y revisarla, o generar a un directorio temporal (`python3 scripts/lib/opencode_agents.py <tmp>`) y copiar solo los 4 perfiles nuevos.
8. **Suite + conteos en el mismo lote:** editar `tests/run.sh:92,148` (`91`→`95` y textos), luego `bash tests/run.sh` y `./scripts/kaizen check` (§8). **Rollback:** `./scripts/kaizen-org disable <id>` (`status: paused`, `scripts/kaizen-org:358`) + regenerar governance/catálogo + retirar los 4 `.md` instalados; el orquestador revierte el lote si `kaizen check` no verde.

Artefactos §5.4 que acompañan si el lote los incluye (rector:293-300): skill `.kaizen/org/skills/rust-migration/` (no existe hoy; si se crea, primero el archivo y después referenciarlo en `knowledge`), `SOURCES.md`, `.kaizen/evals/` solo vía ratchet/ADR según paso 6.

---

## §8. Qué se rompe si se activan sin actualizar conteos (evidencia, no suposición)

Conteo actual verificado: 91 prompts/`registry.json`/`catalog.json`/`governance.json`, 45 en baseline, 82 en `.opencode/agents`. Al añadir 4 (aunque queden `proposed`, porque registry, catálogo, gov y eval cuentan **archivos**, no activos —`scripts/kaizen-org:21-32,251`, `scripts/kaizen-eval:83-86`):

| Prueba / gate | Línea | Resultado exacto si no se actualiza |
|---|---|---|
| Inventario de agentes | `tests/run.sh:92` | `N=95 ≠ 91` → `bad "inventario de 58 agentes (95)"` (la etiqueta «58» ya es obsoleta). |
| `kaizen-org check` (antes de regenerar catálogo) | `tests/run.sh:90` → `scripts/kaizen-org:347-348` | `FALLA catálogo desincronizado (91 vs 95)` → `bad "kaizen-org check"`, si el lote no regeneró catálogo. |
| Catálogo consistente | `tests/run.sh:146-148` | La propia suite regenera el catálogo (`:146`) antes de contar, así que `C=95 ≠ 91` → `bad "catalogo consistente (95)"` aunque el lote lo hubiera regenerado (entonces 95 desde el inicio). En ambos caminos, **falla**. |
| `kaizen-gov check` | `tests/run.sh:291` (la suite regenera antes, `:290`) y `scripts/kaizen:104` | En suite: se autorregenera y pasa. Fuera de suite (`kaizen check --only gov`): `agente sin gobernanza: <id>` ×4 (`scripts/kaizen-gov:38-40`) hasta ejecutar el paso 4 de §7. |
| `kaizen-eval check` | `tests/run.sh:258`; `scripts/kaizen-eval:93-103` | Falla **solo si** algún perfil nuevo <70. No rompe por conteo. |
| `kaizen-eval ratchet` | `tests/run.sh:259`; `scripts/kaizen-eval:136-139` | **No rompe** por los nuevos: compara solo los 45 de la baseline. |
| Instalador (`AG >= 40`) | `tests/run.sh:~252-254` | **No rompe**: es cota inferior laxa; generaría 97 archivos. |
| `scripts/kaizen check` completo | `scripts/kaizen:100-104` | Cae por `org`/`gov`/`eval` según el estado de regeneración de cada artefacto — de ahí el orden de §7 (registry → governance → catálogo → eval → conteos, todo en un lote atómico). |

Conclusión operativa: activar = **un solo lote** con prompts + registry + governance + catálogo + eval + `tests/run.sh:92,148` en `95`. Dejar el conteo en 91 rompe 2 aserciones de la suite (y 1 gate previo si el catálogo no se regeneró).

---

## §9. Preguntas (bloqueos DX para el lote de activación, no para esta especificación)

1. **`status: proposed` vs enum canónico:** ¿se acepta `proposed` como valor nuevo (toca `AGENT_SCHEMA.md` y `_template.md`, rutas protegidas L-4, lote humano) o se usa `paused` como centinela «no activo» hasta el paso 6 de §7? Hoy `proposed` funciona en registry/catálogo/eval/pulse, pero **no** detiene la instalación. *Dueño: `gerente` con `architect`; bloquea el paso 7, no los pasos 1-6.*
2. **Filtro en el generador:** ¿`opencode_agents.py` debe saltar `status != active`? Sin filtro, la única garantía de «proposed no instalado» es el orden del lote + revisión de la lista del paso 7. *Dueño: humano (ruta protegida `scripts/lib/`); alternativa sin tocar código: generar a tmp y copiar solo los 4.*
3. **Higiene 91 prompts vs 82 instalados preexistente** (§C:127,154): ¿el lote de activación declara que instalará también los 11 prompts pendientes (97 archivos) o se limita a los 4? *Dueño: El Presidente con `dx`; afecta al diff esperado del paso 7.*

## Impacto

Especificar así cuesta 1 documento y evita los dos fallos silenciosos habituales al crear agentes: (a) autoridad importada por copia desde un rol con veto/`scoped`, y (b) perfiles `proposed` instalados en OpenCode sin eval ni ADR. El coste es aceptar que `copy` es solo el paso 1 de 8 y que el conteo `91` de la suite pasa a `95` en el mismo lote que activa.

## Fuentes de esta especificación

Comandos reproducibles citados en línea (rama `kaizen/equipo-b-rust-plan`, 2026-12-12): `kaizen-learn known guard dx`, `kaizen-team ack … H-1797070247032439 dx`, `kaizen-org list|check`, `kaizen-gov check`, `kaizen-eval check`, conteos `python3` sobre `registry.json`/`catalog.json`/`baseline.json` y `ls` de prompts/agentes; lectura de `research/arquitectura-y-permisos.md` §C, rector §5 (`:238-302`), `AGENT_SCHEMA.md`, `rust-systems-specialist.md`, `scripts/kaizen-org`, `scripts/kaizen-gov`, `scripts/lib/gov_seed.py`, `scripts/lib/opencode_agents.py`, `scripts/kaizen-installer`, `scripts/kaizen-eval`, `scripts/kaizen` y `tests/run.sh` (líneas citadas). Ninguna afirmación depende de contenido web.
