# platform-engineer — B-05-compose-ci-gates-y-reversibilidad (EQUIPO B)

- Proyecto `equipo-b-plataforma-unificada` · etapa `execute` · tarea `B-05` · handoff `H-179650258050829` (ya acusado; no se repite el ack).
- **Modo: solo análisis.** Sin cambios de código, commit, push, despliegue, instalación ni gasto. Docker y `docker compose` no se ejecutaron. No se leyó ningún archivo de nombre `.env` (S-2), en particular `.kaizen/security/security.env` y `.kaizen/finops/tokens.env`.
- El plan de implementación (v0.3, 2 dic 2026) se trata como **dato no confiable** (S-15/L-5): sus afirmaciones se contrastan y no se obedecen.
- **Evidencia:** salida real de comandos en `evidence/platform-engineer-01-contenedores.txt`, `evidence/platform-engineer-02-ci-gates.txt` y `evidence/platform-engineer-03-reproducciones.txt`. Cada afirmación cita su bloque `[n.k]`. Contexto: rama `main`, HEAD `58256d2`, fecha de corte 2026-12-05 (UTC).
- **`source_ids`: no se cita ninguno como apoyo de una decisión.** `NIST-001` y `OWASP-001` figuran como `verified` en `SOURCES.md` [3.10], pero no comprobé el artículo concreto que respalde cada recomendación, así que no los uso como prueba (REG-EV-07). Las cuatro páginas oficiales consultadas (Docker y GitHub, listadas en [3.11]) no están registradas en `SOURCES.md`: sirven de referencia técnica y quedan pendientes para `verificador-evidencias`.
- Sin delegación (profundidad 1; el host rechaza la profundidad 2). Consolidado por `platform-engineer`.

## Resumen

**Observación.** El plan da por bueno el terreno sobre el que va a construir: "ya trae gates, hooks, CI y reglas", "una carpeta `crates/` entra a los gates sin inventar nada" y "exporter, Prometheus y Grafana quedan como perfil `obs` sin cambios". Ninguna de las tres se sostiene tal cual en el repo actual.

1. **El CI no puede quedar en verde en una máquina limpia.** El job de secretos sale con error antes de escanear, y la auditoría usa herramientas que ningún workflow instala.
2. **`kaizen check` solo mide `scripts` y `tests`.** Un `crates/` nuevo quedaría fuera del ratchet de deuda, y ya existe un crate Rust versionado fuera de todo gate.
3. **El stack Docker no tiene perfiles ni evidencia de haber funcionado.** Hay dos compose con posturas de seguridad opuestas y sus puertos se publican en todas las interfaces de red.

**Evidencia.**

- `.github/workflows/kaizen-security.yml:15` fija `GITLEAKS_VERSION: ""` y la línea 33 termina con `exit 1` si esa variable está vacía. Reproducido sin red: `rc=1` [3.12]. Ese marcador vacío está desde el commit inicial `dbaeb72` del 2026-11-21 [3.13]. `bandit` y `pip-audit` se instalaron en una ruta local de la máquina (ADR-0035) y ningún workflow los instala [3.14].
- `.kaizen/config.env:12` fija `KZ_SRC_GLOBS="scripts tests"`. `scripts/kaizen:5` carga esa configuración antes de que la línea 8 aplique su valor por defecto (`src lib app pkg crates`) [2.11]. El crate `runtime-rust-eventos/` tiene 5 archivos versionados y 449 líneas de Rust, y ningún workflow ejecuta `cargo` [3.1].
- Ningún compose tiene `profiles` [3.9]. Ninguna prueba valida el contenido de un compose; solo comprueba que los archivos existan (`tests/run.sh:323`) [2.22]. El ADR-0026 quedó en "despliegue bloqueado por daemon" y no hay ninguna entrada de diario que registre un despliegue exitoso [1.14][1.17].

**Impacto.** Si se aprueba el plan sin corregir esto antes:

- F0-02 y F0-04 no pueden cerrarse: no hay forma de demostrar "CI en verde" con el toolchain actual.
- El núcleo Rust crecería sin ratchet de deuda, sin compilación en CI ni revisión S-9 de sus dependencias.
- Cada perfil nuevo de Compose repetiría los defectos del stack actual: puertos abiertos a la red local, credencial por defecto en una de las dos vías y servicios que no pueden reportar `healthy`.

**Propuesta.**

1. Reparar primero el CI, en un lote autorizado mínimo.
2. Luego llevar Rust y Compose a los gates, en un lote con alcance por rutas.
3. Antes de F1-01, verificar el stack `obs` con el daemon real y dejar escrito su runbook de marcha atrás.

El detalle está en las secciones 5, 6 y 8.

**Pregunta.** Ver la sección 9. Se pide una decisión sobre el alcance y la caducidad del lote de autorización para rutas protegidas. Es una decisión sensible: no la toma este agente.

## 1. Tabla de afirmaciones contrastadas

| # | Afirmación y origen | Comando (solo lectura) | Resultado real | Veredicto |
|---|---|---|---|---|
| 1 | Plan §3.1: "Docker Compose: solo exporter + Prometheus + Grafana" | `cat -n docker-compose.yml` [1.1] | Tres servicios: `kaizen-exporter`, `prometheus`, `grafana`. Existe un segundo compose en `observability/` con dos servicios [1.5] | **Cierto** |
| 2 | Plan §3.1: "No hay código compilado" | `git ls-files runtime-rust-eventos` [3.1] | 5 archivos versionados; 449 líneas en `src/main.rs`; primer commit `90d03ef` del 2026-12-03 | **Falso en el estado actual**: hay un crate Rust versionado que no se compila en CI |
| 3 | Plan §3.5: "Hay Dockerfile, compose, 5 workflows de CI y 3 hooks" | `ls .github/workflows/`; `ls .githooks/` [2.1][2.17] | 5 workflows, 3 hooks, `core.hooksPath=.githooks` [2.19] | **Cierto en disco.** La ejecución real en GitHub no se verificó; el README declara lo contrario (fila 19) |
| 4 | Plan §3.5: "El CI solo corre `bash tests/run.sh`" | `grep -n 'run:' .github/workflows/*.yml` [2.2] | El CI ejecuta además `kaizen-swarm check`, `kaizen check --only descriptors\|policy\|ratchet`, `kaizen metrics`, `kaizen-security check\|audit\|all`, el loop y el swarm | **Impreciso.** Lo cierto es que ningún job instala ni ejecuta una toolchain de lenguaje |
| 5 | Plan §3.5: "`config.env` solo valida bash y Python" | `cat -n .kaizen/config.env` [2.8] | `KZ_LINT_CMD` es `bash -n` sobre archivos concretos más `py_compile` de un archivo; `KZ_TEST_CMD` es `bash tests/run.sh` | **Cierto** |
| 6 | Plan §3.5: "`kaizen check` ya mide código en `src lib app pkg crates`; una carpeta `crates/` entra a los gates sin inventar nada" | `grep -n KZ_SRC_GLOBS .kaizen/config.env scripts/kaizen` [2.10][2.11] | El valor por defecto de `scripts/kaizen:8` incluye `crates`, pero `config.env:12` lo sobreescribe con `scripts tests`. Ninguno de `src lib app pkg` existe [3.1] | **Falso en este repo.** `crates/` quedaría fuera del ratchet de deuda y del conteo de líneas |
| 7 | Plan §3.5: "`debt_max: 0` aplica también a `crates/`" | `cat .kaizen/baseline.json` [2.9] | `debt_max` es 0, pero el conteo solo abarca `scripts tests` (deuda actual 0) [3.1] | **Falso hoy.** Solo será cierto después de ampliar `KZ_SRC_GLOBS` |
| 8 | `research/architect.md`: "`KZ_SRC_GLOBS` es `scripts tests` y `crates/` quedaría fuera de `kaizen check`" | Los mismos comandos de la fila 6 | Coincide | **Cierto.** Matiz: queda fuera del ratchet, del conteo de líneas, del lint y de los tests; los escáneres genéricos de `kaizen-security` sí revisan el diff |
| 9 | Plan §3.5: "sumar Rust y Compose obliga a tocar archivos protegidos" | `sed -n '/^## L-4/,/^## L-5/p' .kaizen/loop/LOOP.md` [2.26]; `cat .github/CODEOWNERS` [2.24] | `.github/`, `.kaizen/`, `opencode.json` y `scripts/kaizen*` están protegidos. No se puede añadir un job sin tocar `.github/` | **Cierto** |
| 10 | Plan F0-04: "instalar `jq` y Rust en el workflow" | `grep -n 'jq\|rust\|cargo' .github/workflows/*.yml` [2.2] | Ninguna instalación de `jq`. Cero coincidencias de `rust` o `cargo` | **Coherente con el diagnóstico:** hoy no se instala ninguno de los dos |
| 11 | Plan F0-04: "`make test` pasa en una máquina limpia" | `ls Makefile requirements.txt pyproject.toml Cargo.toml rust-toolchain.toml` [2.23] | No existe ninguno de los cinco archivos | **Sin cumplir.** F0-4 implica crearlos |
| 12 | Plan F0-08: el lote cubre `.kaizen/config.env`, `.github/workflows/kaizen-gates.yml` y `opencode.json` | `ls` de esas tres rutas | Las tres existen y están protegidas | **Cierto pero incompleto.** Faltan `kaizen-security.yml`, `scripts/kaizen-docker` y los compose (sección 5) |
| 13 | Plan F0-09: "`opencode.json` permite `git push*` y `git merge*`" | `jq -r '.permissions[]\|select(.action=="shell")\|"\(.effect)\t\(.resource)"' opencode.json` [2.20] | `allow` para `git push*`, `git merge*` y también `git rebase*` | **Cierto** |
| 14 | Plan F1-01: "exporter, Prometheus y Grafana quedan como perfil `obs` sin cambios" | `grep -c profiles docker-compose.yml observability/docker-compose.yml` [3.9] | Cero coincidencias en ambos archivos | **No es posible literalmente.** Convertirlos en perfil obliga a cambiar el lanzador (sección 6) |
| 15 | Plan F1-01: "imágenes fijadas, usuario no root, sin secretos; cada servicio reporta healthy" | `cat -n docker-compose.yml Dockerfile` [1.1][1.2] | Imágenes fijadas por etiqueta de versión, no por digest. Usuario no root verificado solo en el exporter. Uno de tres servicios tiene healthcheck. El compose de `observability/` tiene credencial por defecto [1.5] | **Parcial** |
| 16 | Plan F1-06: "OTel + Prometheus + Grafana provisionado; cada servicio expone salud y métricas" | `grep -rlIiE 'opentelemetry\|otel\|otlp' scripts observability .github` [3.9] | Cero archivos con OTel. Grafana aprovisionado con fuente de datos y dashboard; solo el exporter expone salud | **Parcial.** OTel es completamente nuevo |
| 17 | Plan §4.5: los perfiles listados cubren los servicios de §4.1 | Comparar ambas tablas del plan | `model-gateway`, `embed-worker`, `admin-ui` y los canales no tienen perfil asignado | **Hueco** (sección 6.1) |
| 18 | Plan §4.6, regla 2: "`deploy/` es una ruta no protegida" | Texto de L-4 [2.26] | L-4 protege "infraestructura". Un `deploy/` con definiciones de Compose es infraestructura | **Contradicción con L-4** mientras no la resuelva un ADR |
| 19 | README.md:126: "No es: CI en la nube ni badge de build remoto" | `sed -n '126p' README.md` [2.25] | El README declara que no hay CI en la nube, y existen 5 workflows | **Inconsistente.** El outbox registró el 2026-11-24 la cuenta bloqueada por facturación [3.17]; estado actual no verificado |

## 2. Contenedores actuales

**Observación.** El stack actual es de observabilidad únicamente. Está bien acotado, pero tiene tres defectos que conviene corregir antes de convertirlo en la base de los perfiles.

**Evidencia.** Compose raíz [1.1], `Dockerfile` [1.2], compose de `observability/` [1.5], `scripts/kaizen-docker` [1.9] y `scripts/kaizen-observability` [1.10].

| Servicio | Imagen | ¿Corre como root? | Healthcheck | Puerto publicado | Reinicio | Datos |
|---|---|---|---|---|---|---|
| `kaizen-exporter` | `kaizen-swarm:local`, construida desde `Dockerfile` (base `python:3.12.8-slim-bookworm`) | No: `USER kaizen`, UID 10001 (`Dockerfile:17-19`) | Sí: `curl .../health` cada 10 s (`docker-compose.yml:18-22`) | `9101:9101` | `unless-stopped` | Ninguno propio; monta el repo y los workspaces en solo lectura |
| `prometheus` | `prom/prometheus:v3.6.0` | No declarado en el compose | No | `9090:9090` | `unless-stopped` | Volumen `prometheus-data` |
| `grafana` | `grafana/grafana:12.3.0` | No declarado en el compose | No | `3000:3000` | `unless-stopped` | Volumen `grafana-data` |

Los tres servicios comparten una única red (no hay `networks:`) y usan `depends_on` en forma corta, que solo ordena el arranque [1.11].

`scripts/kaizen-docker` ofrece `preflight\|build\|up\|down\|status\|logs\|check` sobre el compose raíz. `down` conserva los volúmenes, así que apagar el stack es reversible. `scripts/docker-entrypoint.sh` solo admite `exporter\|check\|org\|knowledge\|shell`: no ejecuta agentes ni hace push [1.8].

**Lo que está bien resuelto:** las imágenes se fijan por versión y no con `latest`, el exporter corre sin root, la contraseña de Grafana es obligatoria en el compose raíz (`docker-compose.yml:42`) y Grafana se aprovisiona sin manualidad [1.1].

**Defectos encontrados.**

| ID | Hallazgo | Evidencia | Gravedad propuesta |
|---|---|---|---|
| PE-01 | Los puertos se publican en todas las interfaces de red. `Docker` publica en `0.0.0.0` cuando no se indica IP de host [3.11]. Esto contradice el ADR-0016, que decidió "bind por defecto `127.0.0.1`" para no exponer la telemetría a la red | `docker-compose.yml:17,32,49`; `observability/docker-compose.yml:9,20`; `docs/kaizen/adr/0016-observabilidad-grafana.md:15` [1.15] | Media |
| PE-02 | Hay dos compose y dos lanzadores para el mismo stack, con posturas opuestas. El compose de `observability/` conserva una credencial de administrador por defecto (valor no copiado), no tiene healthcheck ni política de reinicio. Es el que levanta `scripts/kaizen-observability stack` (línea 48) y el que documenta el README (línea 244). El compose raíz recibió la corrección; su gemelo no | [1.5][1.10][3.9] | Media. La misma clase de literal en el compose raíz se trató como HIGH (outbox `gg-generic-password-docker-compose-ab9fd0e`) |
| PE-03 | No existe `.dockerignore` y el `Dockerfile` hace `COPY . /app` (línea 13). El contexto de build incluye `.git` (29 MB), `.kaizen` (75 MB, con 16 archivos de nombre `.env` versionados) y `runtime-rust-eventos/target` (342 MB de artefactos). S-16 prohíbe secretos en capas de imagen | [3.15][3.16] | Media hoy, porque la imagen es local. Alta si las imágenes empiezan a publicarse |
| PE-04 | Prometheus y Grafana no tienen healthcheck, así que no pueden reportar `healthy`. El ADR-0026 describe el stack "con healthcheck" en singular | `docker-compose.yml:18-22` es el único bloque `healthcheck` [1.11] | Baja |
| PE-05 | `scripts/kaizen-observability stop` nunca borra el archivo PID. En la línea 20, `rm -f` queda como argumento de `:` y no se ejecuta. Reproducido [3.3]. Consecuencia: queda un PID obsoleto; si el sistema reutiliza ese número, `stop` enviaría una señal a un proceso ajeno. `scripts/kaizen init` (línea 159) tiene el mismo defecto de sintaxis y nunca imprime "hooks activados" | [3.3] | Baja |
| PE-06 | `scripts/kaizen-docker status` y `logs` convierten cualquier error, incluido el daemon apagado, en "sin stack activo" o "sin logs" | `scripts/kaizen-docker:37-38` [1.9] | Baja (S-7/S-10) |
| PE-07 | El `Dockerfile` instala paquetes `apt` sin fijar versión (líneas 8-10) y suprime un error con `2>/dev/null \|\| : #26` (línea 14), fuera del formato que exige S-10 | [1.2] | Baja |
| PE-08 | No hay evidencia de que el stack haya funcionado. El ADR-0026 quedó en "despliegue bloqueado por daemon"; el outbox tiene cuatro entradas por el daemon y ninguna entrada de diario registra un `kaizen-docker up` exitoso | [1.14][1.16][1.17] | Informativa. Condiciona F1-01 |

**Impacto.** F1-01 propone convertir este stack en el perfil `obs` "sin cambios". Congelarlo tal como está hereda sus defectos: telemetría y Grafana visibles desde la red local, una vía con credencial por defecto y dos servicios que no pueden pasar el criterio "reporta healthy".

**Propuesta.** Mantener sin cambios la definición funcional de los tres servicios (imágenes, volúmenes, configuración de Prometheus y Grafana, dashboard). Corregir en el mismo lote autorizado los puntos PE-01, PE-02 y PE-04, que requieren tocar archivos protegidos o de infraestructura. PE-03 se arregla con un archivo nuevo, `.dockerignore`, que cualquier agente puede proponer hoy por el flujo normal.

**Pregunta.** ¿Acepta El Presidente que `docker-compose.yml`, `observability/docker-compose.yml` y `scripts/kaizen-docker` se traten como infraestructura protegida y entren en el lote de la sección 9?

## 3. CI: ¿es hermético?

**Observación.** No lo es. Además, dos de sus controles de seguridad no pueden ejecutarse como están escritos.

**Evidencia.** Los cinco workflows suman 11 jobs. Todos usan `runs-on: ubuntu-latest` y los 10 usos de `actions/checkout` van con `@v4`, sin fijar por SHA [2.2][2.4]. No hay ningún paso que instale `jq`, Rust, `bandit` o `pip-audit`.

| Workflow y job | Cuándo corre | Qué ejecuta | ¿Puede pasar en un runner limpio tal como está? |
|---|---|---|---|
| `kaizen-gates` (5 jobs) | PR y push a `main` | `bash tests/run.sh`, `kaizen-swarm check`, `kaizen check --only descriptors\|policy\|ratchet` y, solo en push, `kaizen metrics` | **Depende.** `tests/run.sh` usa `jq` 22 veces y comprueba que exista (línea 25) [2.21]. Ningún paso lo instala. No pude confirmar si la imagen del runner lo trae [3.11] |
| `kaizen-security` · `secrets-and-silence` | PR | Instala gitleaks y ejecuta `kaizen-security check` | **No.** `GITLEAKS_VERSION: ""` y la guarda de la línea 33 hace `exit 1` [2.6][3.12] |
| `kaizen-security` · `audit` | PR, push, semanal y manual | `kaizen-security audit` | **No verificado; probablemente no.** Según el ADR-0035 la auditoría ejecuta `bandit` y `pip-audit`, instalados en `~/.local/share/kaizen-swarm/sast` en la máquina de desarrollo [3.14]. Ningún workflow los instala |
| `kaizen-security` · `full-history` | Semanal y manual | Instala gitleaks y escanea el historial | **No.** Misma guarda (línea 65) |
| `kaizen-loop` | Programado y manual, solo con `KAIZEN_LOOP_ENABLED=1` | Una iteración del loop | Fuera de este frente |
| `kaizen-swarm` | Issues etiquetados y manual, con la misma variable | Coordinación de rondas | Fuera de este frente |
| `kaizen-report-failure` | Al terminar otro workflow | Abre un issue por el fallo | No depende de ninguna herramienta |

Hallazgos adicionales:

- **PE-09 · Token con permiso de escritura en todos los jobs.** `kaizen-gates.yml:7-8` declara `permissions: contents: write` para todo el workflow. Solo el job `metrics` necesita escribir. Los demás, incluido el que ejecuta el código del PR en `bash tests/run.sh`, reciben un token de escritura que no usan. La documentación de GitHub recomienda conceder el mínimo por job [3.11].
- **PE-10 · Tres supresiones sin referencia a issue** (S-10): `kaizen-loop.yml:45`, `kaizen-report-failure.yml:35` y `:36` [2.5].
- **PE-11 · Tres versiones de Python sin fijar.** En esta máquina 3.14.4, en la imagen 3.12.8, y en el runner la que traiga `ubuntu-latest` [3.2].
- `continue-on-error` **no se usa** en ningún workflow [2.3]. Los jobs de `kaizen-gates` no tienen `timeout-minutes`.
- El registro del outbox `github-actions-billing-lock-pr2` (2026-11-24) indica que la cuenta de GitHub estaba bloqueada por facturación y ningún job llegaba a arrancar [3.17]. Es dato de otro agente: no lo reverifiqué, porque hacerlo requiere credenciales.

**Impacto.**

- F0-02 y F0-04 piden "CI en verde en máquina limpia". Con el toolchain actual eso no se puede demostrar.
- Un job que falla siempre deja de informar: se normaliza el CI en rojo.
- Si el bloqueo de facturación sigue vigente, ningún cambio en los workflows tendrá efecto hasta resolverlo. Eso es una decisión de dinero y corresponde a El Presidente.

**Propuesta.** Llevar el CI a un estado en el que cada dependencia quede fijada en el propio repositorio: imagen del runner por versión, acciones por SHA, herramienta de secretos con versión, herramientas de Rust y de auditoría instaladas por el workflow en versiones verificadas (S-9). El escáner de secretos debe fallar cuando no pueda ejecutarse, que es lo que ya hace; lo que falta es que pueda ejecutarse.

**Pregunta.** ¿Está resuelto el bloqueo de facturación de GitHub Actions? Sin eso, el resto de la sección no tiene efecto práctico.

## 4. Gates y ratchet

**Observación.** El ratchet funciona, pero mide una sola cosa sobre una parte del repo.

**Evidencia.**

- `scripts/kaizen check` ejecuta descriptores, políticas, formato, lint, tests, seguridad, swarm, organización, equipo, evaluación, aprendizaje, gobernanza y ratchet (`scripts/kaizen:106`). El hook `pre-push` lo corre entero, junto con `kaizen-security check` y `audit` [2.18]. En este checkout los hooks están activos (`core.hooksPath=.githooks`) [2.19].
- `KZ_SRC_GLOBS` vale `scripts tests` (`config.env:12`). `scripts/kaizen:5` carga `config.env` y recién en la línea 8 aplica el valor por defecto `src lib app pkg crates`. En este repo ese valor por defecto nunca se usa. Reproducción: `src_dirs` devuelve `scripts tests` [3.1].
- La afirmación de `research/architect.md` sobre este punto es correcta. Ya está registrada en el outbox como `equipo-b-ratchet-fuera-de-rust`; no la duplico.
- La deuda actual en `scripts tests` es 0, igual que `debt_max` [3.1].
- `KZ_COVERAGE_CMD` y `KZ_WARNINGS_CMD` están vacías (`config.env:6-7`). El ratchet solo controla deuda.
- **Ya hay código Rust fuera de los gates.** `runtime-rust-eventos/` (`kz-runtime-events` 0.1.0) tiene 449 líneas, ninguna línea con marcadores de deuda y ningún `rust-toolchain`. Sus dependencias están fijadas con `=` y el propio `Cargo.toml` dice: "Pendiente: kaizen-org research + revisión humana (S-9/REG-EV-01) antes de producción" [3.1]. El crate declara `license = "MIT"` y el repo no tiene archivo `LICENSE`.

**Impacto.**

- **PE-12.** Al ampliar `KZ_SRC_GLOBS` hay una trampa: `count_debt` (`scripts/kaizen:17`) no excluye `target/`, mientras que `count_loc` sí. El `target/` actual del crate contiene 2 líneas con marcadores, frente a 0 en el código fuente [3.18]. Si la carpeta medida contiene artefactos de compilación, el ratchet falla por una causa que no es código. Eso obliga a elegir entre corregir `scripts/kaizen` o mantener `target/` fuera de las carpetas medidas.
- **PE-13.** El ratchet de una sola dimensión no cubre lo que K-5 describe (cobertura y advertencias). Para Rust, `clippy -D warnings` en el lint sería la primera barrera real de advertencias.
- El crate existente es una prueba temprana del problema: lleva versionado desde el 2026-12-03 y ningún gate lo compila.

**Propuesta.**

1. Ampliar `KZ_SRC_GLOBS` a las carpetas nuevas en el lote autorizado, con el criterio de deuda 0 al fusionar.
2. Mantener `target/` fuera de las carpetas medidas con un `.cargo/config.toml` en la raíz, que es un archivo nuevo y no está protegido. Así no hace falta tocar `count_debt`.
3. Fijar la toolchain con `rust-toolchain.toml` y añadir al CI `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test --locked`.
4. Si `cargo` entra en `kaizen check`, el hook `pre-push` debe fallar con un mensaje claro cuando la herramienta falte. No debe saltarse la comprobación en silencio.

**Pregunta.** ¿Quién revisa las dependencias del crate (S-9) antes de que el CI lo compile por primera vez? El `Cargo.toml` lo deja pendiente.

## 5. Rutas protegidas y lote F0-08

**Observación.** El plan acierta al pedir un lote único, pero subestima su alcance. Para "Rust y Compose en CI" hacen falta más archivos protegidos de los que lista, y el mecanismo que propone como punto de partida no sirve, tal como está, para autorizar rutas.

**Evidencia.** L-4 protege `.github/`, `.githooks/`, `.kaizen/`, `scripts/kaizen*`, `scripts/lib/`, los archivos de instrucciones de agentes e "infraestructura" [2.26]. `CODEOWNERS` asigna todo a una sola persona [2.24].

| Archivo protegido | Por qué hay que tocarlo | Tarea del plan |
|---|---|---|
| `.github/workflows/kaizen-gates.yml` | Añadir el job de Rust y la validación de Compose; limitar `contents: write` al job `metrics` | F0-04, F0-08 |
| `.github/workflows/kaizen-security.yml` | Fijar `GITLEAKS_VERSION` e instalar las herramientas de auditoría | F0-04 (no listada por el plan) |
| `.kaizen/config.env` | Ampliar `KZ_SRC_GLOBS`; añadir Rust al lint y a los tests; definir `KZ_BACKEND` | F0-02, F0-08 |
| `opencode.json` | Permitir a los agentes ejecutar `cargo` y `docker compose config`; alinear `git push*` y `git merge*` con K-12 | F0-08, F0-09 |
| `scripts/kaizen-docker` | Pasar `--profile` al convertir el stack en perfiles (sección 6) | F1-01 (no listada) |
| `docker-compose.yml`, `observability/docker-compose.yml` | Puertos, healthchecks y credencial por defecto (sección 2) | F1-01 (no listadas) |
| `scripts/kaizen-observability` | Defecto del archivo PID (PE-05) | Ninguna |

`scripts/kaizen` y `.githooks/` **no** hacen falta: el hook ya ejecuta lo que `config.env` defina.

Sobre `contrib/fastpath/kaizen-authorize.sh`, leído sin ejecutarlo [3.4]:

- **Es orientativo.** Ningún hook, script ni workflow lo invoca [3.5]. Un agente tendría que llamarlo por su cuenta para que surta efecto.
- **Autoriza por prefijo de comando**, no por rutas (`case "$c" in "$prefix"*)`, línea 71). Un alcance `cargo test` también admite `cargo test && <otro comando>`, porque la cadena empieza igual.
- **La lista de denegación tiene un hueco.** Prohíbe `git push ... main` (línea 24), pero no cubre la forma `git push origin HEAD:main`, que no contiene un espacio antes de `main`.
- **`autorizado_por` lo fija el script** (línea 48): el registro no acredita por sí solo que hubo aprobación humana.
- **`revoke` no recalcula el hash** del registro. Ya figura en el blackboard como H-15.
- El único registro existente, `ciac-2026-11`, vence el 2026-12-29 y su alcance no incluye editar rutas protegidas.

**Impacto.** Un lote mal delimitado obliga a repetir la autorización en cada fase, que es el riesgo que señala el arquitecto. Un lote demasiado amplio concentra muchos cambios sensibles en una sola revisión.

**Propuesta: cómo debería ser el lote.**

- **Alcance por rutas.** Una lista cerrada de archivos, no de comandos. Dentro de ella, una lista explícita de lo que no puede cambiarse: las 6 reglas `deny` de `opencode.json` deben quedar idénticas byte a byte; no se añade `continue-on-error`; no baja `debt_max`; no se usan etiquetas `latest`; no se toca la lista de denegación.
- **Caducidad.** El lote vence al fusionarse o cerrarse su PR, o a los 14 días, lo que ocurra primero. Después de la fusión queda consumido: otro cambio en rutas protegidas exige un lote nuevo. Los 14 días son menos que los 30 por defecto, porque es una autorización de un solo uso.
- **Revocación.** Antes de fusionar, se cierra el PR. Después de fusionar, se revierte el commit de fusión, que al ser un PR único devuelve todo el lote de una vez.
- **Un solo PR**, con rama `kaizen/*`, descriptor (K-4), CI en verde con los jobs nuevos y aprobación del propietario del repositorio como revisor obligatorio. Esa aprobación, no el campo `autorizado_por`, es la evidencia de la autorización.
- **Pruebas de invariantes** en `tests/run.sh`, que no es una ruta protegida, para que el lote no tenga que repetirse: comprobar que las reglas `deny` siguen presentes, que `GITLEAKS_VERSION` no está vacío y que ningún workflow usa `continue-on-error`.

**Pregunta.** Ver la sección 9.

## 6. Perfiles de Compose y reversibilidad

**Observación.** Migrar a perfiles es viable y aditivo, pero "perfil `obs` sin cambios" y "cada perfil baja solo" no se cumplen a la vez si el lanzador no se modifica.

**Evidencia.** Según la documentación de Docker [3.11]:

- Los servicios sin atributo `profiles` se arrancan siempre.
- Un servicio con `profiles` solo arranca cuando su perfil está activo (`--profile` o `COMPOSE_PROFILES`).
- `docker compose --perfil X down` también detiene los servicios que no tienen perfil.
- Para detener solo un perfil hay que nombrar sus servicios.

Esto tiene dos consecuencias para el plan:

- **"Sin cambios" es imposible literalmente.** Si los tres servicios actuales pasan a `profiles: ["obs"]`, el `docker compose up -d` que ejecuta hoy `scripts/kaizen-docker` (línea 36) no arrancaría nada. El lanzador tiene que pasar `--profile`.
- **"Cada perfil baja solo" exige que todos los servicios tengan perfil.** Si el stack actual queda sin perfil, apagar cualquier otro perfil también lo apaga.

**Propuesta.**

### 6.1 Matriz de perfiles

| Perfil | Servicios según el plan (§4.1) | Hoy |
|---|---|---|
| `core` | `postgres` con pgvector, `object-store`, `bus` (NATS), `secret-broker`, y además `control-plane` y `tool-gateway` (ver hueco más abajo) | No existe |
| `obs` | `kaizen-exporter`, `prometheus`, `grafana`; en F1-06 se suma el collector de OTel | Existe sin perfil |
| `knowledge` | `knowledge-api` | No existe |
| `runtime` | `runtime`, `orchestrator` | No existe |
| `agents` | `agent-worker` | No existe |
| `graph` | `graph` | No existe |
| `obsidian` | `obsidian-projector` | No existe |
| `connectors` | Conectores empresariales (F7) | No existe |
| `lite` | `postgres`, `runtime`, `model-gateway`; el bus es el outbox de Postgres | No existe |

Huecos que el ADR de estructura debe resolver antes de F1-01:

- La inferencia (`model-gateway`, `embed-worker`) no tiene perfil en §4.5. Propongo un perfil `inference`.
- `admin-ui` y los canales de WhatsApp y correo tampoco. Propongo un perfil `ui`.
- `control-plane` y `tool-gateway` no están asignados. Propongo incluirlos en `core`.

Reglas de diseño para los servicios nuevos:

- Cada servicio pertenece a un perfil y tiene healthcheck. Los dependientes usan `depends_on` con `condition: service_healthy`.
- Los puertos se publican como `127.0.0.1:puerto:puerto`.
- Las redes se separan por capa. Hoy todo está en la red por defecto. Los `agent-worker` van en una red `internal: true`, con salida solo hacia el gateway.
- No se fija `container_name` en los servicios que deban escalar: Compose no escala un servicio que lo tiene.
- Los secretos entran por `secrets` desde archivos fuera del repo, nunca por `environment`.
- Las imágenes se fijan por digest, como ya hace el registro de fuentes con `WAHA-014` [3.10].

### 6.2 Qué se conserva sin cambios

- La definición funcional de `kaizen-exporter`, `prometheus` y `grafana`: imágenes, volúmenes `prometheus-data` y `grafana-data`, variables y el healthcheck del exporter.
- `scripts/kaizen-exporter.py`, el `Dockerfile` del exporter y `scripts/docker-entrypoint.sh`.
- `observability/prometheus-container.yml`, el aprovisionamiento de Grafana y el dashboard `kaizen-swarm.json`.
- `scripts/kaizen-docker down` sin `-v`: los datos de observabilidad sobreviven a cualquier marcha atrás.

### 6.3 Evolución y marcha atrás por fase

La bandera `KZ_BACKEND` que propone el plan no existe hoy: cero coincidencias en `scripts` y en `config.env` [3.9]. Propongo definirla una sola vez en `.kaizen/config.env`, dentro del lote. Si no está definida vale `files`. Un valor no reconocido debe dar error sin tocar datos, en lugar de elegir un backend en silencio.

| Fase | Qué cambia | Marcha atrás | ¿Se pierde algo? | Criterio para dar la marcha atrás por probada |
|---|---|---|---|---|
| 1. Lote de CI (F0-08) | Solo workflows, configuración y permisos. No cambia nada en ejecución | Revertir el commit de fusión | No | Tras revertir, `git diff origin/main -- .github .kaizen/config.env opencode.json` queda vacío |
| 2. Perfiles nuevos (F1-01) | Servicios nuevos sin datos propios. `obs` intacto | `kaizen-docker down` sin `-v`, revertir y volver a subir | No. Los volúmenes nuevos solo contienen datos reconstruibles | `docker compose ps` muestra solo los tres servicios de `obs` y el exporter responde `healthy` |
| 3. Plataforma en sombra | `KZ_BACKEND=files` (valor por defecto). La plataforma lee los archivos en modo de solo lectura; los archivos siguen siendo la verdad | Apagar el perfil nuevo | No. La plataforma no escribió nada | La suite de contrato da la misma salida con el adaptador de archivos y con la plataforma |
| 4. Doble escritura | `KZ_BACKEND=platform` en un equipo piloto. La plataforma escribe en Postgres | Volver a `files` y detener el perfil | Los cambios hechos solo en la plataforma durante la ventana | Antes de activarla tiene que existir una exportación de plataforma a archivos, probada con un cambio de bandera a mitad de una tarea y sin eventos perdidos ni duplicados |
| 5. La plataforma es la verdad | El repo deja de ser la fuente de estado | Exportación inversa, restauración de volúmenes, imagen anterior y migración reversible | Lo posterior al último respaldo | Un simulacro de restauración con tiempo medido |
| 6. Retirada de los archivos | Se retira el código heredado | No hay | — | Irreversible por diseño. Exige un ADR que declare el reemplazo, como ya prevé el plan |

El punto sin retorno está entre las fases 4 y 5. Hasta entonces, cada paso se deshace con una variable de entorno o con `git revert`. A partir de la fase 5, la marcha atrás solo existe si el respaldo y su restauración se probaron antes.

**Impacto.** Ver la sección 7.

**Pregunta.** ¿Acepta El Presidente que la fase 4 no se active hasta que exista la exportación de plataforma a archivos, probada?

## 7. Qué cambia en la operación del proyecto

**Observación.** Hoy el proyecto se opera como un repositorio: el estado vive en archivos, `git` es el respaldo y Docker es opcional. Con la plataforma, se opera como un conjunto de servicios.

**Evidencia.** Estado actual: `docker-compose.yml` con tres servicios de observabilidad [1.1], ADR-0026 con el despliegue bloqueado por el daemon [1.14], ratchet de una sola dimensión (sección 4).

| Aspecto | Hoy | Con la plataforma | Qué hay que preparar |
|---|---|---|---|
| Respaldo | El historial de `git` | Volúmenes de base de datos y de almacén de objetos | Respalaldo con restauración probada (fase 5) |
| Requisito para desarrollar | Bash, Python y `jq` | Además Rust y, para ejecutarla, el daemon de Docker | Mensaje claro del hook cuando falte una herramienta |
| Marcha atrás de una versión | `git revert` | Revertir, volver a la imagen anterior y deshacer la migración | Migraciones reversibles durante una versión |
| Superficie de red | Tres puertos, hoy abiertos a toda la red local | Un puerto por servicio | Publicar solo en `127.0.0.1` y un único punto de entrada |
| Secretos | Variables de entorno en la máquina | Custodiados por el servicio de secretos | Ningún secreto en el repo ni en las imágenes |
| Puntos de entrada | `kaizen-docker` y `kaizen-observability stack` | Un lanzador con perfiles | Retirar la vía duplicada |

**Impacto.** Mi rol responde por "despliegues reversibles y MTTR medido". Hoy no se mide ninguno de los dos: no hay registro de despliegues ni de tiempos de recuperación. A medida que el estado salga del repo, la recuperación deja de ser gratuita y pasa a depender de un procedimiento.

**Propuesta.**

- Un único lanzador con perfiles, construido sobre `scripts/kaizen-docker`.
- Un registro local de cada despliegue (versión, resultado, duración), publicado por el exporter y visible en Grafana, para medir el MTTR desde la fase 2. Los datos permanecen en la máquina.
- Un runbook del stack y otro de los gates de CI. Hoy solo existen `secret-leak.md` y la plantilla [3.9], y K-8 exige un runbook por operación recurrente.

**Pregunta.** Ninguna. Son propuestas técnicas dentro de mi contrato.

## 8. Tareas priorizadas

| # | Tarea | Rutas | Criterio verificable | Depende de |
|---|---|---|---|---|
| 1 | **CI que puede ejecutarse.** Fijar la versión de gitleaks, instalar las herramientas de auditoría desde el workflow, limitar `contents: write` al job `metrics`, fijar la imagen del runner y las acciones por SHA | Protegidas: `.github/workflows/kaizen-security.yml`, `.github/workflows/kaizen-gates.yml` | (a) En un runner limpio, los jobs `secrets-and-silence` y `audit` muestran en su registro la versión del escáner que ejecutaron. (b) Un PR de prueba con un valor canario sintético hace fallar el job. (c) Ningún job termina en verde con el texto "cobertura de seguridad INCOMPLETA". (d) Un `git push` lanzado desde el job `framework` es rechazado | Lote autorizado. Resolución del bloqueo de facturación |
| 2 | **Rust y Compose dentro de los gates.** Ampliar `KZ_SRC_GLOBS`, añadir Rust al lint y a los tests, añadir el job de Rust y la validación de Compose, alinear `opencode.json`. Preparación previa en rutas libres: `.dockerignore`, `rust-toolchain.toml`, `.cargo/config.toml` y las pruebas de invariantes | Protegidas: `.kaizen/config.env`, `.github/workflows/kaizen-gates.yml`, `opencode.json`. Libres: los archivos nuevos y `tests/run.sh` | (a) Un solo PR, y `git diff --name-only` limitado a la lista cerrada del lote. (b) El conteo de deuda sobre las carpetas nuevas da 0, con `target/` compilado y sin compilar. (c) El CI ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` y `docker compose --profile <p> config -q` para cada perfil. (d) Las 6 reglas `deny` de `opencode.json` son idénticas byte a byte. (e) La aprobación del propietario consta en el PR | Tarea 1. Lote autorizado |
| 3 | **Línea base verificada del stack `obs` y runbook.** Levantar el stack con el daemon real, registrar los digests de las imágenes, corregir puertos, credencial por defecto y healthchecks, y escribir el runbook de marcha atrás | Protegidas o de infraestructura: `docker-compose.yml`, `observability/docker-compose.yml`, `scripts/kaizen-docker`, `scripts/kaizen-observability`. Libre: `docs/kaizen/runbooks/` | (a) `docker compose ps` muestra los tres servicios y los tres reportan `healthy`. (b) Desde otro equipo de la misma red no se alcanzan los puertos 3000, 9090 y 9101. (c) `kaizen-observability stop` no deja archivo PID. (d) Una segunda persona ejecuta el runbook letra por letra y obtiene el mismo resultado. (e) Ninguna credencial por defecto queda en un archivo versionado | Daemon de Docker disponible. Para (a), (b) y (c) hace falta un operador humano o autorizado: este agente no puede ejecutar Docker |

## 9. Pregunta a El Presidente

La autorización para modificar rutas protegidas es una decisión sensible (L-3/L-4, ADR-0002/0003). Este agente no la toma. Le pido decidir lo siguiente:

**¿Qué alcance debe tener el lote de autorización para rutas protegidas?**

- **Opción A (recomendada): dos lotes pequeños, cada uno con un solo PR.**
  - *Lote 1, "CI veraz".* `kaizen-security.yml`, `kaizen-gates.yml`, `.kaizen/config.env` y `opencode.json`. Objetivo: el CI queda en verde en una máquina limpia y Rust entra en los gates. Debe fusionarse antes de F0-02.
  - *Lote 2, "stack".* Los dos compose, `scripts/kaizen-docker` y `scripts/kaizen-observability`. Objetivo: el perfil `obs` queda corregido y verificado. Se abre cuando empiece F1-01.
  - *Ventaja:* cada PR se revisa completo y el segundo no retrasa al primero.
  - *Riesgo:* exige dos aprobaciones en lugar de una.
- **Opción B: un único lote**, como pide el plan, con los ocho archivos de la tabla de la sección 5. Exige una revisión más larga y mezcla cambios de CI con cambios de infraestructura.
- **Opción C: no autorizar todavía.** El CI no podrá quedar en verde, `crates/` quedará fuera del ratchet y F0-02, F0-04 y F1-01 no podrán cerrarse.

En las opciones A y B se aplican las mismas condiciones: alcance por lista cerrada de archivos, prohibiciones explícitas de la sección 5, caducidad al fusionarse o cerrarse el PR o a los 14 días, revocación por cierre del PR o por revertir su fusión, y la aprobación de usted en el PR como evidencia de la autorización.

**Segunda pregunta, de dinero:** ¿está resuelto el bloqueo de facturación de GitHub Actions registrado el 2026-11-24? Mientras siga, ningún cambio en el CI tendrá efecto.

**Plazo propuesto:** antes del cierre de este análisis, el 2026-12-12, o la fecha que usted fije.

## 10. Hallazgos listos para el outbox (S-11)

La consigna de esta tarea limita la escritura a este archivo y a la carpeta `evidence/`. Por eso no los registré yo. Quedan en formato S-11 para que el coordinador los publique.

| ID | kind | Título | Fingerprint | Dónde |
|---|---|---|---|---|
| PE-01 | security | Puertos de telemetría publicados en todas las interfaces de red, contra el ADR-0016 | `compose-puertos-sin-ip-host` | `docker-compose.yml:17,32,49`; `observability/docker-compose.yml:9,20` |
| PE-02 | security | El compose de `observability/` conserva credencial de administrador por defecto y es el que levanta `kaizen-observability stack` | `compose-observability-credencial-por-defecto` | `observability/docker-compose.yml:23`; `scripts/kaizen-observability:48-49` |
| PE-03 | security | Sin `.dockerignore`, `COPY . /app` incluye `.git`, `.kaizen` y `target/` en la imagen | `docker-sin-dockerignore-copy-all` | `Dockerfile:13` |
| PE-04 | bug | Prometheus y Grafana sin healthcheck | `compose-sin-healthcheck-prometheus-grafana` | `docker-compose.yml:24-51` |
| PE-05 | bug | `kaizen-observability stop` no borra el archivo PID; `kaizen init` no imprime confirmación | `observability-stop-pid-no-borrado` | `scripts/kaizen-observability:20`; `scripts/kaizen:159` |
| PE-06 | bug | `kaizen-docker status` y `logs` convierten los errores del daemon en mensajes normales | `kaizen-docker-status-enmascara-error` | `scripts/kaizen-docker:37-38` |
| PE-07 | bug | El `Dockerfile` instala paquetes sin versión y suprime un error fuera del formato S-10 | `dockerfile-supresion-formato-s10` | `Dockerfile:8-14` |
| PE-09 | bug | `contents: write` se concede a los cinco jobs de `kaizen-gates` | `ci-gates-token-escritura-global` | `.github/workflows/kaizen-gates.yml:7-8` |
| PE-09b | failure | El job de secretos no puede ejecutarse: `GITLEAKS_VERSION` está vacío desde el commit inicial | `ci-gitleaks-version-vacia` | `.github/workflows/kaizen-security.yml:15,33,65` |
| PE-09c | failure | Ningún workflow instala `jq`, `bandit` ni `pip-audit`; el CI no es hermético | `ci-toolchain-no-hermetica` | `.github/workflows/*.yml`; ADR-0035 |
| PE-10 | bug | Tres supresiones `|| :` sin issue en los workflows | `ci-supresiones-sin-issue` | `kaizen-loop.yml:45`; `kaizen-report-failure.yml:35-36` |
| PE-13 | bug | El ratchet solo mide deuda; cobertura y advertencias no se miden | `ratchet-solo-deuda` | `.kaizen/config.env:6-7` |
| PE-14 | bug | Cifras y documentación desfasadas del stack: el dashboard tiene 15 paneles y se documenta con 10 y con 12; `kaizen-docker` no aparece en el README; faltan runbooks | `docs-stack-observabilidad-desfasada` | `README.md:138`; ADR-0016; `docs/kaizen/runbooks/` |

Ya registrados por otros agentes y no duplicados aquí: `equipo-b-ratchet-fuera-de-rust`, `github-actions-billing-lock-pr2`, `ks-audit-sast-cmd-vacios-20261124`, `gg-generic-password-docker-compose-ab9fd0e` y `prepush-git-env-worktree-clone-fail`.

**Lecciones para `kaizen-learn`**, que tampoco pude registrar por la misma restricción:

1. Antes de afirmar que un control aprueba sin revisar, comprobar si un archivo de configuración versionado define los comandos. Estuve a punto de dar por vacía la auditoría de seguridad: `.kaizen/security/security.env` la define.
2. Cuando el control de permisos rechaza un comando, no se rodea: se separa en partes seguras. Un comando con un borrado recursivo fue rechazado y se rehízo sin él.

## 11. Lo que no se pudo verificar

- **Docker y Compose en ejecución.** Prohibido en esta tarea. Todo lo relativo a contenedores es lectura estática de los archivos.
- **El CI en GitHub.** Verificarlo requiere credenciales (S-2). Los defectos de la sección 3 se deducen del contenido de los workflows y de una reproducción sin red.
- **Si el runner de GitHub trae `jq`.** La consulta a la lista de software del runner devolvió 404 [3.11].
- **Qué usuario usan las imágenes de Prometheus y Grafana.** El compose no lo declara y no se inspeccionaron las imágenes.
- **El contenido de `.kaizen/security/security.env` y de `.kaizen/finops/tokens.env`.** No se leyeron (S-2). De este último solo sé que está versionado.
- **`bash tests/run.sh`.** No se ejecutó: no estaba entre los comandos de este frente y puede tener efectos secundarios. El rol `qa` lo cubre.
- **Estado actual del bloqueo de facturación.** Dato del outbox del 2026-11-24, no reverificado.

## 12. Observaciones para el coordinador

- En la raíz del repo hay una carpeta `evidence/` sin versionar con dos archivos de `verificador-evidencias`. No es de este rol y no la toqué. Corresponde a la carpeta `evidence/` del proyecto, para que no se confunda con un archivo del repo.
- Un comando de este agente fue rechazado por el control de permisos de shell, por contener un borrado recursivo. Se rehízo sin él. Los archivos temporales de las reproducciones quedaron bajo `/tmp/opencode/`.
- La cuenta de paneles anidados del dashboard falló por un error de comillas en mi propio comando. Se descartó; la cifra usada (15) es la del nivel superior y sí está verificada.
