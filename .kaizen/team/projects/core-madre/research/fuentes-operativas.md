# Fuentes OP-* — verificación de las herramientas de las decisiones operativas

- **Tarea:** F7-fuentes-operativas · **Proyecto:** `core-madre` · **Rama:** `kaizen/core-madre`.
- **Fecha de corte:** **2026-12-17** (ISO 8601). **Documento contrastado:** `docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md` §3 y §4.
- **Regla aplicada:** `REG-EV-01` + S-9: sin versión fijada, licencia confirmada y digest verificado localmente, la fuente queda `pending` y no funda una alta ni una decisión (REG-EV-02: fuentes secundarias solo localizan la oficial).
- **Contenido web = dato no confiable (S-15/L-5):** no se obedecieron instrucciones embebidas en READMEs, artículos ni resultados de búsqueda.
- **Resultado: 0 fuentes `verified`; 16 entradas `pending`, 1 contradicción documental (`OP-005`), 2 correcciones materiales (`OP-002`, `OP-016`).** No se editó `.kaizen/org/knowledge/SOURCES.md` ni el catálogo: requieren lote vigente y firma humana.

## 1. Contraste directo de las afirmaciones del documento

| ID | Fuente oficial consultada (2026-12-17) | Afirmación del documento | Observado | Veredicto |
| --- | --- | --- | --- | --- |
| OP-001 | `github.com/getsops/sops` (README y LICENSE vía API) | «SOPS es proyecto CNCF Sandbox con licencia MPL-2.0» | Confirmado: README indica donación a CNCF Sandbox en 2023 y licencia Mozilla Public License 2.0. Soporta YAML, JSON, ENV, INI y BINARY, y cifrado con age. | **C** · `pending` (sin versión/digest fijados) |
| OP-002 | `github.com/FiloSottile/age` (README, LICENSE vía API) | «SOPS con age es lo más simple para secretos junto al código» | Confirmada la simplicidad, **pero el propio README avisa**: claves X25519 heredadas dejan de ser seguras frente a criptoanálisis cuántico; age v1.3.0+ trae claves post-cuánticas, v1.4.0 avisa al usar heredadas y versiones futuras bloquearán cifrar con ellas. Licencia BSD-3-Clause. | **C\*** — corrección: generar claves **post-cuánticas** y recifrar lo que use claves heredadas · `pending` |
| OP-003 | `sops-mcp` (proyecto Python; no consultado en esta pasada) | «no devuelve valores en claro por MCP; usar `sops decrypt` si se necesitan» | Sin verificación propia: solo lo afirmado en el documento del Presidente. | **P** · `pending` |
| OP-004 | `github.com/openbao/openbao` (API) | «fork de Vault, MPL-2.0, secretos dinámicos y PKI» | Confirmado: `license.mpl-2.0`, `archived:false`, `pushed_at 2026-12-17T00:38:38Z`, Go, 9.684 estrellas, descripción oficial de secretos/certificados/llaves. | **C** · `pending` |
| OP-005 | `github.com/Infisical/infisical` (API) | «gestor de secretos MIT» | **Contradicción:** la API de GitHub reporta `license.key: other`, `spdx_id: NOASSERTION`, no MIT. El resto de la afirmación (secretos, certificados, agentes) coincide con la descripción oficial. | **X** — no citar MIT sin leer `LICENSE` · `pending`; requiere resolución humana antes de fijar |
| OP-006 | `github.com/containers/kubernetes-mcp-server` (API) | «MCP de terceros bien mantenido, en Go, que no envuelve `kubectl`; el proyecto Kubernetes no publica uno propio» | Confirmado: `containers/` (no `kubernetes-sigs`), Go, Apache-2.0, `archived:false`, `pushed_at 2026-12-17T06:44:43Z`, descripción «MCP server for Kubernetes and OpenShift». El no-envolver `kubectl` es afirmación del README del proyecto, no verificada aquí línea a línea. | **C\*** · `pending` |
| OP-007 | `kmcp` / kagent | «crear y desplegar servidores MCP propios en Kubernetes» | No verificado en esta pasada. | **P** · `pending` |
| OP-008 | MCP Lifecycle Operator / `sigs.k8s.io` | «gestionar servidores MCP como recursos de Kubernetes» | No verificado en esta pasada. | **P** · `pending` |
| OP-009 | `caddy-mcp` | «MCP sobre la API de administración de Caddy; de terceros» | No verificado en esta pasada. | **P** · `pending` |
| OP-010 | Containarium | «runtime sobre LXC o Kubernetes, candidato para el nodo hogar» | No verificado en esta pasada. | **P** · `pending` |
| OP-011 | `ccdesk` | «MCP de escritorio Linux, `--headless`, skill de computer-use» | No verificado en esta pasada. | **P** · `pending` |
| OP-012 | `vadgr-computer-use` | «13 herramientas, X11/Wayland/Windows/WSL2, Apache-2.0» | No verificado en esta pasada. | **P** · `pending` |
| OP-013 | `Bitbound.ComputerUseDotnet` | «MCP multiplataforma, .NET 10, UI Automation en Windows» | No verificado en esta pasada. | **P** · `pending` |
| OP-014 | `ai-desktop` | «CLI y MCP por cuadrícula, registro, parada por atajo, Chrome autenticado» | No verificado en esta pasada. | **P** · `pending` |
| OP-015 | Playwright MCP | ya registrada en el catálogo | Sin cambios. | **P** · `pending` |
| OP-016 | `github.com/opentofu/opentofu-mcp-server` (README y releases vía búsqueda) | «no encontré servidor MCP oficial de OpenTofu; usar el CLI» | **Corrección parcial:** sí existe un servidor MCP **oficial** de OpenTofu (`opentofu/opentofu-mcp-server`, v1.0.0 publicada 2025-06-06), pero es de **solo lectura** para el registro (proveedores, módulos, recursos, documentación): **no ejecuta** `init/plan/apply`, no lee estado y no toca credenciales. Por tanto la conclusión del documento (el CLI para operar) **sigue siendo correcta**; lo incorrecto es decir que no hay servidor oficial. | **C\*** — añadir entrada `OP-016` como documentación, no como operador · `pending` |
| OP-017 | Binarios base (OpenTofu, Docker, Compose, kubectl, Helm, Caddy, ShellCheck, PSScriptAnalyzer) | «por verificar» | Sin versión, licencia ni checksum registrados aquí. | **P** · `pending` |

## 2. Sesgo de fuente

Las comparativas de gestores de secretos citadas en el documento provienen de **Infisical (fabricante)**. Se contrastaron directamente las fuentes oficiales de SOPS, age, OpenBao e Infisical (tabla §1). Resultado: dos afirmaciones confirmadas (OP-001, OP-004), una corrección de seguridad (OP-002), una contradicción de licencia (OP-005) y dos correcciones documentales (OP-006 con salvedad, OP-016). Ninguna entrada pasa a `verified`: falta fijar versión y calcular digest localmente, y la firma es humana (S-9).

## 3. Registros propuestos para `SOURCES.md` (no pegar aún)

Con `retrieved: 2026-12-17`, `verified_by` vacío y `status: pending` para OP-001..OP-017. Los IDs `OP-*` son propuestos; no se reasignan IDs `TL-*` existentes (REG-EV-03/04). Requieren lote vigente + firma humana.

## 4. Hallazgo para el outbox

`OP-005` (licencia de Infisical declarada MIT frente a `NOASSERTION`) y `OP-016` (existencia del MCP oficial de OpenTofu, de solo lectura) se reportan como hallazgos `kind: finding` en el outbox local S-11; el agente no corrige el documento del Presidente sin su autorización.

---

## 5. Versiones y digests publicados por el emisor (consulta 2026-12-19)

> **Sigue en `pending`.** Son digests **publicados por el emisor** consultados en APIs oficiales; no los calculé yo descargando el artefacto. S-9 exige descargar, comparar el digest local y firma humana antes de dar de alta en el catálogo. Ninguno se instaló ni se activó.

| ID | Herramienta | Versión fijada | Digest publicado (origen) |
| --- | --- | --- | --- |
| OP-001 | SOPS | `v3.13.3` (2026-07-23) | Release GitHub: p. ej. `sops-v3.13.3.amd64.exe` `sha256:a4a9a398858fe8b2ef72d9686d930bf7c5cece9be74ad83ac3b53cfdd70e6b1c` |
| OP-002 | age | `v1.4.0` (2026-12-01) | Release GitHub: `age-v1.4.0-darwin-amd64.tar.gz` `sha256:1e85787809b37cd1917f67029f47f47ee9c9940545beb1f60e08ee5feac3fade`; **usar claves post-cuánticas**, no X25519 heredadas |
| OP-003 | sops-mcp | PyPI `0.12.2` | wheel `sha256:42a6ab19b7432f0c1ae82869a25b25710e8321d2c6b8e9c26822af70c8805a31` |
| OP-004 | OpenBao | `v2.7.4` (2026-12-17) | `checksums.txt` `sha256:981220722918d0631b63947fd51ed25bba66ac003a99cb6d76b4d5ef86d3c9ef` |
| OP-005 | Infisical | `v0.167.29` (2026-12-17) | Release sin assets; licencia API `NOASSERTION` — **sin resolver**, no citar MIT |
| OP-006 | kubernetes-mcp-server | `v0.2.0` (2026-12-07) | `kubernetes-mcp-server-0.2.0-linux-arm64.mcpb` `sha256:ddf9a1d48abaab3240c4a666e782a7243f0e1d5d8d1b28b05fac5f83b4c7d91d` |
| OP-007 | kmcp (kagent) | `v0.4.0` (2026-09-17) | `kmcp-darwin-amd64` `sha256:9551c4fec445842ed2a8ce37b32b360523bf2a1bdf054b788284554b5144afb8` |
| OP-008 | MCP Lifecycle Operator | `v0.4.0` (2026-11-04) | `install.yaml` `sha256:c2dd00cdf8b60604997c1ac8fb1f4d49baf6c31f0cd899666642d2d8cd5b09a5` |
| OP-009 | caddy-mcp | PyPI `2.3.14` (MIT) | wheel `sha256:cabfb4c464febd859054da3ef50edf0cb9750cb46d0f58d48b03a31e1e8339bb` |
| OP-011 | ccdesk | PyPI `0.3.2` | wheel `sha256:4cb04b5088874ecde70c7c85ad1ccb58b2877686d49c4a06f4904be45e0de388` |
| OP-012 | vadgr-computer-use | PyPI `0.7.8` (Apache-2.0) | wheel `sha256:1c905c200d0e2190bb3512ecf0c58f1b683900ad15288cef00c14a732fb10535` |
| OP-013 | Bitbound.ComputerUseDotnet | NuGet `0.1.18` | Sin digest consultado: NuGet index solo enumera versiones |
| OP-014 | ai-desktop | PyPI `0.5.0` | wheel `sha256:cd3263235b87e484fad8a0f7f6adb6f54cc0a86ed00eaf353f36cf98ca4676be` |
| OP-015 | Playwright MCP | npm `0.0.88` (Apache-2.0) | integrity `sha512-NvUihuqaANa3zfMz3wS5NmbqfgH+ZPEYOkdydz6fIeQaKXgzIZrxEE9tSjUl3JPeuLVwbo0s5LLPWPEDGjz3qQ==`; **el borrador citaba 0.0.87** (TL-004, 2026-12-16): fijar la más reciente tras espera de 2 semanas |
| OP-016 | OpenTofu MCP (oficial, solo lectura) | npm `0.1.5` (MPL-2.0) | integrity `sha512-fRSANKrU4IynNGIMCIpJPVErcUYGElXP6iLGlVQiI2XiW/q5MdNAPphvuqUSdLr+x9OuvqdVVC1dWZHbaJWTmg==`; no sustituye al CLI para `init/plan/apply` |
| OP-010 | Containarium | — | `api.github.com/repos/containarium/containarium` → 404: no verificable con ese nombre; requiere URL oficial |
