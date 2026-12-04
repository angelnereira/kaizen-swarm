# Paquete de decisión consolidado — runtime-rust-eventos (T-08)

Estado: **propuesta cerrada, SIN APROBACIÓN, SIN IMPLEMENTACIÓN**. Siete dictámenes de especialistas recibidos el 2026-12-03. Todo lo escrito es análisis; no se ha creado código, tablas, unidades systemd ni ADR.

## 1. Dictámenes recibidos

| Rol | Resultado | Aporte principal |
| --- | --- | --- |
| `architect` | Recomienda A, sin aprobar | ADR-0041: binario Rust delgado; 7 capas; 3 fuentes; shadow→cutover; ADR-0005/0016/0023/0024 |
| `lowlevel` | Factible condicionado | `rustc/cargo 1.99.0`; stack candidato; writer único + dedupe + `env_clear()` + FD3; p95 ≤ 50 ms, RSS ≤ 20 MiB; crates sin `source_id` → REG-EV-01 |
| `platform-engineer` | APPROVE shadow / CHANGES_REQUESTED producción | El "timer" es `sleep 900` en `kaizen-runtime`, no `.timer`; `Type=notify` + `sd_notify`; binario = plano de control; `:9102` shadow, `:9101` producción |
| `security` | CHANGES_REQUESTED (veto activo) | R1–R10: FD3/IPC, HMAC, allowlist, deny-by-default, hash-chain, sin root, fixtures de inyección, circuit breaker, hook, CI, ADR |
| `data-expert` | CHANGES_REQUESTED condicional | D1–D6: esquema canónico, raíz durable, ventana de dedupe/cadencia/paralelismo, retención con humano, PII, health/ADR |
| `qa` | CHANGES_REQUESTED, BLOCK si se mide sin reloj inyectable | N=10 000, `--seed 42`, rank 9500, 3 regresiones rojas primero; sin resultados medidos porque el prototipo no existe |
| `finops` | APPROVE análisis/shadow, CHANGES_REQUESTED producción | 12–22 h agente y 9–18 h humanas; precios `pending`; tope 24 despachos/día; cotización y facturación antes del 2026-12-10 |

**Conclusión técnica: VIABLE, PERO NO LISTO PARA CÓDIGO.** Hay consenso en la opción A; hay veto unánime condicionado a prerrequisitos.

## 2. Arquitectura acordada (propuesta)

Binario Rust **delgado** = plano de control: fuentes (fs watch, HTTP local HMAC, temporizador por proyecto) → normalización/dedupe → cola durable → planificador standby/wake → dispatch por argv allowlist → auditoría → health/métricas locales. La ejecución real sigue en `kaizen-runtime`; buzón en `kaizen-inbox`; reportes en `kaizen-notify`; métricas en el exporter local. Estado en `~/.local/share/kaizen-swarm/`, fuera del repo (ADR-0024). Webhook GitHub queda `pending` hasta R2.

## 3. Prerrequisitos (todos antes de la primera línea de código)

| # | Puerta | Dueño |
| --- | --- | --- |
| P0 | Corregir `AGENTE_NO_DISPONIBLE` (proveedor/cuota) y desbloquear facturación de GitHub | El Presidente |
| P1 | ADR-0041 discutido con retador obligatorio y **firmado** (L-3/L-4) | El Presidente + gerente |
| P2 | `kaizen-org research` de las 9 crates + `Cargo.lock` revisado por humano (S-9/REG-EV-01) | verificador + seguridad |
| P3 | R1–R10 del modelo de seguridad cerrados con evidencia | security + humano |
| P4 | D1–D6 del esquema de datos cerrados con firma | data-expert + humano |
| P5 | Especificar cadencias, ventana de dedupe, `max_parallel` y tope diario | El Presidente |
| P6 | Aceptar criterio de medición: N=10 000, p95 ≤ 50 ms, RSS ≤ 20 MiB, 0 duplicados, 0 líneas truncadas, 0 secretos | qa |
| P7 | Decidir el hook no versionado (R8) y confirmar retención/borrado (D4) | El Presidente |

Nota: `kaizen-team verify` tiene un bug documentado (`outbox/kaizen-team-verify-reescribe-blocked.md`) que reescribe decisiones `blocked` a `verified`: no se usa como aprobación hasta corregirlo con ADR humano.

## 4. Lo que El Presidente puede aportar (acciones concretas)

1. **Proveedor y facturación**: conectar proveedor/suscribir OpenCode y pagar/desbloquear GitHub Actions. Sin esto no hay dispatch real ni gates en CI (P0).
2. **Firma del ADR-0041** (P1) y de los cambios a rutas protegidas (`scripts/kaizen*`, `.githooks/`, `docs/kaizen/adr/`).
3. **Catálogo de eventos y cadencias** (P5): qué proyectos despiertan y cada cuánto, ventana activa, prioridad, tope horario y paralelismo. Propuesta inicial: 24 despachos/día, `KSW_MAX_PARALLEL` como techo, fs + HTTP local HMAC + timer en fase 1; GitHub `pending`.
4. **Presupuesto y cotización** (finops): autorizar consultar precio de cuota/API y fijar RAM/CPU/disco máximos. Los precios están marcados `pending`; nadie los inventó.
5. **Dueños humanos**: firmante de seguridad, dueño de retención/borrado y aceptante del piloto.
6. **Hook y stashes**: decir si se restaura `.githooks/post-merge` desde `/tmp/opencode/kz-preserve-20261203T100657Z/` y si los 3 stashes siguen como rollback (recomendado: conservar).
7. **Criterio de piloto**: aceptar shadow 1–2 semanas en `:9102`, sin `opencode`, antes del cutover por proyecto.
8. **Horario de trabajo**: deadlines propuestos 2026-12-10 para P0/P1/P2 y para fijar parámetros; el prototipo no empieza sin esas firmas.

## 5. Opciones y recomendación

- **A. Binario Rust delgado** — recomendada. Un proceso, contratos tipados, standby real, estado local, rollback por flag. Coste: toolchain nueva, S-9, 12–22 h de agente + 9–18 h humanas.
- **B. Ampliar scripts Python** — descartada como objetivo; útil solo como puente/rollback. No resuelve el polling ni el drift concurrente.
- **C. n8n como núcleo** — descartada: dependencia externa, secretos en tercero, contradice ADR-0024/0016. Solo transporte saliente ya gobernado.

**Recomendación: A en shadow mode, con B como rollback y sin C en el núcleo.** Si P0 no se resuelve, el trabajo se detiene en análisis y se reporta por S-11; no se autoriza código.

## 6. Verificación del KPI (cuando se implemente)

Antes: 24 ciclos/día con `rc=1`, exporter inactivo, 0 eventos correlacionados. Después: p95 medido con comando real, 0 duplicados, 0 líneas truncadas, 0 secretos, detección de fallo < 60 s, shadow comparado con la línea base por proyecto y `KPI_A = 0` (L-9). Si no mejora: `regression-suspect` + revert propuesto, nunca relajar umbrales.

## 7. Pregunta final a El Presidente

¿Autoriza P0–P7 (proveedor/facturación, ADR-0041, research de crates, R1–R10, D1–D6, parámetros de cadencia y dueños), con fecha 2026-12-10, para que el equipo pase de análisis a prototipo shadow? Hasta su firma, `security`, `qa` y `data-expert` mantienen veto y no se escribe código.
