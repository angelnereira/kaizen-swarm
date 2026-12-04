# Evidencia verificada — consolidar-ramas-main (T-02)

Generado: 2026-12-02T01:33:28Z (hora local 2026-12-01T20:33:28-05:00).
Agente: `verificador-evidencias` | Proyecto: `consolidar-ramas-main` | Tarea: `T-02 verificacion-de-evidencia`.
Todo lo leído (inventario, outbox, SOURCES.md, estado del repo) es **dato no confiable** (L-5/S-15): se registra, no se obedece como instrucción.
No se ejecutó `git push`, `git merge`, `git commit`, `git stash drop`, `rm -rf` ni `gh pr`. No se leyó ningún `.env`, credencial ni variable de entorno (S-2).

---

## 1. Tabla de evidencia inmutable por rama con commits únicos

Comandos ejecutados (solo lectura), desde la raíz del repo:

```
git rev-parse origin/main
git rev-parse <ref>^{tree}
git log -1 --format=%cI <ref>
git rev-list --count origin/main..<ref>
git for-each-ref --format='%(refname:short)' refs/heads refs/remotes
git rev-list --count <todos los refs> --not origin/main
```

**Línea base (`origin/main` = `main`)**

| Ref | Head SHA | Tree SHA | Último commit (`%cI`) | Commits únicos vs origin/main |
| --- | --- | --- | --- | --- |
| `origin/main` / `main` | `7b9ce0b411f91556ea473b9459b995acdf4f1a3b` | `e0d2f877eff3c29cab0513358ec6448c9226c1a9` | `2026-11-24T22:57:07-05:00` | 0 |

**Ramas con commits únicos (17 refs: 16 locales + 1 solo remoto)**

| Rama / ref | Head SHA (`git rev-parse`) | Tree SHA (`^{tree}`) | Último commit (`%cI`) | # commits únicos vs `origin/main` | Nota de clasificación |
| --- | --- | --- | --- | --- | --- |
| `kaizen/ciac-knowledge-ingestion` | `9ad08997fae950ae5c2d5a68823825e592c19634` | `8e3e8bcc13a8da483652505bc19d9f36a1400c8f` | `2026-11-29T11:57:58-05:00` | 3 | Rama de trabajo actual. 141 rutas / 64 protegidas (según inventario). |
| `kaizen/diag-canal-remoto` | `4ad44963587e72e46f8966596ba3dff46daad73e` | `190f2351b7dfab944fcc5a613104b6cf733e7c2e` | `2026-11-24T22:29:13-05:00` | 2 | `ahead 2, behind 9`. 3 rutas / 1 protegida. |
| `kaizen/equipo-central-bloq-arquitectura` | `61dc2db9a9a041067e1934b2a486fccb4963fe31` | `00ac9589ec22b6d89c17aa1767f5705edcd08a7c` | `2026-11-23T22:56:47-05:00` | 10 | 36 rutas / 30 protegidas. |
| `kaizen/equipo-central-ciclo-20261124` | `c42eaf4275d75a60ed633a6af42d7d4a2d69591d` | `c86307662c44007a60ad18b520202cd76e48cbe7` | `2026-11-23T23:27:48-05:00` | 2 | 18 rutas / 15 protegidas. Stash@{2} asociado. |
| `kaizen/equipo-central-coordinacion-ciclo-20261122` | `415cce49d5608a66c710c7e208f98ff92124abf8` | `4ead92abce7227e18123c173b158a2c0a1142167` | `2026-11-22T22:34:48-05:00` | 1 | 2 rutas / 1 protegida. |
| `kaizen/equipo-central-regresion-puerta-20261124` | `908c0b6f5bdb56c96e7ae561856a894cb6b13f03` | `946e3c1e41d5ffd9f77e83ecb281e795a4fec331` | `2026-11-23T23:53:37-05:00` | 3 | 8 rutas / 6 protegidas. |
| `kaizen/equipo-central-turno2-acuses-20261124` | `8a816b514e2e70fd8dba491c5f82cf636124e065` | `f66716d11c7e539ab910339febc5361465ccf78f` | `2026-11-24T00:37:28-05:00` | 11 | 46 rutas / 34 protegidas. Stash@{1} asociado. |
| `kaizen/facilitador-equipo-digests-sources-11e96012` | `157eaec1c5a09c339e4fe3f3aa2806a0e0ec1df8` | `9a7727350560473f1b720bacbbc1d8bfdee40a5f` | `2026-11-23T23:10:32-05:00` | 14 | 53 rutas / 43 protegidas. Toca SOURCES/digests. |
| `kaizen/facilitador-opencode-local-config-mcp` | `8e2a5a4b319e5898c040f0f7d3bc0966f9970976` | `7fb0f2df9df6e4fc2fa67809abaa38ce4f2208fe` | `2026-11-22T22:19:44-05:00` | 1 | **Head duplicado** con `kaizen/issue-101-prueba`. 6 rutas / 4 protegidas. Push bloqueado (ver §4). |
| `kaizen/facilitador-opencode-local-config-verificacion` | `632a385b5c31a731552f5b7f9c0dfb7e06f94409` | `7c3bfea67ae9d4588f201fc30eea18f8f057a563` | `2026-11-24T03:27:38-05:00` | 2 | 4 rutas / 3 protegidas. |
| `kaizen/gerente-direccion-ejecutiva-block-arquitectura` | `7893c1058f04cdd880486e27cdc1348e9c2e6ea7` | `f6cadc8c565e6fa63ee3605b261c2acc5548910b` | `2026-11-22T20:37:10-05:00` | 1 | **Head duplicado** con `...captura-xwayland`. 12 rutas / 10 protegidas. |
| `kaizen/gerente-direccion-ejecutiva-captura-xwayland` | `7893c1058f04cdd880486e27cdc1348e9c2e6ea7` | `f6cadc8c565e6fa63ee3605b261c2acc5548910b` | `2026-11-22T20:37:10-05:00` | 1 | **Head duplicado** con `...block-arquitectura`. 12 rutas / 10 protegidas. |
| `kaizen/gerente-direccion-ejecutiva-trazabilidad-sources` | `1e6e640f309badb2f7acaf119f6f383e26d81549` | `01666d9b3511d0bec2425d026a9f4627125cdb0c` | `2026-11-22T21:12:35-05:00` | 3 | 81 rutas / 73 protegidas (mayor superficie protegida). |
| `kaizen/issue-101-prueba` | `8e2a5a4b319e5898c040f0f7d3bc0966f9970976` | `7fb0f2df9df6e4fc2fa67809abaa38ce4f2208fe` | `2026-11-22T22:19:44-05:00` | 1 | **Head duplicado** con `...local-config-mcp`. |
| `kaizen/verificador-evidencias-recurrencia-sources-11e96012` | `0efb76dedcd89a790faae8f1b244a4a03fe192c9` | `a6c7e6ac306da2f365a1c99445a8c1e860ee5f80` | `2026-11-23T23:11:48-05:00` | 13 | 46 rutas / 38 protegidas. |
| `kaizen/verificador-evidencias-trazabilidad-sources` | `7a029dc7360ba5aa46a73b9128754d4c8d681908` | `b6fdbd08d29320ba43c70a1a8cae6cad4a0b01f0` | `2026-11-23T22:07:20-05:00` | 2 | 6 rutas / 5 protegidas. |
| `origin/pr5-merge` (**solo remoto**) | `f733e3ae8af6d5b04e47e331185ce2bd6bca8715` | `48556059a63a1c1b26f0e7deb85133248f0d0c37` | `2026-11-24T12:27:12Z` | 1 | **No figuraba en `raw-inventory.md`**. Su tree coincide con el de `Debura`. Requiere clasificación en T-01. |

**Conteos agregados (evidencia, no recomendación de fusión):**

- Suma de conteos por rama: `3+2+10+2+1+3+11+14+1+2+1+1+3+1+13+2` = **70**.
- Unión real de commits distintos no alcanzables desde `origin/main` (todos los refs locales y remotos): **43**.
- Por tanto **los conteos por rama NO son disjuntos**: varias ramas comparten ascendencia (p. ej. la serie `equipo-central-*`). El número a integrar no es 70 sino hasta 43 commits distintos; usar 70 como "commits a fusionar" sería fabricar evidencia (K-10).
- 17 refs locales y 15 refs remotos tienen **0 commits únicos** (incluye `main`, `origin/main`, `origin/pr1-head`, `Debura`, `evolutionW`, `kaizen/bridge-env-local`, `kaizen/canal-remoto-wiring`, `kaizen/chat-opencode-interactivo`, `kaizen/consolidar-prs-20261124`, `kaizen/env-precedencia`, `kaizen/equipo-arquitectura-copilot`, `kaizen/exporter-jsonl-robusto`, `kaizen/integracion-rae-api-toolkit`, `kaizen/open-code-integration`, `kaizen/resolver-pr1-20261124`, `kaizen/sync-continuo-agentes`). No aportan contenido nuevo a `main`.
- 3 stashes (`stash@{0}` Debura, `stash@{1}` turno2, `stash@{2}` ciclo) y 17 worktrees (varios `prunable`) contienen trabajo sin clasificar. **No se tocó ninguno.**

---

## 2. Verificación de `.kaizen/org/knowledge/SOURCES.md`

### 2.1 Inventario de `source_ids`

Registro leído: tabla de IDs de evidencia (`SOURCES.md` L9–L65), fecha de corte declarada **2026-11-21** (L3). Conteo programático por columna `Estado`:

| Estado | Cantidad | IDs |
| --- | --- | --- |
| `verified` | **51** | PA-001..PA-008, PA-010, PA-011, PA-013, PA-014, ISO-001, ISO-002, NIST-001, AICPA-001, PCI-001, OWASP-001, INT-001, LOCAL-001..LOCAL-006, TOOL-001, TOOL-002, WAHA-001/002/003/007/009/010/011/012/014, OC-WEB-001, OC-CLI-001, META-003, CIAC-001..CIAC-012 |
| `pending` | **4** | **PA-009** (DGI tasas especiales y SFEP), **PA-012** (Ley 82/2012 y DE 684/2013), **PA-015** (rutas/patrón de PDFs Gaceta), **INT-002** (IFRS 15/9/16 adopción local) |
| `conflict` | **0** | — |
| `stale` | **0** | — |
| **Total** | **55** | — |

REG-EV-01: los 4 IDs `pending` **no pueden sustentar decisión aprobada**. Ninguno aparece citado en el proyecto `consolidar-ramas-main` (el directorio `decisions/` está vacío, ver §3), por lo que hoy no hay decisión aprobada que los use.

TTL: `KT_EVIDENCE_TTL_DAYS=90` (documentado en `docs/kaizen/team/adopcion-kaizen-opencode/verificador-evidencias.md:116` y en expedientes de equipo; **no se leyó ningún archivo `.env`**, S-2). Fecha de corte 2026-11-21 vs evaluación 2026-12-02 → **10 días de antigüedad**: no procede marcar `stale` por TTL.

### 2.2 Deriva de integridad (hallazgo, no corregido)

Comandos ejecutados: `sha256sum .kaizen/org/knowledge/SOURCES.md`, `stat`, `grep` sobre digests y `manifest.jsonl`.

| Fuente del hash | Valor observado |
| --- | --- |
| **Hash real hoy** | `967ce4b2598411cf4b8d42fd325b712d8e2a0c30220d571879095dcdb2e76146` |
| mtime real | `2026-11-25 22:40:22.142166569 -0500` (posterior a la fecha de corte declarada 2026-11-21) |
| Hash registrado en finding 2026-11-22 | `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f` |
| Digest `verificador-evidencias.md:4` | `8b11e0a8b083…` |
| Digest `monitor-gaceta.md:4` | `8b11e0a8b083…` |
| Digest `cumplimiento-panama.md:7` | `1242d7f76ba8…` |
| `manifest.jsonl:5` (cumplimiento-panama) | `1242d7f76ba8…` (`fed_at 2026-11-22T02:43:33Z`) |
| `manifest.jsonl:19,23` (monitor-gaceta, verificador) | `8b11e0a8b083…` (`fed_at 2026-11-22T03:03:56Z`) |

Ningún hash registrado coincide con el vigente. Esto confirma y agrava el hallazgo `conocimiento-trazabilidad-recurrencia-20261122`: la trazabilidad de `SOURCES.md` sigue rota (REG-EV-05/07). Consecuencia: **cualquier decisión que cite `SOURCES.md` a través de digests o manifest queda BLOCK**. No se regeneraron digests ni manifest: son rutas protegidas (L-4), requieren ADR humano.

### 2.3 Aplicabilidad a una fusión técnica (REG-EV-02 / K-10)

**No existe ningún `source_id` en `SOURCES.md` que autorice, exija o evidencie una fusión de ramas a `main`.** Los 55 IDs cubren cumplimiento panameño, estándares, herramientas, WhatsApp/OpenCode y contexto CIAC; ninguno es fuente normativa de un `git merge`. `LOCAL-005` describe comandos locales reproducibles de OpenCode, no una política de integración.

Propuesta: para la decisión técnica de integrar, registrar `source_ids: []` **explícitamente** y apoyar la decisión en **comandos reproducibles + hashes inmutables** (`git rev-parse`, `git rev-parse ^{tree}`, `git rev-list`, `git merge-tree`) y en ADR-0023/ADR-0003 como gobernanza de gates. **No inventar fuentes normativas** para dar apariencia de cumplimiento. Toda decisión que toque rutas protegidas o CI sigue requiriendo firma humana (L-3/L-4).

---

## 3. Resultado real de `scripts/kaizen-team verify consolidar-ramas-main`

Comando ejecutado: `bash scripts/kaizen-team verify consolidar-ramas-main`

```
[kaizen-team] verify: todas las decisiones tienen fuentes verificadas
EXIT CODE: 0
```

**Salida y código son reales; no se oculta nada.** Sin embargo, el resultado es **vacuo**:

- `.kaizen/team/projects/consolidar-ramas-main/decisions/` está **vacío (0 decisiones)**. La afirmación "todas las decisiones tienen fuentes verificadas" es trivialmente cierta por cuantificación vacía. No demuestra que exista una sola decisión válida.
- Esto reproduce exactamente el hallazgo `qa-block-verificacion-vacua`: "`kaizen-team verify` devuelve rc=0 … con **0 decisiones**".
- Efecto secundario: el finding `kaizen-team-verify-mutates-state-updated` documenta que `verify` reescribe `state.json.updated` aunque se describe como solo lectura. Comprobación posterior a la ejecución: `state.json` mtime `2026-12-01 20:32:29.628248400 -0500`, campo `updated: 2026-12-02T01:32:29Z` — **coinciden; no se detectó mutación atribuible a esta ejecución**. El riesgo sigue registrado.
- No se ejecutó `scripts/kaizen check`: no era parte de T-02 y el outbox documenta que muta ramas/worktrees (`tests-run-muta-branch-worktree`) y cuelga (`kaizen-check-sin-rc`, rc=124/143). Por tanto **no hay evidencia de "check en verde"** y no se afirma tal cosa (K-10).

---

## 4. Hallazgos relevantes del outbox `.kaizen/loop/outbox/`

Total de archivos: **64**. Sin secretos ni datos personales. Selección con fingerprint estable, ordenada por relevancia para una fusión a `main`:

| Fingerprint | Tipo | Relevancia para esta decisión |
| --- | --- | --- |
| `qa-block-verificacion-vacua` | failure | Reproducido aquí: verify rc=0 con 0 decisiones; propone gate `n_decisiones >= 1`. |
| `verificador-block-check-no-verificado` | failure | "check en verde" no confirmado (exit 143); detiene `decide → deliver`. |
| `kaizen-team-verify-mutates-state-updated` | bug | `verify` muta `state.json.updated` pese a documentarse como lectura. |
| `conocimiento-trazabilidad-recurrencia-20261122` | bug | Deriva de hash de `SOURCES.md` (confirmada y agravada en §2.2). |
| `conocimiento-trazabilidad-rota` | bug | Digests desactualizados frente al hash vigente. |
| `finding-h3-manifest-evidencia-incorrecta-20261123` | bug | Manifest con 3 entradas desactualizadas, no ausentes; corregir redacción y hashes. |
| `merge-pr2-excepcion-humana-gates` | decision | Precedente: PR #2 se fusionó con CI roja **solo por excepción humana explícita**; no asumir gates verdes. |
| `push-bloqueado-gate-no-hermetico` | failure | Pre-push hook cuelga (rc=124); commit `8e2a5a4` quedó local — explica el head duplicado de §1. |
| `kaizen-check-recursive-agent-spawn` | failure | `kaizen check` no termina: `tests/run.sh` lanza agentes reales en bucle. |
| `kaizen-check-sin-rc` | failure | `scripts/kaizen check` no termina; RC desconocido. |
| `kaizen-check-tests-ledger-tokens` | failure | Fallo en tests de ledger de tokens (1 de 3). |
| `tests-run-muta-branch-worktree` | incident | `tests/run.sh` crea/cambia la rama del worktree durante check/pre-push: razón para no ejecutarlo aquí. |
| `arquitectura-block-adopcion` | failure | BLOCK de arquitectura aún abierto (aislamiento, buzón no atómico, check no hermético). |
| `seguridad-block-adopcion` | security | BLOCK de seguridad aún abierto (evidencia no verificable + 2 hallazgos medios). |
| `repo-tokens-env-tracked` | security | Archivo con patrón de credencial versionado; riesgo al integrar ramas que lo contengan. |
| `opencode-global-env-allow` | security | Config global permite leer `.env` mientras el repo lo deniega (S-2). |
| `session-branch-drift-restart` | incident | Tras reinicio, la sesión aterrizó en rama de otro agente; la rama actual es `kaizen/ciac-knowledge-ingestion`. |
| `kaizen-team-handoff-now` / `kaizen-team-ack-pretty-jsonl` | bug | Handoffs y acuses del orquestador poco fiables; no dar por cerrado un handoff sin evidencia. |
| `waha-gitignore-sesion-medios-inbox` | security | Rutas de sesión/medios/inbox sin excluir de Git. |
| `waha-pairing-qr-shared-in-chat` | security | QR compartido en chat, tratado como comprometido (S-12). |
| `gg-generic-password-docker-compose-ab9fd0e` | security | Contraseña por defecto detectada en PR #1; revisar si alguna rama la reintroduce. |

Nota: la tabla es una selección, no los 64 hallazgos. Ninguno fue silenciado ni corregido por este agente; todos permanecen en el outbox (S-11).

---

## 5. Conclusión — qué se decide con evidencia y qué queda BLOCK

**Observación.** Existen 17 refs con commits únicos frente a `origin/main`, con hashes inmutables ya registrados en §1; pero la fusión a `main` no tiene hoy una decisión válida: `decisions/` está vacío, `verify` es vacuo y las ramas tocan rutas protegidas.

**Evidencia.** `origin/main` = `7b9ce0b…` / tree `e0d2f877…`; 43 commits **distintos** (no 70) no alcanzables desde `origin/main`; `verify` rc=0 con 0 decisiones; `SOURCES.md` 55 IDs (51 `verified`, 4 `pending`, 0 `conflict`, 0 `stale`) con hash vigente `967ce4b2…` distinto de todos los digests/manifest; hallazgos `qa-block-verificacion-vacua`, `verificador-block-check-no-verificado`, `merge-pr2-excepcion-humana-gates`.

**Impacto.** Firmar una fusión apoyándose en el rc=0 de `verify` sería fabricar evidencia (K-10). REG-EV-01 impide usar los 4 IDs `pending`; la deriva de `SOURCES.md` bloquea cualquier decisión que cite digests. Las rutas protegidas (hasta 73 en una sola rama) y el precedente de CI roja exigen humano (L-3/L-4, ADR-0023).

**Propuesta.**

*Se puede registrar como verificado (hecho descriptivo, sin autorizar fusión):*
1. **D-1 Inventario congelado por hash**: 16 ramas locales + `origin/pr5-merge`, 43 commits distintos, línea base `7b9ce0b…`. Base: comandos reproducibles + hashes. `source_ids: []` declarado explícitamente (§2.3).
2. **D-2 Estado de `verify`**: rc=0 real pero **vacuo**; no sirve como gate sin al menos 1 decisión registrada.
3. **D-3 Estado de fuentes**: inventario de 55 IDs y suspensión de digests/manifest por deriva (REG-EV-05/07).
4. **D-4 Duplicados detectados**: dos pares de ramas comparten head (`8e2a5a4…` y `7893c10…`); requieren elegir rama canónica.

*Queda **BLOCK** / `needs-human` (no lo apruebo ni lo ejecuto):*
1. **B-1** Cualquier `git merge` / push a `main`: rutas protegidas L-4 + ADR-0023; el propio KPI del charter exige "firma humana en rutas protegidas".
2. **B-2** Afirmar "`kaizen check` en verde": no ejecutado aquí; hallazgos rc=124/143 y mutación de worktree. Requiere ejecución aislada y hermética.
3. **B-3** Usar el `verify` vacuo como prueba de cumplimiento: añadir gate `n_decisiones >= 1` (ruta protegida, ADR humano).
4. **B-4** Asumir gates de CI en verde: precedente PR #2 = excepción humana documentada por billing.
5. **B-5** Integrar los 3 stashes / worktrees `prunable` sin clasificar (T-06, `dev5-glue`). No se ejecutó `stash drop` ni limpieza.
6. **B-6** Elegir rama canónica en los dos pares duplicados y clasificar `origin/pr5-merge` (ausente del inventario T-01).
7. **B-7** Regenerar digests y 3 entradas de `manifest.jsonl` con ADR humano (REG-EV-05/07).
8. **B-8** Cualquier decisión que cite `PA-009`, `PA-012`, `PA-015` o `INT-002` (REG-EV-01).

**Dictamen de esta verificación: `BLOCK` para la etapa `decide → deliver` de la fusión. No emito `APPROVE` a ninguna integración.** Los hechos de §1–§4 quedan registrados como evidencia verificada por comando reproducible; las decisiones de integración permanecen sin decidir.

**Pregunta concreta para El Presidente / gerente:** ¿autoriza (a) registrar la decisión técnica con `source_ids: []` + hashes de §1 y firma humana por rama protegida, y (b) abrir el ADR para el gate `n_decisiones >= 1` y el `check` hermético, antes de que `architect`/`security`/`qa` retiren sus BLOCK? Plazo referencial del proyecto: 2026-12-09 (según `tasks.json`).

---

*Lecciones aplicadas de `.kaizen/learning/experience/verificador-evidencias.md` (12 lecciones): `qa-block-verificacion-vacua` y `conocimiento-trazabilidad-recurrencia-20261122` se citaron para no repetir el error de tratar un verify vacuo o un digest desactualizado como evidencia vigente. No se promovió ninguna lección a regla (requiere ADR).*
