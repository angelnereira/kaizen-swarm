---
id: FIND-B02-VERIFICACION-SUSTITUIDA
producido_por: kaizen-equipo
titular: verificador-evidencias
estado: sustitucion_por_limite_de_cuota
requiere: dictamen independiente del titular cuando se restablezca la cuota
correlation_id: H-1796502580423721
---

# B-02 — Evidencia y cifras (informe por SUSTITUCION)

**No es un dictamen independiente del rol verificador.** El titular cayo dos veces por limite de cuota del proveedor ("Free usage limit reached" y "OpenCode Go 5 hour usage limit reached"). Lo siguiente fue ejecutado por kaizen-equipo con comandos de solo lectura; debe revisarse con el titular. Sin cambios de codigo, commit ni push.

## Observacion
El plan fue escrito sobre un zip y varias de sus cifras no valen en este checkout. La linea base real hoy es 293 pruebas en verde, VERSION 1.3.2 y sin LICENSE. El sistema de evidencia tiene tres verdes que no miden lo que dicen: `cite-check` sobre `SOURCES.md` da 0 citas, `kaizen-team verify` da verde con 0 decisiones y `kaizen-security check` da verde con 0 commits.

## Evidencia — afirmacion | comando | resultado real | veredicto

| Afirmacion | Comando | Resultado | Veredicto |
| --- | --- | --- | --- |
| README 191/191 y plan 253/40 | `bash tests/run.sh 2>&1 | tail -2` | `293 pruebas pasadas, 0 fallidas`; rc=0 | FALSO en este checkout; 293/293 |
| `./scripts/kaizen check` en verde | `./scripts/kaizen check 2>&1 | tail -4` | descriptores, politicas, formato, lint, tests, deuda 0, `todo en verde` | VERIFICADO, con los problemas anotados en el outbox |
| VERSION del plan 1.3.1 | `cat VERSION` | `1.3.2` | DESFASADO |
| Existe LICENSE | `ls LICENSE*` | sin resultado | FALSO: no hay LICENSE (F0-05 abierta) |
| 91 agentes, cifra fija | `ls .opencode/agents | wc -l`; `ls .kaizen/org/prompts/*.md | wc -l`; `grep -c '"id"' .kaizen/org/registry.json`; `grep -n '\b91\b' tests/run.sh` | 82 / 92 / 91; lineas 92 y 148 fijan 91 a mano | VERIFICADO el desacuerdo; F0-04 y F6-01 siguen abiertas |
| ADR unicos | `ls docs/kaizen/adr | grep -oE '^[0-9]{4}' | sort | uniq -d` | 0031 0032 0033 0034 0035 0036; huecos 0011-0015; ultimo 0040 | FALSO; nuevos ADR empiezan en 0041 |
| `KZ_SRC_GLOBS` cubre `crates` | `grep -n KZ_SRC_GLOBS .kaizen/config.env scripts/kaizen` | config `scripts tests`; defecto del script `src lib app pkg crates` | FALSO; `crates/` queda fuera del ratchet |
| `git push*` permitido a agentes | `sed -n '34,39p' opencode.json` | push, merge y rebase con `effect: allow` | VERIFICADO; tres posturas documentales, ver correccion del outbox |
| `cite-check` valida citas | `./scripts/kaizen-knowledge cite-check .kaizen/org/knowledge/SOURCES.md` | `citas válidas: 0` sobre 54 fuentes verificadas | FALSO: verde ciego (REG-EV-01) |
| Corpus portable con nivel V | `grep -c '| verified |' .kaizen/org/knowledge/SOURCES.md`; `grep -o '"status": *"[VSIN]"' .kaizen/knowledge/sources.json | sort | uniq -c` | 54 verificadas y 4 pending frente a 4 fuentes en nivel I | FALSO: dos catalogos en conflicto (REG-EV-04) |
| Misma ley, mismo ID | `grep -n 'PA-LEG-000' .kaizen/knowledge/sources.json` frente a `SOURCES.md` | `PA-LEG-000` nivel I frente a `PA-001` verified para Ley 81/2019 | CONFLICTO: requiere humano, no promediar |

Fuentes: 54 IDs `verified` en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21). Cuatro IDs citados por informes son `pending` y no pueden fundar decisiones: `PA-009`, `PA-012`, `PA-015`, `INT-002`. Los IDs del otro catalogo (`PA-LEG-000`, `PA-FIS-000`, `PA-AML-000`, `INT-STD-000`) no tienen estado `verified` en `SOURCES.md`.

## Impacto
REG-EV-01: no se puede dar por verificada una decision de arquitectura con fuentes normativas; esa parte descansa en comandos reproducibles. La decision sensible del memorial cita solo fuentes verificadas para los dominios de personas, seguridad y cumplimiento.

## Propuesta
Fijar la línea base en CI (F0-04), calcular cifras en vez de escribirlas, corregir `cite-check` (F4-07), unificar los catálogos con un ID canonico (F4-01) y exigir al menos una decision en `verify`. Ninguna de estas acciones se ejecuto aqui.

## Pregunta
¿Confirma El Presidente que la línea base de referencia para el plan es la de este checkout (293 pruebas, VERSION 1.3.2, 92 prompts, 82 agentes, 91 en registro) y no las cifras del zip?
