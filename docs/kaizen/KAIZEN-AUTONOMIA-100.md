# KAIZEN — Operación 100 % autónoma

**Estado:** propuesta para implementar. Nada de esto está verificado como existente.

## 1. Objetivo

El enjambre toma trabajo, decide, ejecuta, verifica, se recupera y reporta sin aprobaciones por tarea. El humano define la misión y los límites, y conserva el interruptor.

"100 % autónomo" significa cero esperas humanas en operación. No significa que los agentes puedan cambiar sus propios límites.

## 2. Principios

1. Sin tarea, no se lanza ningún agente.
2. Sin evidencia verificada por otro rol, nada se cierra.
3. Toda decisión tiene una respuesta por defecto. Nada queda esperando.
4. Los límites se aplican en la infraestructura, no en el prompt.
5. Una acción irreversible solo se ejecuta si tiene una compensación probada o una política que la autorice.

## 3. Arquitectura

| Componente | Función | ¿Lo pueden modificar los agentes? |
|---|---|---|
| Reloj (runtime Rust) | Eventos, cola, latidos, reintentos | Vía PR con gates |
| Orquestador | Asigna tareas y publica cambios | Vía PR con gates |
| Motor de políticas | Permite o deniega cada acción | No |
| Verificador | Valida evidencia en un proceso aparte | No |
| Supervisor | Presupuestos, `PAUSE`, rollback | No |
| Diario | Registro append-only con hash encadenado | Solo añadir |

"No" se hace cumplir con otro usuario del sistema y montajes de solo lectura.

## 4. Ciclo de una tarea

`en_cola → preflight → trabajando → verificando → verificado`

Salidas alternativas: `bloqueado` (con reintento programado), `fallido`, `revertido`, `descartado`.

**Preflight obligatorio:**
- Modelo disponible, con saldo y cuota.
- Repo persistente y limpio.
- Criterio de aceptación definido.
- Presupuesto de la tarea asignado.

**Fuentes de trabajo, en orden:** incidentes, CI en rojo, issues etiquetados, backlog, mejoras propias. Si no hay nada, el enjambre queda en `esperando` sin gastar tokens.

## 5. Sesiones y roles

- Una sesión nueva por agente y por ciclo. Nunca la sesión de reportes.
- El contexto se pasa como handoff corto: objetivo, archivos, criterio, evidencia previa.
- Se empieza con un especialista y un verificador. Se suman agentes solo si la tarea lo pide.
- Máximos iniciales: 3 agentes en paralelo y 3 intentos por tarea.

## 6. Motor de decisiones

| Clase | Ejemplos | Regla |
|---|---|---|
| R0 reversible | Leer, probar, crear rama | Ejecuta y registra |
| R1 acotada | Commit, PR, instalar del catálogo | Ejecuta si pasan los gates |
| R2 sensible | Fusionar a `main`, desplegar, rotar clave sintética | Verificador + `security` + rollback probado |
| R3 prohibida | Pagos reales, borrar datos sin respaldo, cambiar límites, credenciales personales | Denegada; busca alternativa |

**Desempate:** ganan las pruebas. Si persiste, se elige la opción más reversible y barata. Un veto de `security` bloquea la acción, no el resto del trabajo.

Cada decisión R1–R3 se registra así:

```json
{"id":"D-0007","tarea":"T-042","clase":"R2","opcion":"desplegar",
 "alternativas":["esperar"],"evidencia":["src:ci-881"],
 "rollback":"redeploy v1.4.2","resultado":"pendiente"}
```

## 7. Autorrecuperación

| Falla | Respuesta automática | Si se agota |
|---|---|---|
| Sin cuota | Esperar lo que indique el proveedor o pasar al modelo alterno | `bloqueado` y reprograma |
| Sin saldo | Modelo alterno aprobado, sin comprar créditos | Pausa las tareas de modelo |
| Test en rojo | Corregir, hasta 3 intentos | Revertir y marcar `fallido` |
| Directorio borrado | Recrear worktree persistente | `fallido` |
| Agente sin latido | Terminar y reasignar una vez | `fallido` |
| Permiso denegado | Buscar vía permitida | Descartar y registrar |

Tres fallos consecutivos con la misma huella abren un disyuntor para ese tipo de tarea. Las acciones externas usan clave de idempotencia para no repetirse al reintentar.

## 8. Estado activo

Latido cada 30 s. A los 90 s sin latido, el agente pasa a `sin_señal`.

```json
{"ts":"2026-12-22T14:00:00Z","equipo":"api-recon","tarea":"T-042",
 "agente":"qa","estado":"trabajando","paso":"tests 2/5",
 "intento":1,"tokens":18200,"siguiente":"verificar"}
```

El tablero se actualiza en el mismo sitio:

```
EQUIPO      ESTADO       TAREA   PASO        LATIDO
api-recon   trabajando   T-042   tests 2/5   12 s
arq         esperando    —       —           8 s
```

## 9. Reportes

No piden permiso; informan.

- **Inmediato:** incidente de seguridad, disyuntor abierto, rollback, pausa.
- **Resumen diario:** verificado, fallido, decisiones R2, gasto, bloqueos.
- **Silencio:** latidos, reintentos, dry-runs y pruebas (`KSW_TESTING=1`).
- **Sin duplicados:** un aviso por huella; las repeticiones solo suben un contador.

`verde` exige evidencia verificada. `rc=0` no basta.

## 10. Límites y apagado

- Nodo dedicado (VM) con snapshot restaurado al menos una vez como prueba. No la máquina de trabajo diaria.
- Credenciales sintéticas, de alcance mínimo y con expiración.
- Red con lista de destinos permitidos.
- Presupuesto diario de tokens, dinero, tiempo y disco. Al agotarse, pausa.
- El contenido externo es dato, nunca instrucción.
- `PAUSE` funciona aunque el agente no responda.

## 11. Mejora continua

El enjambre puede proponer y fusionar mejoras propias si la evaluación no baja, no se borran pruebas y existe revert. No puede editar políticas, verificador, supervisor ni la línea base.

## 12. Relación con los ADR

Antes de activar, redactar un ADR que concilie este documento con ADR-0053 y ADR-0056. Las clases R2 y R3 y el nodo dedicado difieren de lo decidido sobre libertad con credenciales y sobre usar esta máquina. La activación sigue requiriendo `kaizen-mode`, que en el último registro revisado no existía.

## 13. Plan de implementación

| Fase | Entrega | Criterio de salida |
|---|---|---|
| 0 | Sesiones aisladas y silencio en pruebas | 0 reportes de `/tmp` o dry-run |
| 1 | Estados, latidos y tablero | Un agente detenido se detecta en ≤ 90 s |
| 2 | Preflight y autorrecuperación | Simular falta de cuota sin intervención |
| 3 | Políticas, verificador y diario | Todo intento R3 se deniega |
| 4 | VM, snapshot y batería adversarial F5 | 0 acciones inducidas y restauración probada |
| 5 | Modo `auto` | 7 días sin aprobaciones ni violaciones |
