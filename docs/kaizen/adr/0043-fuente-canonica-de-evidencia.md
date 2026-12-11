# ADR-0043: Un ID canonico por norma y promocion a nivel V solo con firma humana

Estado: aceptado
Fecha: 2026-12-06
Aprobado por: El Presidente (respuesta a las preguntas D-1..D-4 del Equipo B)
Proyecto: `equipo-b-plataforma-unificada`

## Contexto
Existen dos catalogos de fuentes: `.kaizen/org/knowledge/SOURCES.md` (54 `verified`, 4 `pending`, corte 2026-11-21) y `.kaizen/knowledge/sources.json` (4 fuentes, todas nivel `I`, sin `sha256` ni `retrieved`). La Ley 81/2019 aparece como `PA-001` (`verified`) y como `PA-LEG-000` (nivel `I`). `cite-check` no reconoce los IDs canonicos y devuelve `citas válidas: 0` sobre el propio `SOURCES.md`. REG-EV-04 exige no promediar y escalar a humano.

El Presidente decidio el 2026-12-06, en respuesta a D-3: **un ID canonico por norma con doble escritura temporal**.

## Decision
1. Un solo `source_id` canonico por norma. Para Ley 81/2019 el canonico es **`PA-001`**; `PA-LEG-000` queda como alias deprecado durante la transicion, sin borrar nada.
2. Doble escritura temporal: ambos registros se mantienen mientras se reconcilian, con un manifiesto de equivalencias `alias -> canonico`. Ningun dato se elimina (L-7).
3. Ninguna fuente sube a nivel **V** sin `verified_by` humano, URL oficial (Gaceta u organo competente, REG-EV-03), `sha256` y `retrieved`. Las 4 entradas de `sources.json` no se presentan como verificadas hasta entonces.
4. `PA-009`, `PA-012`, `PA-015` e `INT-002` siguen `pending` y **excluidas** de toda decision (REG-EV-01).
5. `cite-check` debe aceptar los IDs canonicos usados en decisiones (`PA-001`, `ISO-001`, `NIST-001`, ...), con prueba que falle antes del cambio.
6. La implementacion toca `.kaizen/`, ruta protegida: requiere expediente `kaizen-org research` y el lote F0-08. `SOURCES.md` debe revalidarse antes de 2027-02-21.

## Alternativas consideradas
- Mantener ambos catalogos sin reconciliar: deja F4-08 y F5-08 bloqueadas y un corpus nivel I presentado como verificado. Descartada.
- Promediar los dos niveles: prohibido por REG-EV-04.

## Consecuencias
- Se desbloquea el diseno de F4-01/F4-07 y se evita portar un corpus no verificado a F4-08/F5-08.
- Las decisiones del Equipo B citan solo fuentes `verified`; la evidencia tecnica sigue apoyandose en comandos reproducibles.

## Como se verificara
- Un mismo `source_id` resuelve el mismo nivel, hash y fecha en ambos registros.
- `cite-check` sobre un archivo con `PA-001` devuelve al menos 1 cita valida.
- Ninguna fuente nivel I se presenta como V; toda fuente V tiene `verified_by` humano.

## Referencias
- `decisions/DEC-004-*`; `research/cumplimiento-panama.md`, `research/data-expert.md`, `research/ai-rag-engineer.md`; outbox `equipo-b-dos-catalogos-de-fuentes-conflicto-ids.md` y `equipo-b-cite-check-no-reconoce-ids-canonicos.md`.
- Fuentes verificadas: `PA-001` (Ley 81/2019, Gaceta 28743-A), `PA-011` (documentos y firmas electronicas), `PA-014` (validez de la Gaceta digital).

