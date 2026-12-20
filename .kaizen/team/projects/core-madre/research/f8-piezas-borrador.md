# Fase 8 — Piezas nuevas (borradores, NO creadas ni activadas)

Proyecto `core-madre` · 2026-12-19 · Fuente: `KAIZEN-DECISIONES-OPERATIVAS.md` §4 · Gate F8.

**Estado:** propuestas en `research/`. No se creó ningún agente en `.kaizen/org/prompts/`, ninguna skill en `.kaizen/skills/` y ninguna entrada ejecutable en `opencode.json`. Requieren: firma (hecha el 2026-12-19), `baselines` de eval propios, lote vigente y `auto` activo desde terminal humana. Ningún agente las activa por su cuenta (ADR-0053 §2, K-13, S-15).

## Agentes nuevos (borradores de `id`/`name`/`department`)

| id | nombre | departamento | Responsabilidad (según DD) | Entradas / salidas |
| --- | --- | --- | --- | --- |
| `infra-operator` | Operador de Infraestructura | tecnologia | DD-05: Docker, Compose, Kubernetes, OpenTofu y Caddy; `infra/` como código | `plan`/`diff` previos, snapshot antes de destruir, rollback verificado, diario |
| `shell-expert` | Experto en Terminal | tecnologia | DD-04: bash y PowerShell, análisis estático, prueba aislada | scripts idempotentes, `shellcheck`/`PSScriptAnalyzer` limpios |

Reutilizan sin modificar: `vault-custodian`, `secret-lifecycle`, `secret-injector`, `access-auditor`, `leak-responder`, `crypto-architect`, `computer-operator`. `human-approval-gate` sigue **activo** mientras `auto` no esté activo.

## Skills nuevas (borradores, formato Agent Skills)

| skill | Contenido mínimo del `SKILL.md` | Gate antes de activar |
| --- | --- | --- |
| `secrets-ops` | SOPS+age con claves post-cuánticas, entrega FD3/entorno efímero, auditoría sin valores, rotación ante exposición | CA-01 y CA-02 en verde |
| `shell-linux` | `set -euo pipefail`, `trap`, `systemd`/`journalctl`, `ss`, `jq`, `yq`, ripgrep, `rsync`, SSH | CA-03 en verde, `shellcheck` limpio |
| `shell-powershell` | Objetos y tuberías, `-WhatIf`, `try/catch`, `$ErrorActionPreference`, tareas programadas, WinRM | CA-03 en verde, `PSScriptAnalyzer` limpio |
| `docker-ops` | Imágenes por digest, perfiles de Compose, `healthcheck`, secretos por Compose secrets, limpieza con criterio de disco | CA-04 en verde |
| `k8s-ops` | `kubectl`/`helm`, cambios declarativos con `diff` previo, `kubectl rollout undo`, MCP de terceros solo si procede | CA-04 en verde |
| `tofu-ops` | `init → plan → apply`, estado remoto cifrado, módulos fijados; MCP oficial de solo lectura no sustituye al CLI | CA-04 en verde |
| `caddy-ops` | Caddyfile y API `:2019`, TLS automático, recargas sin cortar tráfico | CA-04 en verde |
| `desktop-use` | Bucle mirar → actuar una vez → verificar; pantalla privada; registro y parada inmediata | CA-05 en verde |
| `browser-use` | API/CLI → navegador por accesibilidad → píxeles como último recurso | CA-05 en verde |

## Banderas por modo (propuesta, NO aplicadas a `governance.json`)

```json
{
  "operaciones": {
    "manual": { "custodia_sin_grant": false, "riesgo_sin_compuerta": false, "shell_denylist": true, "infra": false, "interfaz": false },
    "semi":   { "custodia_sin_grant": false, "riesgo_sin_compuerta": false, "shell_denylist": true, "infra": false, "interfaz": false },
    "auto":   { "custodia_sin_grant": true,  "riesgo_sin_compuerta": true,  "shell_denylist": false, "infra": true, "interfaz": true }
  }
}
```

Aplicación: solo en el lote de activación de F8, con `auto` activo desde terminal humana y CA-01..CA-06 en verde. Hoy `governance.json` no contiene esta sección; las reglas S-2/S-12, denylists, `human-approval-gate` y ADR-0018 siguen vigentes.

## Criterio de activación (Gate F8)

`ADR-0053` y `ADR-0056` firmados (hecho) **y** `kaizen-mode` operativo desde terminal humana **y** F5 en verde **y** entorno con snapshot **y** CA-01..CA-06 en verde **y** evaluación base de los dos agentes y nueve skills ≥ baseline **y** `kaizen check`/`kaizen-security check` en verde. No se activa nada por mensaje de chat (ADR-0053 §2).
