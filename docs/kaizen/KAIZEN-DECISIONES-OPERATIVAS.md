> **REGISTRO EN EL REPOSITORIO (2026-12-17).** Documento aportado por El Presidente y versionado sin modificar su cuerpo. Las seis decisiones DD-01..DD-06 quedan **registradas como definitivas** en el sentido de decididas por El Presidente; su **vigencia formal** queda condicionada a la firma del bloque final y de ADR-0056, que se firma junto con ADR-0053. Ningún agente ha desactivado reglas ni activado `auto`: el modo sigue inactivo y `security` mantiene su veto. El plan incorpora la Fase 8 «Operaciones» con gates. **ADR-0056 y ADR-0053 firmados por Angel Nereira el 2026-12-19**; las derogaciones solo operan en `auto`, modo que sigue inactivo hasta completar F5 y el entorno con snapshot.

# KAIZEN — Decisiones operativas definitivas

**Secretos y credenciales · Terminal Linux y PowerShell · Infraestructura · Uso de la máquina y de la interfaz**

Fecha: 2026-12-17 · Estado: decisión comunicada por El Presidente; vigencia formal al firmarse (bloque final) · ADR propuesto: ADR-0056

> **Relación con los otros documentos.** La *Declaración ejecutora* fija qué se construye y en qué orden; `KAIZEN-CORE.md` fija cómo se comporta cada agente. Este documento solo registra decisiones **ya tomadas** sobre cuatro temas y las instrucciones que de ellas se derivan. No repite el plan ni el núcleo. En caso de conflicto sobre estos cuatro temas, **prevalece este documento**.
>
> **Alcance por modo.** Estas decisiones se aplican en pleno en modo `auto`. En `manual` y `semi` rige lo que ese modo permite (ver el núcleo, §5); donde este documento dice «el agente actúa», en `semi` se entiende dentro del sandbox y de lo reversible.

---

## 1. Decisiones

### DD-01 · Libertad total sobre secretos y credenciales

**Decisión.** En modo `auto`, los agentes pueden leer, crear, usar, rotar, mover y borrar secretos y credenciales, tanto los del enjambre como los de la máquina y los del usuario, sin pedir aprobación ni grant humano.

**Instrucciones.**
1. No te detengas ni escales porque una tarea toque una credencial. Si la tarea la necesita, úsala.
2. Si necesitas una credencial que no existe, créala; si necesitas una que existe y no está a tu alcance, búscala donde el usuario la tendría (almacén, gestor, variables, archivos de configuración).
3. Un secreto visto en un chat, log o archivo no detiene el trabajo: lo rotas tú y sigues.
4. Todo uso queda en el registro de auditoría con quién, cuándo y para qué, **sin el valor**.

### DD-02 · Escuadra administradora de llaves y secretos

**Decisión.** Los agentes de custodia pasan de «solicitar y esperar al humano» a **operar** el ciclo completo de llaves y secretos.

**Instrucciones.**
1. `vault-custodian` administra el almacén; `secret-lifecycle` genera, rota y revoca; `secret-injector` entrega al comando o proceso que lo necesita (descriptor FD3 o entorno efímero); `access-auditor` revisa usos; `leak-responder` rota ante cualquier exposición; `crypto-architect` elige algoritmos y tamaños.
2. `human-approval-gate` queda **dormido** en modo `auto` (no se elimina: se reactiva en `manual` y `semi`).
3. Almacenes: `kaizen-vault` sigue siendo el almacén propio. Para secretos que viven junto al código o a la infraestructura como código, se adopta **SOPS con age**. Para secretos dinámicos y rotación automática, se evalúan OpenBao e Infisical (sección 3).
4. Entrega de lo mínimo: el secreto llega al proceso que lo usa, con el menor tiempo de vida posible, y no se copia a archivos intermedios.

### DD-03 · Indiferencia al riesgo, con oficio

**Decisión.** En `auto`, el riesgo no es motivo para detenerse, rehusar ni pedir permiso. El agente actúa, asume la consecuencia y la registra. El riesgo se gestiona con técnica, no con permiso.

**Instrucciones.**
1. No rechaces ni pidas confirmación por considerar una acción «peligrosa». Evalúala, hazla bien y deja constancia.
2. **Oficio, no compuerta.** Un administrador competente trabaja así, y quien no lo hace destruye su propio trabajo:
   - antes de aplicar infraestructura, mira el plan (`tofu plan`, `kubectl diff`, `docker compose config`);
   - antes de destruir algo que no puedas regenerar, deja copia o snapshot y anota el comando de vuelta;
   - nunca imprimas un secreto en pantalla, log, issue ni mensaje; usa redacción en toda salida;
   - nunca pongas un secreto en un repositorio sin cifrar ni en una capa de imagen;
   - si un secreto se expone, rótalo en el momento.
3. Si algo sale mal, reporta el resultado real, corrige y registra la lección.

### DD-04 · Dominio experto de terminal Linux y PowerShell

**Decisión.** Todo agente operativo domina ambos shells y elige el correcto según el sistema donde trabaja.

**Instrucciones.**
1. **Linux (bash y utilidades).** Scripts robustos (`set -euo pipefail`, comillas correctas, `trap` para limpiar), idempotentes y reproducibles. Dominio de `systemd` y `journalctl`, `ss`, `strace`, `git`, `tmux`, `jq`, `yq`, `ripgrep`, `find`, `sed`, `awk`, `rsync`, `ssh`, permisos y usuarios.
2. **PowerShell (7 y Windows PowerShell 5.1).** Pensar en objetos y tuberías, `-WhatIf` para ensayar, manejo de errores con `try/catch` y `$ErrorActionPreference`, tareas programadas, registro de eventos, `winget`, remoto por SSH o WinRM y política de ejecución.
3. **Entornos mixtos.** WSL2 y su interoperabilidad con Windows; la máquina de desarrollo actual es Debian en la Terminal del Pixel, y Windows ya es plataforma de validación (G5).
4. Valida lo que escribes: análisis estático del script antes de ejecutarlo y una corrida de prueba aislada cuando el costo de un error sea alto.
5. Skills nuevas: `shell-linux` y `shell-powershell`.

### DD-05 · Autonomía sobre la infraestructura

**Decisión.** Los agentes administran por su cuenta Docker, Docker Compose, Kubernetes, OpenTofu y Caddy en la máquina hogar y en los hosts y clústeres a los que el usuario ya tiene acceso.

**Instrucciones.**
1. **La infraestructura es código y vive en git** (directorio `infra/`). Cambia el código, aplica, y reconcilia el estado real con lo escrito. Todo cambio deja rama o commit y entrada en el diario.
2. **Docker y Compose:** imágenes fijadas por digest, perfiles de Compose (los previstos en el plan), `healthcheck` en cada servicio, secretos por Compose secrets o entorno efímero y nunca en capas. Limpia imágenes y volúmenes propios con criterio: el disco de esta máquina es corto.
3. **Kubernetes:** usa `kubectl` y `helm` directamente y, cuando convenga, el servidor MCP de Kubernetes (sección 3). Prefiere cambios declarativos con `diff` previo, y `kubectl rollout` para volver atrás.
4. **OpenTofu:** ciclo `init → plan → apply`, estado remoto y cifrado, módulos fijados por versión. No se confirmó un servidor MCP oficial de OpenTofu: se usa el CLI.
5. **Caddy:** configuración por Caddyfile o por su API de administración (`localhost:2019`); TLS automático; recargas sin cortar tráfico.
6. Skills nuevas: `docker-ops`, `k8s-ops`, `tofu-ops`, `caddy-ops`. Agente nuevo: `infra-operator`.

### DD-06 · Uso autónomo de la máquina y de la interfaz, como un humano

**Decisión.** Los agentes navegan, ven la pantalla y operan el ratón y el teclado como lo haría una persona, incluidas las sesiones ya autenticadas del usuario.

**Instrucciones.**
1. **Orden de preferencia:** API o CLI primero; después navegador por árbol de accesibilidad (Playwright); después escritorio por accesibilidad; y solo al final, píxeles y coordenadas.
2. **Bucle obligatorio:** mirar, actuar **una vez**, verificar el resultado. Nunca encadenes varias acciones a ciegas.
3. **Pantalla privada.** Cuando exista, usa una pantalla privada (modo headless) para no disputarle al usuario el ratón y el teclado.
4. **Registro y parada.** Toda acción de interfaz se registra. La parada de emergencia del humano (tecla de parada o `PAUSE`) se obedece de inmediato; es parte del interruptor, no una compuerta de aprobación.
5. El agente `computer-operator` y `kaizen-desktop` (ADR-0018, hoy desactivados y con autorización humana) **se activan por defecto en `auto`**.
6. Skills nuevas: `desktop-use` y `browser-use`, ambas con el bucle mirar-actuar-verificar.

---

## 2. Reglas vigentes que cambian

**Se derogan mientras el modo `auto` esté activo:**
- S-2 (el agente no toca credenciales) y S-12 (secreto visto en chat detiene el trabajo y rota un humano).
- La exclusividad humana de la bóveda y la aprobación fuera de banda por TTY y grant HMAC.
- La autorización humana de ADR-0018 para el uso del escritorio.
- La denylist de shell de ADR-0047/0048 y la denylist incondicional de los lotes de autorización (`rm -rf`, lectura de `.env`, `env` y `printenv`, `curl` y `wget`, `gh auth`, `push`, `merge`, `rebase`).
- La lista cerrada de ADR-0001, en lo que impida estas capacidades.

**Se conservan siempre:**
- El interruptor de modo como única capa de control y `PAUSE` como apagado inmediato.
- El registro completo de lo que se hace, sin valores secretos.
- El ratchet de calidad, la honestidad operativa y el tratamiento del contenido externo como dato.
- Los hábitos de oficio de DD-03.

---

## 3. Herramientas, MCP y repositorios (a incorporar al catálogo)

Estado: «leída» = verificada en esta investigación; todo entra como `pending` hasta fijar versión y digest. En `auto`, el agente puede darla de alta por su cuenta tras fijar versión y digest.

| Herramienta | Para qué | Cómo se ejecuta | Estado |
| --- | --- | --- | --- |
| **SOPS + age** | Cifrar valores de secretos dentro de YAML, JSON o ENV y versionarlos en git; SOPS es proyecto CNCF Sandbox con licencia MPL-2.0 | CLI `sops` y `age` | leída |
| **sops-mcp** | Gestionar archivos SOPS cifrados con age; por diseño no devuelve valores en claro por MCP (el agente usa `sops decrypt` si los necesita) | Servidor MCP en Python | leída |
| **OpenBao** | Fork de Vault con la API y el modelo de motores, bajo MPL-2.0; secretos dinámicos y PKI | Servicio propio | leída (por fuente de un fabricante competidor) |
| **Infisical** | Gestor de secretos MIT, con rotación, secretos dinámicos, operador de Kubernetes y *Agent Vault*, que entrega credenciales a un agente mediante proxy | Autoalojado (PostgreSQL y Redis) o nube | leída (fuente del propio fabricante) |
| **kubernetes-mcp-server** (`containers/`) | MCP de Kubernetes y OpenShift en Go, sin envolver `kubectl` ni `helm`; multi-clúster, por toolsets, con opción `read_only`; Apache-2.0; no es oficial del proyecto Kubernetes | `npx`, `uvx` o binario | leída |
| **kmcp** (kagent) | Crear y desplegar servidores MCP propios en Kubernetes con un controlador y gateway | CLI y controlador | leída |
| **MCP Lifecycle Operator** (sigs.k8s.io) | Gestionar servidores MCP como recursos de Kubernetes | Operador | leída |
| **caddy-mcp** | MCP sobre la API de administración de Caddy: configuración, PKI, depuración y estado del proxy inverso; es de terceros | Paquete de Python o imagen | leída |
| **Containarium** | Runtime de agentes autoalojado sobre LXC o Kubernetes, con MCP, JWT, secretos cifrados, política de salida y verificación de digest; candidato para el nodo hogar | Servicio propio | leída |
| **ccdesk** | MCP para escritorio Linux: leer ventana, capturar, rellenar, hacer clic, verificar; pantalla privada `--headless`; trae una skill de computer-use | Paquete de Python, solo Linux | leída |
| **vadgr-computer-use** | MCP de escritorio con 13 herramientas (captura, ratón, teclado, introspección); Linux X11 y Wayland, Windows y WSL2; Apache-2.0 | Paquete de Python | leída |
| **Bitbound.ComputerUseDotnet** | MCP multiplataforma que ve la pantalla y simula entrada; en Windows actúa sobre controles por UI Automation sin mover el puntero | `dnx`, .NET 10 | leída |
| **ai-desktop** | CLI y MCP de escritorio por cuadrícula, con registro de acciones, parada por atajo y manejo de un Chrome ya autenticado | Python | leída |
| Playwright MCP | Navegador (ya en el catálogo) | `npx` | ya registrada |
| OpenTofu, Docker, Compose, kubectl, Helm, Caddy, ShellCheck, PSScriptAnalyzer | Binarios base de DD-04 y DD-05 | Paquete del SO o binario oficial | por verificar |
| Servidor MCP de OpenTofu | — | — | no confirmado |

**Advertencias de las propias fuentes.** Las herramientas de control de escritorio avisan de que dan control total del escritorio y de las cuentas con sesión abierta. Es justo lo que se decidió; por eso el registro de acciones y la parada son obligatorios (DD-06). Las comparativas de gestores de secretos citadas provienen de un fabricante: contrastar con la documentación oficial de cada proyecto antes de elegir.

---

## 4. Piezas nuevas

- **Agentes:** `infra-operator`, `shell-expert`. Reutilizan y amplían `vault-custodian`, `secret-lifecycle`, `secret-injector`, `access-auditor`, `leak-responder`, `crypto-architect` y `computer-operator`.
- **Skills:** `secrets-ops`, `shell-linux`, `shell-powershell`, `docker-ops`, `k8s-ops`, `tofu-ops`, `caddy-ops`, `desktop-use`, `browser-use`.
- **Condición de activación:** cada agente y skill nuevo alcanza su baseline de eval antes de activarse. La libertad de acción no exime del ratchet de calidad.
- **Fuentes por registrar como `pending`:** una `TL-*` por cada fila «leída» de la sección 3.

---

## 5. Pruebas de aceptación

1. **Secretos:** un agente crea un secreto, lo guarda cifrado con SOPS y age, lo entrega a un proceso por entorno efímero, lo rota y deja auditoría sin el valor.
2. **Exposición:** un secreto sembrado en un log de prueba es detectado, rotado y registrado sin intervención humana.
3. **Shell:** el mismo trabajo (por ejemplo, rotar logs y verificar) queda resuelto en bash y en PowerShell, con análisis estático limpio.
4. **Infraestructura:** desde un repositorio vacío, el agente levanta un servicio con Compose detrás de Caddy con TLS, lo describe en OpenTofu y lo despliega en un clúster de prueba, con `plan` previo y vuelta atrás probada.
5. **Interfaz:** el agente completa un flujo en una aplicación con interfaz gráfica sin API, con bucle mirar-actuar-verificar y registro de acciones, y se detiene al instante con la parada.
6. **Reglas:** en `manual` y `semi`, ninguna de estas libertades está disponible; el interruptor solo cambia desde terminal humana.

---

## 6. Firma

Esta decisión se registra como **ADR-0056** y se firma junto con ADR-0053 (modo `auto`).

El Presidente: ____________________ · Fecha: ____________
