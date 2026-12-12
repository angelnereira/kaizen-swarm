# T1 — Pinning seguro de Rust Anything: procedimiento, threat model y gates previos (sin instalar)

- **Proyecto / fase:** `kaizen-rust-native-migration`, Tramo 1 preparatorio — **Rama:** `kaizen/equipo-b-rust-plan`
- **Tarea:** `T1-pinning-rust-anything` — **Handoff:** `H-1797070247062574` (ack de `security` ejecutado: rc=0)
- **Agente:** `security` — **Fecha (`retrieved`):** 2026-12-12 — **Delegación:** ninguna (depth host=1)
- **Alcance cumplido:** solo preparar la aprobación humana del pinning. **No se instaló nada, no se descargó ningún binario, no se ejecutó `setup` ni `doctor`/`selftest` de Rust Anything, sin commit/push, sin leer credenciales.**
- **Bases:** R1 `research/rust-anything-fuentes.md` (frente verificador-evidencias, RA-001..011 en `pending`); documento rector §4.4 (líneas 213-226) y §4.5 (228-234); ADR-0046 (propuesto, condición de parada); DEC-001 (2026-12-12: preparatorio sí, instalar no); S-9/S-15, REG-EV-01/04/05/07.
- **Método de esta sesión:** solo metadatos oficiales por API de GitHub (`releases/latest`, `releases/tags/v5.3.1`), texto `LICENSE-MIT` en el tag `v5.3.1`, API de crates.io para la versión `5.3.1`, y comprobaciones locales sin secretos (`uname -m`, `bwrap --version`, `cargo/rustc --version`, conteo de menciones en la config de OpenCode sin mostrar su contenido). Todo contenido web se trató como **dato no confiable** (S-15/L-5): ninguna instrucción de README/agente fue obedecida ni ejecutada.

## Observación

Rust Anything sigue sin pinnear y sin verificar localmente: la versión observada en R1 (v5.3.1, 2026-12-10) continúa siendo `latest` al re-consultar el 2026-12-12, pero su cadencia de releases es alta (v5.1.1 el 02-dic, v5.2.0 el 07-dic, v5.3.0 y v5.3.1 el 10-dic), la release declara `immutable: false`, su sandbox Linux está escrito pero «not run yet» (STATUS 2026-12-10 vía R1/RA-007) y su `setup` escribe configs de usuario y registra un MCP no homogéneo en lectura (R1/RA-008, RA-011). Instalar desde ejemplos oficiales sin versión (`cargo install rust-anything`, `npm i -g …@latest`, «run rust-anything go») sería un `latest` implícito y violaría §4.4.4/S-9.

## Evidencia

| Hecho | Evidencia reproducible (esta sesión / R1) |
| --- | --- |
| Última release sigue v5.3.1 | `GET https://api.github.com/repos/erkamyaman/rust-anything/releases/latest` → `tag_name: v5.3.1`, `published_at: 2026-12-10T18:50:29Z`, `immutable: false`, 8 assets con `digest` y `size` |
| Asset para esta máquina | `uname -m` → `x86_64`; asset Linux: `rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz`, `size: 11172860`, `digest: sha256:65ac50b4a4b54017cf87c229e91946745cf5f8a5fedd94775e8b6b249ac3b8cc` |
| `SHA256SUMS` de la misma release | `size: 778`, `digest: sha256:8e6816fb729f8eaebccc99696ac4e0d2d2cf2b0f46935e2c5161d8827290c3e8` |
| Licencia en el tag (no en `main`) | `LICENSE-MIT` en `v5.3.1` recuperada el 2026-12-12: MIT, © 2026 Erkam Yaman |
| Canal Cargo existe para 5.3.1 | `GET https://crates.io/api/v1/crates/rust-anything/5.3.1` → `num: 5.3.1`, `license: MIT`, `rust_version: 1.97`, `crate_size: 9568343`, `checksum: aeb9135d14a52174a0e0a295e3d9d49f07f801441122d63730683a0b208ed560`, `yanked: false` |
| Sandbox Linux: prerrequisito presente, integración NO verificada | `command -v bwrap` → `/usr/bin/bwrap`; `bwrap --version` → `bubblewrap 0.11.1`. Esto prueba que el binario del sistema existe, **no** que `record --sandbox` de RA aísle en esta máquina (R1: tests se saltan sin bwrap funcional; en Linux `--http`/efectos no se combinan) |
| Toolchain local mínima | `cargo 1.99.0`, `rustc 1.99.0` (≥1.97 exigido por RA-010 vía R1), `cc` presente en `/usr/bin/cc`. No se afirma presencia de rustfmt/clippy ni runtimes por lenguaje: se comprueban en el gate G3 |
| Config real aún intacta | `~/.config/opencode/opencode.json` existe (1167 bytes) y el conteo de menciones `rust-anything` en él es 0; `~/.config/opencode/skills/` existe. No se leyó ni imprimió su contenido |
| `setup` escribe fuera del repo | R1/RA-011: OpenCode `~/.config/opencode/opencode.json` + `~/.config/opencode/skills/`; también Claude Code, Codex, Cursor, Gemini CLI; guarda `<archivo>.rust-anything.bak`; `--remove` solo quita sus entradas y deja las copias `.bak` |
| MCP no es read-only homogéneo | R1/RA-008: leen `analyze`, `map`, `log`, `cases`, `obligations*`; ejecutan el original `record`, `diff` (con flags), `fuzz`, `app_record`, `app_replay`; escriben/sobrescriben `bridge`, `enable`/`disable`/`app_wire`/`app_lift`, `go` |

## Impacto

1. **Sin digest pre-registrado y aprobado, cualquier descarga es `latest` disfrazado:** la release es mutable (`immutable: false`) y la documentación oficial se enlaza a `main`, no al tag; `SHA256SUMS` y el asset comparten origen (GitHub del proyecto), así que cotejarlos entre sí solo detecta corrupción/transporte, no sustitución en origen. El ancla de confianza debe ser el hash que el humano aprueba **antes** de descargar (este documento), re-cotejado el día de la descarga.
2. **`setup` es persistencia fuera del repo:** modifica la config que OpenCode (y otros clientes) cargan en sesiones futuras y deja una skill que los agentes tratarán como instrucción. Un error aquí afecta a toda la máquina, no a un worktree, y sobrevive aunque se borre el proyecto.
3. **Superficie MCP = ejecución de código original + sobrescritura:** registrar el MCP sin allowlist por herramienta le daría a cualquier sesión de agente la capacidad de ejecutar el código bajo migración (scripts Shell incluidos) y de escribir archivos, con un sandbox Linux aún no ejercitado por el proyecto.
4. **Falsa seguridad:** bubblewrap instalado y un `gate` verde de RA no equivalen a sandbox verificado ni sustituyen a `scripts/kaizen check` (§4.5). Confundirlos abriría el Tramo 1 sobre una premisa falsa.

## Propuesta

### 1. Procedimiento exacto de pinning — candidata recomendada v5.3.1 (condicionada)

**Recomendación: candidatar v5.3.1, canal binario oficial, solo para esta máquina `x86_64`/Linux; no fijarla aún.** Fundamento: es la última release observada en R1 y re-confirmada `latest` el 2026-12-12, publica `SHA256SUMS` + `digest` por asset, existe también en crates.io con checksum de registro, y su licencia MIT está verificada en el tag. Condición: esta candidatura **caduca como aprobación** si el día de la descarga cualquier valor de la tabla siguiente difiere, si aparece una release nueva cuyas notas no se hayan leído, o si el asset cambia (release mutable). Que exista una versión más nueva no invalida por sí solo un pin a v5.3.1, pero obliga a re-leer notas y a re-afirmar el pin; nunca se «pincha a latest».

**Artefacto primario (único autorizado por el texto de aprobación del §4):**

| Campo | Valor esperado (debe coincidir todo) |
| --- | --- |
| Tag / versión | `v5.3.1` (Cargo: `5.3.1`) |
| Release | `https://github.com/erkamyaman/rust-anything/releases/tag/v5.3.1`, `published_at 2026-12-10T18:50:29Z` |
| Asset | `rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz` |
| URL oficial de descarga | `https://github.com/erkamyaman/rust-anything/releases/download/v5.3.1/rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz` |
| Tamaño esperado | `11172860` bytes |
| SHA-256 esperado (asset) | `65ac50b4a4b54017cf87c229e91946745cf5f8a5fedd94775e8b6b249ac3b8cc` |
| Asset de sumas | `SHA256SUMS` en la misma release: 778 bytes, sha256 `8e6816fb729f8eaebccc99696ac4e0d2d2cf2b0f46935e2c5161d8827290c3e8` |
| Licencia | MIT, `LICENSE-MIT` **en el tag `v5.3.1`** (recomputar su sha256 al descargar y registrarlo en `SOURCES.md`; los puertos/código generado son del usuario según R1/RA-001) |

**Canales, en orden de preferencia:**

1. **Binario oficial (recomendado):** descarga del asset + `SHA256SUMS` de la misma release a un directorio de cuarentena fuera del repo (p. ej. `~/Downloads/rust-anything-v5.3.1-quarantine/`, creado por el humano/operador). Menor privilegio: sin root, sin gestor de paquetes, rollback = borrar el directorio. Otros assets de la release (aarch64/darwin/windows/`.deb`) quedan **fuera** de esta aprobación; el `.deb` se descarta en fase 0 por exigir instalación privilegiada de sistema.
2. **Cargo (alternativa, solo si el binario no verifica o el humano prefiere compilar):** `cargo install rust-anything --version 5.3.1 --locked`. Aquí el ancla no es el digest del binario (variará por build) sino el checksum del `.crate` en crates.io (`aeb9135d…ed560`, arriba), más la revisión S-9 de su árbol de dependencias antes de compilar. Tras instalar, registrar el sha256 del binario resultante y `cargo install --list` como evidencia.
3. **Descartados en esta fase:** npm (`-g …@latest` y supply chain adicional sin digest pre-registrado), Homebrew/Scoop, `.deb`/apt, y cualquier ejemplo copiado de la documentación sin versión.

**Verificación (procedimiento futuro — NO ejecutada en esta fase; ningún binario fue descargado):**

```bash
# Tras aprobación humana. Directorio de cuarentena fuera del repo. Permitido descargar
# SOLO el asset exacto y SHA256SUMS de la misma release.
cd ~/Downloads/rust-anything-v5.3.1-quarantine/
curl --fail --location --proto '=https' --tlsv1.2 \
  -O https://github.com/erkamyaman/rust-anything/releases/download/v5.3.1/rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz \
  -O https://github.com/erkamyaman/rust-anything/releases/download/v5.3.1/SHA256SUMS
stat -c '%n %s' rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz SHA256SUMS   # debe dar 11172860 y 778
sha256sum SHA256SUMS                                                            # debe dar 8e6816fb729f8eaebccc99696ac4e0d2d2cf2b0f46935e2c5161d8827290c3e8
grep 'rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz' SHA256SUMS > expected.txt
sha256sum -c expected.txt                                                       # debe dar: …tar.gz: OK (65ac50b4…)
# Extraer SIN ejecutar nada; el binario no se corre hasta que sha256sum -c sea verde.
```

Cualquier discrepancia de tag, nombre, tamaño, digest de la API, línea de `SHA256SUMS`, hash del propio `SHA256SUMS` o licencia = `conflict` (REG-EV-04): se detiene, no se descarga de otro espejo ni se «promedia», y se escala al humano con la evidencia. Solo con la verificación en verde se registran en `SOURCES.md` (RA-001..011 siguen `pending` hasta entonces): tag exacto, asset, tamaños, sha256 recomputado del asset y de `SHA256SUMS`, sha256 de `LICENSE-MIT` del tag, `retrieved` del día del pinning y `verified_by` (verificador + humano), conforme a REG-EV-07.

### 2. Threat model de `setup` y allowlist MCP mínima

**Qué escribe `setup` (R1/RA-011) y riesgo asociado:**

| Objetivo de escritura | Riesgo | Control exigido |
| --- | --- | --- |
| OpenCode: `~/.config/opencode/opencode.json` (entrada MCP) y `~/.config/opencode/skills/` (skill) | Persistencia entre sesiones; la skill se comportará como instrucción para agentes pese a ser contenido de tercero (S-15) | Diff completo revisado y aprobado **antes** de aplicar en la config real (gate G7); ruta del servidor MCP en valor absoluto al binario verificado, nunca resuelta por `PATH` |
| Clientes detectados: Claude Code, Codex, Cursor, Gemini CLI (y MCP manual por stdio para otros) | `setup` puede tocar clientes no previstos, ampliando la superficie sin revisión por cliente (§4.4.6) | Fase 0: **ningún** cliente más allá de un OpenCode ensayado en HOME sintético; cada cliente real requiere su propio gate y verificación por separado |
| Copias `<archivo>.rust-anything.bak` (quedan tras `--remove`) | Residuos con configuración previa fuera de inventario; si una config contuviera secretos, la copia los perpetúa | Inventario por nombre (sin imprimir valores); custodia fuera del repo con permisos restrictivos; decisión humana de conservación/borrado tras verificar el rollback; prohibido versionarlas |
| Entrada MCP = comando ejecutable | Si el binario pinneado se sustituye en disco, todo cliente lo ejecuta al cargar | Hash del binario registrado; re-verificar antes de cada uso en fase 0; directorio de instalación fuera de rutas escribibles por el código bajo migración |

**Superficie MCP por herramienta (R1/RA-008) y allowlist mínima propuesta — denegar por defecto:**

| Grupo | Herramientas | Fase 0 (clon sintético) |
| --- | --- | --- |
| Solo lectura | `analyze`, `map`, `log`, `cases`, `obligations`, `obligations_check` | **Permitidas**, único grupo registrable en OpenCode |
| Ejecutan el original | `record`, `diff` (con flags), `fuzz`, `app_record`, `app_replay` | **Denegadas por MCP.** Solo CLI manual, supervisado por humano/`security`, en clon sintético y tras el gate de sandbox G5; en Linux, sin `--http`/efectos combinados (limitación declarada en R1) |
| Escriben/sobrescriben | `bridge`, `enable`, `disable`, `app_wire`, `app_lift`, `go` | **Denegadas.** `go` además automatiza in-place y exige `profile`; prohibido presentar Bash como soportado |
| No clasificadas en §4.2 | `explore`, `refresh`, `build`, `shadow`, `result`, `package`, `new`, `spec`, cualquier otra que exponga el binario pinneado | **Denegadas por defecto** hasta clasificarlas contra `--help`/`tools/list` de **v5.3.1** en el ensayo G7 |

Por cliente: **OpenCode** — solo el grupo de lectura, y solo si el cliente/binario permiten restringir por herramienta de forma verificable en el ensayo (si no es posible restringir, el MCP **no se registra** y RA se usa únicamente por CLI supervisado). **Claude Code, Codex, Cursor, Gemini CLI y otros:** sin registro en fase 0; cuando se propongan, misma allowlist de lectura y gate propio por cliente. En ningún cliente, credenciales en prompts, configs, grabaciones ni resultados (§4.4.8).

### 3. Gates previos a cualquier instalación en la config real

Ningún gate se da por superado con la presencia de herramientas: cada uno produce salida real registrada (sin secretos) o permanece abierto.

- **G0 — Aprobación humana del pinning** con el texto del §4 (versión + asset + tamaños + hashes + licencia + canal). Sin G0, veto vigente (abajo).
- **G1 — Re-verificación el día de la descarga:** `releases/latest` y `releases/tags/v5.3.1` sin cambios de digest/tamaño frente a esta tabla, notas de v5.2.0→v5.3.1 leídas, `architect` valida el diseño de integración (§4.4.2). Si hay release nueva: releer y re-afirmar o re-candidatar; nunca seguir por inercia.
- **G2 — Integridad en cuarentena:** procedimiento del §1 en verde (`stat`, hash de `SHA256SUMS`, `sha256sum -c` del asset exacto). Recién entonces puede ejecutarse el binario, y solo para G3/G4.
- **G3 — `rust-anything doctor`:** salida registrada; debe exigir y cumplir cargo ≥1.97 (local: 1.99.0), rustfmt/clippy, `cc` (presente) y únicamente los runtimes de los lenguajes origen que se vayan a tocar, con exit 1 si falta un requerido (RA-010 vía R1). Un `doctor` verde no autoriza por sí solo uso productivo.
- **G4 — `rust-anything selftest`:** debe plantar puertos erróneos TS/JS y Python y exigir que `diff`/`gate` los rechacen (R1/RA-007). Si `selftest` no detecta el error plantado, BLOCK.
- **G5 — Sandbox real en esta máquina (bubblewrap 0.11.1 presente):** en clon sintético, un caso canario que intente (a) salir a red, (b) escribir fuera del workspace y (c) leer un fichero centinela sintético fuera del workspace debe quedar bloqueado con el modo sandbox Linux declarado (`--unshare-net`, raíz read-only, límite de memoria); registrar comando y resultado. La mera presencia de `/usr/bin/bwrap` —único hecho probado hoy— **no** supera este gate. Si el sandbox no se puede ejercer, RA en Linux queda limitado a herramientas de lectura y a ejecución manual supervisada sin efectos, o se detiene.
- **G6 — Prueba en clon con datos sintéticos:** clon desechable, datasets sintéticos/saneados, centinela secreto sintético en un HOME falso que nunca debe aparecer en casos/grabaciones/logs, sin `.env` ni datos personales ni servicios productivos (§4.5); `gate` de RA no sustituye a `scripts/kaizen check`.
- **G7 — Ensayo de `setup` en HOME sintético:** ejecutar `setup` con el HOME/XDG redirigido a un directorio desechable, revisar el diff completo de cada config y la skill generada (hash registrado), inventariar los `.bak` por nombre, y enumerar `tools/list` del MCP de v5.3.1 para confirmar la allowlist del §2. Solo tras este ensayo se pide al humano una **segunda aprobación específica** para tocar la config real de OpenCode, cliente a cliente.
- **Rollback previsto:** borrar el directorio del binario/cuarentena, `rust-anything setup --remove` (sabiendo que deja `.bak`), retirar a mano cualquier entrada residual en configs, e inventariar/disponer los `.bak` según decisión humana. Sin cambios en el repo que revertir en fase 0.

### 4. Dictamen

**Dictamen: BLOCK vigente sobre instalar o ejecutar Rust Anything sin pinning — y, aun con pinning, BLOCK sobre `setup` en config real, registro MCP más allá de la allowlist de lectura y cualquier uso fuera del clon sintético hasta superar G3–G7.** Esta tarea entrega únicamente la preparación de la aprobación; no aprueba nada por sí misma (autoridad de `security`: bloquear con evidencia, escalar al humano).

**Texto listo para pegar en la aprobación humana (no cubre `setup` real ni instalación de sistema):**

> Apruebo el pinning de Rust Anything **v5.3.1**, exclusivamente el asset oficial `rust-anything-v5.3.1-x86_64-unknown-linux-gnu.tar.gz` (11172860 bytes, sha256 `65ac50b4a4b54017cf87c229e91946745cf5f8a5fedd94775e8b6b249ac3b8cc`) y su `SHA256SUMS` (778 bytes, sha256 `8e6816fb729f8eaebccc99696ac4e0d2d2cf2b0f46935e2c5161d8827290c3e8`) de la release oficial `https://github.com/erkamyaman/rust-anything/releases/tag/v5.3.1` (licencia MIT en el tag), para descarga a un directorio de cuarentena fuera del repo y verificación con `sha256sum -c` antes de ejecutar cualquier binario. Si cualquier valor difiere el día de la descarga, esta aprobación queda sin efecto y debe re-aprobarse. Quedan expresamente fuera: npm/Homebrew/Scoop/paquetes de sistema, el canal Cargo salvo nueva aprobación expresa, `rust-anything setup` sobre la configuración real de OpenCode o de cualquier otro cliente, el registro MCP más allá de las herramientas de solo lectura (`analyze`, `map`, `log`, `cases`, `obligations`, `obligations_check`), y todo uso sobre el repositorio real, con secretos o fuera del clon sintético. — El Presidente, [fecha].

**Queda BLOCK hasta la aprobación y los gates indicados:** (1) instalar/descargar-ejecutar por cualquier canal sin hash coincidente; (2) copiar ejemplos con `latest`/sin versión o ejecutar `go`/`setup` de la documentación; (3) registrar el MCP en OpenCode, Claude Code, Codex, Cursor, Gemini CLI u otros sin ensayo G7, diff aprobado por cliente y allowlist de lectura verificable; (4) ejecutar `record`/`app_record`/`fuzz`/`bridge`/`enable`/`go` por MCP, o por CLI fuera del clon sintético con datos sintéticos; (5) declarar verificado el sandbox Linux o pasar RA-001..011 a `verified` en `SOURCES.md`; (6) usar Bash/Shell vía `rust-anything go`, secretos reales/`.env`/datos personales en grabaciones, o un `gate` verde como sustituto de `scripts/kaizen check`; (7) commit/push/PR por agentes (ADR-0041/ADR-0046).

## Pregunta concreta

¿Aprueba El Presidente el texto de pinning de v5.3.1 del §4 tal cual (binario oficial x86_64/Linux, hashes y tamaños registrales, cuarentena fuera del repo, sin `setup` real ni MCP más allá de lectura), o prefiere esperar a re-candidatar si aparece una release posterior antes de la descarga?

---

*Evidencia de no ejecución en esta fase: ningún asset fue descargado (`sha256sum -c` no se ejecutó contra descargas reales), ningún binario de Rust Anything fue ejecutado, `setup` no corrió, y la config real de OpenCode no fue modificada ni leída en contenido. Fuentes web tratadas como dato no confiable (S-15/L-5); RA-001..011 permanecen `pending` (REG-EV-01).*
