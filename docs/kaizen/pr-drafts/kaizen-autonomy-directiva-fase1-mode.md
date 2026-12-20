# PR draft: kaizen/autonomy-directiva-fase1-mode

Tarea: ADR-0057 / Fase 1 (directiva KAIZEN-AUTONOMY-DIRECTIVA 2026-12-20, vía B)

## Resumen
Implementa Fase 0-1 y avances iniciales de Fases 2-5 de la directiva `KAIZEN-AUTONOMY-DIRECTIVA.md` (2026-12-20, aprobada por El Presidente como vía B): modelo común de autonomía con selector único `kaizen-mode`, configuración persistente `.kaizen/config/autonomy.json` (default `auto` para instalaciones nuevas), compatibilidad con `KL_AUTONOMY`/`KZ_AUTONOMY_MODE`, ADR-0057, registry/adaptador mínimo OpenCode (Fase 2), `kaizen-gov can` ampliado y mode-aware (Fase 3), evolución inicial de `kaizen-vault` para uso no interactivo/get/inject/env (Fase 4), y ajuste mode-aware en `kaizen-loop` + LOOP.md L-3/L-4 (Fase 5/8 parcial).

## Alcance
- Nuevo: `scripts/kaizen-mode` (status/show/set/capabilities/doctor/audit).
- Nuevo: `.kaizen/config/autonomy.json` (esquema versionado, default `auto`).
- Nuevo: `.kaizen/runtimes/` registry + config + adaptadores OpenCode/Codex (mínimo).
- Nuevo: `docs/kaizen/adr/0057-autonomia-integral-directiva-2026-12-20.md` (decisión vía B).
- Nuevo: `docs/kaizen/org/KAIZEN-AUTONOMY-GAP-FASE0.md` (matriz Fase 0).
- Modificado: `scripts/kaizen-gov` (capacidades ampliadas + modo desde autonomy.json).
- Modificado: `scripts/kaizen-vault` (KZ_VAULT_PASSPHRASE, get/list/inject/env, stdin/env secret value).
- Modificado: `scripts/kaizen-loop` (lee autonomy.json para modo) y `.kaizen/loop/LOOP.md` (L-3/L-4 mode-aware).
- Compatibilidad: sincroniza `KL_AUTONOMY` y `KZ_AUTONOMY_MODE` en `.kaizen/config.env`.

## Fuera de alcance (fases siguientes)
- Reescritura de enforcement de vault/secrets (Fase 4), git/publicación autónoma (Fase 5), autoevolución de rutas protegidas (Fase 6), systemd/cola durable/recovery (Fase 7), migración documental completa (Fase 8). Esos cambios requieren fases separadas con pruebas y rollback.

## Plan de prueba
- `python3 -m py_compile` sobre scripts Python tocados (si aplica).
- `bash -n scripts/kaizen-mode` (sintaxis).
- Ejecución manual: `scripts/kaizen-mode status`, `scripts/kaizen-mode show`, `scripts/kaizen-mode set semi` (sobre copia temporal), `scripts/kaizen-mode capabilities`, `scripts/kaizen-mode doctor`, `scripts/kaizen-mode audit`.
- `scripts/kaizen check` (reportar resultado real; pueden existir fallas preexistentes ajenas).

## Riesgos y rollback
- Riesgo: desalinear modo nuevo con `KL_AUTONOMY` heredado. Mitigación: compatibilidad bidireccional y no cambiar enforcement en esta fase.
- Rollback: `git revert <commit>` del PR; eliminar `.kaizen/config/autonomy.json` restaura comportamiento heredado (KL_AUTONOMY).

## Documentación tocada
- `docs/kaizen/adr/0057-autonomia-integral-directiva-2026-12-20.md`
- `docs/kaizen/org/KAIZEN-AUTONOMY-GAP-FASE0.md`
- `docs/kaizen/pr-drafts/kaizen-autonomy-directiva-fase1-mode.md`

## Cierre de issues
Closes: none
