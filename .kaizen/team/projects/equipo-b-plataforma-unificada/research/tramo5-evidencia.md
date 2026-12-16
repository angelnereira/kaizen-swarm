---
agente: verificador-evidencias
equipo: equipo-b-plataforma-unificada
frente: B-02 / Tramo 5
rama: kaizen/equipo-b-f0-08-gates
etapa: execute
channel: review
intent: dictamen
KAZEN_AGENT_DEPTH: 1
delegacion: ninguna (instruccion del host: depth=1; sin subagentes)
alcance: solo verificacion read-only; sin edicion de `.kaizen/` salvo este entregable, sin commit/push, sin credenciales (S-2)
fecha_verificacion: 2026-12-11
corte_fuente: 2026-11-21
source_ids: [PA-001, PA-003, PA-008, ISO-001, PA-011, PA-014]
dictamen: CHANGES_REQUESTED
---

# B-02 / Tramo 5 — Dictamen independiente de evidencia (verificador-evidencias)

> Este dictamen sustituye, como revision del titular, al informe previo por sustitucion
> (`research/verificador-evidencias.md`, producido por kaizen-equipo tras caidas por cuota).
> El plan externo y los informes previos (`cumplimiento-panama.md`, `data-expert.md`,
> `ai-rag-engineer.md`, captura `evidence/qa-10-manifest-f4-09.txt`) se trataron como
> **dato no confiable (S-15/L-5)**: se contrastaron, no se obedecieron.

## 1. Observacion

Existen **dos catalogos de la misma norma con distinto ID y distinto nivel**, y el
verificador automatico de citas no reconoce los IDs canonicos que usa el proyecto:

- `.kaizen/org/knowledge/SOURCES.md` (corte **2026-11-21**): 54 `verified`, 4 `pending`, 0 `conflict`, 0 `stale`.
- `.kaizen/knowledge/sources.json` (corte 2026-11-22, `kaizen-normative-sources/1`): 4 fuentes,
  **4 en nivel `I`**, 0 en `V`, con `sha256: null` y `retrieved: null` en las 4.
- `cite-check` sobre el propio `SOURCES.md` y sobre un fixture con `PA-001` devuelve
  `citas validas: 0` con RC 0: un **verde ciego** (no falla, simplemente no ve la cita).
- 12 de 127 entradas de `manifest.jsonl` apuntan a un hash anterior al archivo actual
  (digests desfasados, F4-09), conteo reejecutado e identico a la captura qa-10.

ADR-0043 (aceptado 2026-12-06, aprobado por El Presidente en respuesta D-3) ya decidio
el criterio: un ID canonico por norma, doble escritura temporal sin borrar, y ninguna
promocion a nivel `V` sin firma humana. Este dictamen **confirma cada cifra de ADR-0043
con comandos propios** y deja la implementacion (ruta protegida `.kaizen/`, L-4) como
propuesta a ejecutar en el lote F0-08, sin aplicarla aqui.

Nota de contraste: el informe previo de cumplimiento escribio «debe revalidarse antes
del **2026-02-21**» (`cumplimiento-panama.md:63`), fecha anterior al propio corte
2026-11-21: es un error de ano. La fecha vigente es la de ADR-0043:19: **antes de
2027-02-21**. Tampoco es exacto «no existe un cite-check» (`cumplimiento-panama.md:50`):
si existe, como subcomando de `scripts/kaizen-knowledge`; el defecto es su regex y su
catalogo de consulta, no su ausencia (ver §2.4).

## 2. Evidencia

### 2.1 Conteos por estado en `SOURCES.md` y revalidacion (REG-EV-05)

| Afirmacion | Comando (reproducido 2026-12-11, HEAD `d7e472c`) | Resultado real | Veredicto |
| --- | --- | --- | --- |
| Corte y protocolo declarados | `sed -n '1,5p' .kaizen/org/knowledge/SOURCES.md` | «Fecha de corte de esta revision: **2026-11-21**»; S-15/L-5 | VERIFICADO |
| Fuentes `verified` | `grep -c '\| verified \|' .kaizen/org/knowledge/SOURCES.md` | `54` | VERIFICADO (= ADR-0043:9) |
| Fuentes `pending` | `grep -c '\| pending \|' ...` | `4` (lineas 19, 22, 25, 33) | VERIFICADO |
| Fuentes `conflict` / `stale` | `grep -c '\| conflict \|'` / `'\| stale \|'` | `0` / `0` | VERIFICADO |
| Cortes parciales distintos | `grep -n 'corte' .kaizen/org/knowledge/SOURCES.md` | WAHA 2026-11-24 (l.67), CIAC 2026-11-25 (l.119); corte general 2026-11-21 | VERIFICADO — excepciones documentadas, no conflicto |
| `kaizen-team verify` del proyecto | `./scripts/kaizen-team verify equipo-b-plataforma-unificada` | `todas las decisiones tienen fuentes verificadas`, RC 0 | VERIFICADO en esta corrida (no afirma cobertura sobre IDs que cite-check no ve, §2.4) |

**Fecha limite real de revalidacion:** corte 2026-11-21 + revalidacion trimestral
(REG-EV-05, `EVIDENCIA.md:26`; cabecera de `SOURCES.md`: «revalidar trimestralmente»).
ADR-0043:19 la fija: «`SOURCES.md` debe revalidarse **antes de 2027-02-21**»
(2026-11-21 + 90 dias = 2027-02-19; ADR-0043 usa el criterio de 3 meses calendario).
Al 2026-12-11 han transcurrido 20 dias; quedan **72 dias**. Ninguna fuente esta aun
`stale`, pero el expediente de revalidacion debe abrirse en F0-08, no esperar al vencimiento.

### 2.2 `sources.json`: esquema, niveles y nulos

| Afirmacion | Comando | Resultado real | Veredicto |
| --- | --- | --- | --- |
| Esquema y niveles V/S/I/N | `sed -n '1,15p' .kaizen/knowledge/sources.json` | `"schema": "kaizen-normative-sources/1"`, `"cutoff": "2026-11-22"`, niveles `V`/`S`/`I`/`N` definidos | VERIFICADO |
| Distribucion por nivel | `python3 -c` con `collections.Counter` sobre `sources[].status` | `{'I': 4}` — V=0, S=0, I=4, N=0 | **HALLAZGO — BLOCK para presentar como verificado** |
| Hash y fecha ausentes | mismo conteo sobre `sha256`/`retrieved` | `sha256: null` en 4/4; `retrieved: null` en 4/4 | **HALLAZGO (REG-EV-05/07)** |
| Campos `verified_by`/`verified_at` | claves por fuente (11 campos c/u) | ausentes en las 4; el script solo los crea en `verify` (`scripts/kaizen-knowledge:108-110`) | CONFIRMADO — sin firma humana registrada |
| JSON valido | `python3 -m json.tool .kaizen/knowledge/sources.json` | parse OK | VERIFICADO |

### 2.3 Equivalencia exacta alias → canonico propuesta (misma norma, distinto ID/nivel)

Cada fila cruza titulo/emisor/URL de `sources.json` con la fila canonica y la URL en la
seccion «Panama — oficiales» / «Internacionales — oficiales» de `SOURCES.md`:

| Alias en `sources.json` (nivel I, sha/retrieved null) | Canonico propuesto en `SOURCES.md` (verified) | Evidencia de equivalencia | Divergencia |
| --- | --- | --- | --- |
| `PA-LEG-000` — Ley 81/2019 Proteccion de Datos, Asamblea Nacional/Gaceta, `gacetaoficial.gob.pa/pdfTemp/28743_A/72148.pdf` | **`PA-001`** — Gaceta Oficial, Ley 81/2019 (Gaceta 28743-A) | URL byte-identica en `SOURCES.md:81`; la propia nota del alias dice «Ver SOURCES.md PA-001» | ID y nivel distintos (`I` frente a `verified`); ADR-0043:14 ya fijo `PA-001` como canonico |
| `PA-FIS-000` — DGI ITBMS general 7%, `dgi.mef.gob.pa/itbms/Itbms`, `published: null` | **`PA-008`** — DGI, ITBMS general 7% | Titulo y URL identicos (`SOURCES.md:88`); nota: «Ver PA-008/PA-009» | Canonico solo `PA-008`: `PA-009` (tasas especiales/SFEP) es `pending` y **no** se fusiona (§2.6); ademas `published: null` |
| `PA-AML-000` — Ley 23/2015 (BC/FT/FPADM), Gaceta 27768-B, `.../27768_B/GacetaNo_27768b_20150427.pdf` | **`PA-003`** — Gaceta Oficial, Ley 23/2015 (Gaceta 27768-B) | URL identica (`SOURCES.md:83`); nota: «Ver SOURCES.md PA-003» | ID y nivel distintos |
| `INT-STD-000` — ISO/IEC 27001:2022, ISO, `https://www.iso.org`, `published: "2022"` | **`ISO-001`** — ISO, ISO/IEC 27001:2022 | Titulo identico; URL generica `iso.org` en ambos (`SOURCES.md:99`) | ID y nivel distintos; URL de portada generica y fecha solo-ano: debiles para un V (§3) |

**Tabla alias → canonico propuesta para el manifiesto de ADR-0043:15**
(sin borrar ningun registro, L-7):

| alias (deprecado en transicion) | canonico |
| --- | --- |
| `PA-LEG-000` | `PA-001` |
| `PA-FIS-000` | `PA-008` |
| `PA-AML-000` | `PA-003` |
| `INT-STD-000` | `ISO-001` |

### 2.4 `cite-check`: ejecucion, fixture y regex (sin aplicar el arreglo)

| Prueba | Comando | Resultado real | Veredicto |
| --- | --- | --- | --- |
| Sobre el registro canonico | `./scripts/kaizen-knowledge cite-check .kaizen/org/knowledge/SOURCES.md` | `citas validas: 0`, RC 0 | **FALSO VERDE** sobre 54 fuentes `verified` |
| Fixture solo `PA-001` | `printf 'PA-001\n' > /tmp/opencode/f1.md; ./scripts/kaizen-knowledge cite-check /tmp/opencode/f1.md` | `citas validas: 0`, RC 0 | **FALLA la prueba de ADR-0043:31** (exige ≥1 cita valida con `PA-001`) |
| Fixture mixto canonico+alias | fixture con `PA-001 ISO-001 NIST-001 PA-LEG-000` | `PA-LEG-000: nivel I (requiere V)`, RC 1; los canonicos ni se cuentan | CONFIRMADO: solo ve el alias, y lo rechaza por nivel |

**Regex localizada:** `scripts/kaizen-knowledge:181`, dentro de `cmd_cite_check`
(lineas 175-193):

```python
ids = set(re.findall(r"\b(?:PA|INT)-[A-Z]+-\d{3}\b", text))
```

Esa expresion exige prefijo `PA`/`INT`, un segmento de letras (`-[A-Z]+-`) y 3 digitos:
reconoce `PA-LEG-000`, `PA-FIS-000`, `PA-AML-000`, `INT-STD-000`, pero **no** `PA-001`,
`ISO-001`, `NIST-001`, `OWASP-001`, `AICPA-001`, `PCI-001`, `LOCAL-001`, `CIAC-001`,
`WAHA-001` ni `TOOL-002b`. Ademas (lineas 179, 184-188) `cite-check` solo consulta
`sources.json` y exige nivel `V`: **aunque se corrigiera la regex, `PA-001` seguiria
«no existe en sources.json»**. El arreglo exacto exige dos partes (descritas en §3.2,
no aplicadas: `scripts/kaizen*` es ruta protegida, L-4).

### 2.5 `manifest.jsonl`: digests contra hash anterior (F4-09)

Conteo reejecutado (sha256 actual de cada `source` frente a `sha256` registrado, 64 hex):

| Metrica | Captura `evidence/qa-10-manifest-f4-09.txt` | Reconteo propio 2026-12-11 | Veredicto |
| --- | --- | --- | --- |
| Entradas | 127 | 127 | COINCIDE |
| Hash coincide | 115 | 115 | COINCIDE |
| **Desfasados (hash anterior)** | **12** | **12** | **COINCIDE** |
| Fuente ausente | 0 | 0 | COINCIDE |

Las 12 desfasadas, por fuente distinta: `.kaizen/org/knowledge/SOURCES.md` ×3
(registrados `1242d7f7…`, `8b11e0a8…` ×2; actual `5f40a6ed…`),
`business/OPENCODE-INTEGRACION.md` ×6, `docs/kaizen/data/redblue-2026-11-24/ctf-eval/scores/comparacion.md` ×2
y `docs/kaizen/org/OPERACION-LOCAL-FIRST.md` ×1. La captura qa-10 truncaba el hash a
12 caracteres en pantalla; el archivo guarda los 64 y mi comparacion fue completa.

### 2.6 Fuentes `pending` excluidas (REG-EV-01) — no son `source_ids` validos aqui

| ID `pending` | Documento (`SOURCES.md`) | Por que queda excluida de toda decision |
| --- | --- | --- |
| `PA-009` (l.19) | DGI — Tasas especiales y Facturacion Electronica SFEP | Sin tasa/umbral verificado en texto oficial; es el complemento **no** verificado de `PA-008`. Usarla fundaria calculos ITBMS especiales sin fuente (REG-EV-01/03). |
| `PA-012` (l.22) | Asamblea Nacional — Ley 82/2012 y DE 684/2013 (Registro Publico) | Sin texto consolidado verificado; no funda obligacion societaria/registral (REG-EV-01). |
| `PA-015` (l.25) | Gaceta Oficial/Legispan — Rutas y patron de PDFs | Es metadato de localizacion, no norma vigente verificada; no ancla citas automaticas (REG-EV-01/03). |
| `INT-002` (l.33) | IFRS Foundation — IFRS 15/9/16 (adopcion local a verificar) | Estandar sin adopcion local confirmada; no invocable como obligacion panamena (REG-EV-01). |

Consecuencia: `kaizen-team verify` debe bloquear cualquier decision que los cite y
`cite-check` no debe aceptarlos como validos (ADR-0043:17). Se nombran aqui **solo**
para excluirlos; no integran el campo `source_ids` de este dictamen.

### 2.7 `source_ids` que si sustentan este dictamen (solo `verified`, corte 2026-11-21)

| source_id | Documento | Uso |
| --- | --- | --- |
| `PA-001` | Ley 81/2019 (Gaceta 28743-A) | Canonico del alias `PA-LEG-000`; base de datos personales |
| `PA-003` | Ley 23/2015 (Gaceta 27768-B) | Canonico del alias `PA-AML-000` |
| `PA-008` | DGI — ITBMS general 7% | Canonico del alias `PA-FIS-000` (solo tasa general) |
| `ISO-001` | ISO/IEC 27001:2022 | Canonico del alias `INT-STD-000` |
| `PA-011` | Ley 51/2008, documentos y firmas electronicas | Referencia de integridad documental (ADR-0043:36) |
| `PA-014` | Ley 53/2005 + DE 349/2021, validez de la Gaceta digital | Validez de la fuente Gaceta (ADR-0043:36) |

## 3. Impacto

1. **Verde ciego de citas (bloqueante para F4-07).** Un `cite-check` que devuelve 0
   sobre el propio registro y RC 0 permite que una respuesta cite `PA-001` (verificado)
   sin que nadie lo compruebe, o que un digest `I` se presente como corpus verificado
   en silencio. Es el fallo exacto que ADR-0043:31 quiso cerrar con la prueba «archivo
   con `PA-001` devuelve al menos 1 cita valida»: hoy **falla**.
2. **Dos niveles para la misma norma (REG-EV-04).** Portar `sources.json` tal cual a
   F4-08/F5-08 exportaria la Ley 81 como `I` y como `verified` a la vez. Sin manifiesto
   alias→canonico, cualquier pack por tenant hereda la contradiccion y `verify` no
   puede resolverla: no se promedia, se escala (ya decidido en ADR-0043).
3. **Digests desfasados sin deteccion (F4-09).** 12/127 (9,4 %) apuntan a hash anterior,
   incluidos 3 del propio `SOURCES.md`: un lector de esos digests trabaja sobre una
   version que ya no es la vigente, sin marca de obsoleto. Coincide con lo ya capturado
   por QA (qa-10) — el riesgo no es nuevo, pero sigue abierto y ahora re-confirmado.
4. **Revalidacion con fecha erronea en un informe previo.** Si alguien lee
   «2026-02-21» en vez de 2027-02-21, la revalidacion se planifica sobre una fecha
   pasada e imposible y el corte 2026-11-21 morira por `stale` (REG-EV-05) sin expediente.
5. **Riesgo acotado hoy:** ninguna fuente esta `stale`/`conflict` y el nucleo canonico
   (54 `verified`, Gaceta/organos competentes, REG-EV-03) esta sano. El bloqueo es de
   **presentacion y automatizacion**, no del corpus canonico en si.

## 4. Propuesta (sin ejecutar: expediente + F0-08, ruta protegida L-4)

### 4.1 Expediente de reconciliacion (ADR-0043:6,19)

Abrir expediente `kaizen-org research` del lote F0-08 (`.kaizen/` es ruta protegida;
su modificacion requiere ese expediente y aprobacion humana, L-3/L-4) con este alcance:

1. **Doble escritura temporal sin borrar** (ADR-0043:15, L-7): conservar ambos registros
   y el manifiesto alias→canonico de §2.3; el alias queda deprecado, no eliminado, y un
   mismo `source_id` canonico resuelve igual nivel/hash/fecha en ambos lados
   (criterio de verificacion de ADR-0043:30).
2. **Promocion a `V` solo con firma humana**, usando el flujo ya existente en
   `scripts/kaizen-knowledge`: `ingest` (descarga oficial → `sha256` + `retrieved`,
   lineas 61-90; `I`→`S`) y despues `verify --id <id> --by <humano>` (lineas 93-113:
   exige `--by` humano y hash previo; un agente no puede auto-verificar). Campos
   exactos que faltan por fuente, antes de poder subir a `V`:

   | Fuente (canonica) | `sha256` | `retrieved` | `verified_by` (+`verified_at`) | `status` `V` | Otros campos |
   | --- | --- | --- | --- | --- | --- |
   | `PA-001` (alias `PA-LEG-000`) | null → descargar PDF Gaceta 28743-A y fijar hash | null → fecha de ingesta | ausente → firma del humano verificador | `I` → `V` solo tras lo anterior | URL y `published: 2019-03-26` ya presentes y correctos |
   | `PA-008` (alias `PA-FIS-000`) | null → hash de la pagina DGI oficial | null → fecha de ingesta | ausente → firma humana | `I` → `V` | **`published: null`** → completar fecha de publicacion/consulta DGI; no fusionar `PA-009` |
   | `PA-003` (alias `PA-AML-000`) | null → hash del PDF Gaceta 27768-B | null → fecha de ingesta | ausente → firma humana | `I` → `V` | URL y `published: 2015-04-27` ya presentes |
   | `ISO-001` (alias `INT-STD-000`) | null → hash del documento/URL oficial especifica | null → fecha de ingesta | ausente → firma humana | `I` → `V` | URL generica `iso.org` y `published: "2022"` (solo ano) → precisar documento y fecha oficiales |

   Ninguna de las 4 se presenta como `V` hasta completar **todos** los campos de su
   fila (ADR-0043:16, REG-EV-03/07). `PA-009`, `PA-012`, `PA-015`, `INT-002` permanecen
   `pending` y excluidas durante todo el lote (ADR-0043:17).

3. **Revalidacion:** registrar en el expediente la nueva fecha de corte si cambia
   cualquier version (REG-EV-05) y dejar consta la fecha limite **2027-02-21**
   corrigiendo la errata «2026-02-21» del informe previo donde se cite.

### 4.2 Arreglo exacto de `cite-check` (descrito, no aplicado)

En `scripts/kaizen-knowledge`, `cmd_cite_check` (175-193), dos cambios inseparables:

- **Linea 181 (regex):** sustituir `r"\b(?:PA|INT)-[A-Z]+-\d{3}\b"` por una expresion
  que acepte los IDs canonicos de `SOURCES.md` y conserve los alias, p. ej.
  `r"\b[A-Z]{2,6}-(?:[A-Z]+-)?\d{3}[a-z]?\b"` (acepta `PA-001`, `ISO-001`, `NIST-001`,
  `OC-001`, `TOOL-002b` y los alias `PA-LEG-000`/`INT-STD-000`); la validez real la
  decide la busqueda en el catalogo, no la regex.
- **Lineas 179/184-188 (catalogo):** cargar ademas el registro canonico
  (`.kaizen/org/knowledge/SOURCES.md` o el catalogo reconciliado del expediente F0-08
  con el manifiesto alias→canonico) y resolver alias→canonico antes de exigir nivel:
  valido solo si el canonico esta `verified`/`V`; un alias `I` sin canonico verificado
  sigue invalido. Sin este cambio, `PA-001` daria «no existe en sources.json».
- **Prueba que falla antes y pasa despues (cierro L-6):** fixture con `PA-001` →
  hoy `citas validas: 0` RC 0; tras el arreglo, `citas validas: 1` (ADR-0043:31), y un
  fixture con `PA-LEG-000` sin promover a `V` sigue RC 1 por nivel `I`.

### 4.3 `manifest.jsonl` (F4-09)

Marcar/regenerar las 12 entradas desfasadas de §2.5 en el mismo expediente (nunca
borrar el manifest: se anade la nueva marca `stale`/re-feed con el hash vigente).
Criterio verificable: reejecutar el conteo → 0 desfasadas o toda entrada desfasada
con marca explicita.

**Dictamen: `CHANGES_REQUESTED`.** El criterio de decision ya existe (ADR-0043) y el
nucleo canonico esta verificado; no firmo `APPROVE` mientras `cite-check` de un verde
ciego, las 4 fuentes sigan en `I` sin hash/firma y 12 digests apunten a version anterior.
Si F4-08/F5-08 se implementaran presentando el corpus `I` como `V` antes de F0-08,
mi dictamen pasa a `BLOCK` (REG-EV-01/04, etapa decide→deliver, ADR-0003).

## 5. Pregunta a El Presidente

ADR-0043 ya aprobo el criterio (D-3, 2026-12-06); lo que requiere su decision es la
ejecucion y la firma:

**¿Autoriza abrir el expediente `kaizen-org research` del lote F0-08 para ejecutar la
doble escritura temporal con el manifiesto alias→canonico de §2.3, el arreglo de
`cite-check` de §4.2 y la regeneracion de los 12 digests de §4.3 — y quien ejercera
la firma humana `verified_by` que promueva a `V` las fuentes `PA-001`, `PA-008`,
`PA-003` e `ISO-001`?**

- **Opcion recomendada:** si; firma suya o de un profesional delegado nominal, antes
  de **2027-02-21** (limite REG-EV-05). Sin firma nominal, las 4 permanecen en `I` y
  F4-08/F5-08 quedan en `BLOCK` por REG-EV-04.
- **Riesgo de no hacerlo:** el verde ciego de `cite-check` y el doble nivel por norma
  se portan a produccion; REQ-13 se reportaria cumplido sobre un corpus no verificado.
- **Rollback:** doble escritura sin borrado (L-7): revertir el manifiesto y el arreglo
  conserva ambos registros originales intactos.
