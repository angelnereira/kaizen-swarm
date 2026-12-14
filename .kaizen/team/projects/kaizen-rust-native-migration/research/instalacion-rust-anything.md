# Instalación de Rust Anything v5.3.1 — evidencia (2026-12-14)

- **Autorización:** El Presidente aprobó el pinning v5.3.1 condicionado a re-verificar digest el día de descarga (DEC-002) y ordenó descargar e instalar.
- **Descarga:** `gh release download v5.3.1` (asset exacto + `SHA256SUMS`) a `~/Downloads/rust-anything-v5.3.1-quarantine/` —fuera del repo—.

| Verificación | Esperado (pinning aprobado) | Resultado real |
| --- | --- | --- |
| Tamaño asset | 11172860 bytes | **11172860** |
| Tamaño `SHA256SUMS` | 778 bytes | **778** |
| sha256 de `SHA256SUMS` | `8e6816fb…3e8` | **8e6816fb729f8eaebccc99696ac4e0d2d2cf2b0f46935e2c5161d8827290c3e8** |
| `sha256sum -c` del asset | OK | **OK** |
| sha256 recomputado del asset | `65ac50b4…b8cc` | `65ac50b4a4b54017cf87c229e91946745cf5f8a5fedd94775e8b6b249ac3b8cc` |
| Contenido del tarball | binario + LICENSE-MIT + README + CHANGELOG | exacto (listado `tar -tzf`) |

## Instalación
- Binario copiado a `~/.local/bin/rust-anything`, sha256 **`b2c3a2f8553ada910ab569b88f5f1fe28a0795fa2eaf7aef5e2bf9660f56c51a`**.
- `rust-anything --version` → `rust-anything 5.3.1`, rc=0. En PATH (doctor lo confirma).

## Gates ejecutados
- **G2 integridad en cuarentena:** verde (tabla superior).
- **G3 doctor:** confirma binario, MCP con 34 herramientas, `bwrap` presente y runtimes base; reporta **missing** las registraciones MCP/skill en Claude Code/Codex/Gemini/OpenCode (no se ejecutó `setup` real) y opcionales ausentes (PowerShell/Swift/wasm-bindgen). No se interpreta como verde total.
- **G4 selftest:** `Selftest passed` — 30 caught, 2 known gaps, **0 NOT CAUGHT**; correct port passed.
- **Ensayo `setup` (sin config real):** con HOME sintético creó únicamente `opencode.json` + `skills/rust-anything/` (14 archivos) apuntando al binario instalado; la config real de OpenCode no fue tocada (doctor sigue reportándola ausente).
- **G5 sandbox (canario sintético):** módulo Python que intenta escribir en `/tmp/ra-canary-escape.txt` y leer un centinela, grabado con `record --sandbox`:
  - Escritura fuera del workspace: **bloqueada** (`wrote_outside=false`, archivo de escape inexistente).
  - Lectura fuera del workspace: **permitida** (`leaked_len=21` = contenido del centinela leído). El sandbox Linux es raíz read-only global, no aislamiento de lectura.
  - Red: no ejercitada en este canario.
  - **G5 queda parcial:** las grabaciones deben seguir siendo solo con datos sintéticos (§4.5); nunca ejecutar `record` sobre originales que lean rutas sensibles de esta máquina. La primera versión del canario fue rechazada por `bridge` (dynamic code) y se reescribió sin import dinámico — mismo aprendizaje de no repetir.

## Estado de fuentes
RA-001..011 permanecen `pending` en `SOURCES.md` hasta que `security` y El Presidente cambien el estado tras esta verificación (REG-EV-01/07). La instalación no registró MCP alguno en clientes reales: el ensayo fue en HOME sintético y el grupo de solo lectura (§2 del pinning) sigue siendo la única allowlist propuesta para registrar, con gate propio por cliente.

## Registro MCP en OpenCode (2026-12-14, tras aprobacion del Presidente)

- Respaldo previo: `~/.config/opencode/opencode.json.rust-anything.bak` (copia manual previa a editar, estilo de la herramienta).
- Servidor registrado en la config global: `mcp.servers.rust-anything` = local, comando absoluto al binario verificado (`~/.local/bin/rust-anything mcp`), `codemode: false`.
- **Allowlist de solo lectura aplicada por permisos:** denegadas explicitamente las 28 herramientas que no son de lectura (`rust_anything_<tool>` con resource `*`); permitidas solo `analyze`, `map`, `log`, `cases`, `obligations`, `obligations_check`. Sin denegacion por defecto inversa: las 6 de lectura no tienen entrada deny.
- Verificacion: `opencode mcp list` en proceso nuevo lo muestra conectado; `rust-anything doctor` marca `ok OpenCode mcp`. La skill de terceros (`skills/rust-anything/SKILL.md`) **no** se instalo: doctor la sigue marcando missing a proposito hasta revision de su contenido como instruccion (S-15).
- La sesion en curso no recarga MCP nuevos: se vera en sesiones siguientes/sesiones nuevas de OpenCode.
