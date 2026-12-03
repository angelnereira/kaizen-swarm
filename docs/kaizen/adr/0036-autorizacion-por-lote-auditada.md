# ADR-0036 — Autorización por lote, acotada y auditada (fast-path)

- Estado: Aceptado
- Fecha: 2026-11-29
- Responsable: El Presidente (dueño del repositorio)
- Aplica a: ejecución de comandos locales, correcciones en rutas protegidas y push a ramas `kaizen/*`
- Relacionado: ADR-0001 (autonomía 3), ADR-0023 (no push a `main`), ADR-0034 (autorización puntual para corregir gates)

## Contexto

En la entrega de conocimiento CIAC (2026-11-26) el flujo quedó detenido tres veces antes del push:

1. `kaizen-security` detectó una llave con formato de AWS escrita literalmente en dos documentos.
2. `kaizen check` rechazó un descriptor sin `Resumen`, `Plan de prueba` y `Cierre de issues`.
3. El hook de pre-push falló porque `tests/run.sh` esperaba 57 agentes y el cambio añadió uno (58).

Las tres causas eran reales y se corrigieron; el push terminó aceptado con 234/234 pruebas en verde.
Sin embargo, el usuario reportó que pedir autorización **por cada comando** es lento e ineficiente,
especialmente cuando él ya liberó y autorizó al agente de forma explícita.

El problema no es la verificación —que detectó defectos reales— sino la **repetición de la misma
autorización** para un mismo conjunto de operaciones. ADR-0034 ya resolvió un caso puntual con
la misma regla: corregir la causa, nunca saltar el gate.

## Decisión

Se adopta un **fast-path de autorización por lote**: una autorización explícita de El Presidente
puede cubrir un conjunto acotado de comandos durante un periodo limitado, registrada en un
expediente versionado y auditable.

1. El registro contiene: `id`, `autorizado_por`, `alcance` (prefijos de comando), `motivo`,
   `evidencia` (mensaje/sesión de autorización), `emitido`, `expira`, `estado` y `record_sha256`.
2. `contrib/fastpath/kaizen-authorize.sh` implementa `create | check | list | revoke`. `check` solo
   **decide** si un comando está dentro del lote; **no ejecuta nada**.
3. La autorización es **revocable** por El Presidente y **caduca** a los 30 días por defecto.
4. Se mantiene una lista de denegación incondicional: push a `main`, `--no-verify`, desactivar
   hooks o escáneres, `rm -rf`, y lectura de secretos. Ningún registro puede habilitarlos.

### Qué NO autoriza este ADR

- No elimina ni relaja `kaizen check`, `tests/run.sh`, `gitleaks`, `kaizen-security`,
  `kaizen-gov/swarm/team/org check` ni ningún hook.
- No cambia la autonomía de ningún agente: sigue siendo la declarada (`propose`), sin vetos nuevos.
- No permite push directo a `main` (ADR-0023), ni decisiones de cumplimiento, dinero, datos
  personales o seguridad sin humano (L-3/L-4, ADR-0002/0003).
- No autoriza tocar `.kaizen/`, `.github/`, hooks ni `scripts/kaizen*` salvo autorización
  puntual como la de ADR-0034, documentada y con causa raíz.

## Alternativas consideradas

- **Quitar los gates**: rechazado. Los gates detectaron tres defectos reales; desactivarlos
  habría versionado un secreto con forma válida y una CI roja.
- **Pedir permiso comando por comando**: se conserva como modo por defecto; se mantiene como
  fallback cuando no hay lote activo o el comando queda fuera de alcance.
- **Modo "sin restricciones" mientras dure la sesión**: rechazado; no es auditable ni revocable.

## Consecuencias

- Positivas: una sola autorización explícita cubre un bloque de trabajo; cada uso queda trazado
  a un `id` con hash, fecha de caducidad y evidencia de la autorización original.
- Negativas: hay que mantener el expediente y su alcance; un lote demasiado amplio es un riesgo.
  Se compensa con caducidad corta, denylist y `revoke`.

## Verificación

```bash
bash contrib/fastpath/kaizen-authorize.sh list
bash contrib/fastpath/kaizen-authorize.sh check "git push -u origin kaizen/ejemplo"
bash contrib/fastpath/kaizen-authorize.sh check "git push origin main"   # DENY esperado
bash tests/run.sh
scripts/kaizen check
```

## Límites

El fast-path sustituye la **repetición de la autorización**, no la **verificación**. Si un gate
está en rojo, se corrige la causa y se reporta por el outbox S-11; nunca se omiten pruebas
ni se falsea un resultado (L-10/S-10). Revisión del ADR: 2026-12-29.
