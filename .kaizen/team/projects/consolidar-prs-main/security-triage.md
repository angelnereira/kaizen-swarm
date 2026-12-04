# Dictamen de seguridad — PR #1 `kaizen/equipo-arquitectura-copilot` @ `98b91af`

- **Agente:** `security` (Seguridad y Auditoría)
- **Fecha:** 2026-11-24
- **Alcance:** SOLO LECTURA + este dictamen. Sin push, sin merge, sin cambio de rama, sin `git checkout`. No se ejecutó `env`/`printenv` ni se leyó `.env`, claves ni credenciales.
- **Veto:** **BLOCK**

> Nota S-12: en ningún momento se copió, imprimió ni adivinó el valor del secreto. Solo se manipularon metadatos (ruta, número de línea, nombre de clave, longitud y formas enmascaradas letra→`x`, dígito→`9`). Tampoco se accedió al dashboard de GitGuardian (requiere credenciales).

## Observación

El check **GitGuardian Security Checks** del PR #1 está en `FAILURE` con el mensaje `1 secret uncovered!`. La causa es un **valor por defecto literal de contraseñaAdministrador de Grafana en `docker-compose.yml`**, detectado por el detector **`Generic Password`** en el commit `ab9fd0e` (ancestro del HEAD del PR, aún presente en `98b91af`). El hallazgo **no es un falso positivo de ruta**: la línea usa `${VAR:-<literal>}`, es decir, cae a un valor escrito en el repositorio cuando la variable de entorno no está definida.

Además, **todos los gates `kaizen-*` del PR #1 están en `FAILURE`** (`audit`, `content-policy`, `ratchet`, `framework`, `secrets-and-silence`, `descriptor-closing`), de forma independiente al hallazgo de GitGuardian.

## Evidencia

### 1. Estado de checks en `98b91af` (campos seguros)

```bash
gh api 'repos/{owner}/{repo}/commits/98b91af/check-runs' --paginate \
  --jq '.check_runs[] | "\(.name) | status=\(.status) | conclusion=\(.conclusion) | app=\(.app.slug)"'
```

```
metrics                      | status=completed | conclusion=skipped  | app=github-actions
full-history                 | status=completed | conclusion=skipped  | app=github-actions
audit                        | status=completed | conclusion=failure  | app=github-actions
content-policy               | status=completed | conclusion=failure  | app=github-actions
ratchet                      | status=completed | conclusion=failure  | app=github-actions
framework                    | status=completed | conclusion=failure  | app=github-actions
secrets-and-silence          | status=completed | conclusion=failure  | app=github-actions
descriptor-closing           | status=completed | conclusion=failure  | app=github-actions
GitGuardian Security Checks  | status=completed | conclusion=failure  | app=gitguardian
```

### 2. Salida del check de GitGuardian (resumen y tabla, sin valores)

```bash
gh api 'repos/{owner}/{repo}/commits/98b91af/check-runs' --paginate \
  --jq '.check_runs[] | select(.name=="GitGuardian Security Checks") | {title: .output.title, summary: .output.summary}'
```

```
TITLE: 1 secret uncovered!
SUMMARY: #### 1 secret were uncovered from the scan of 29 commits in your pull request. ❌
DETAILS_URL: https://dashboard.gitguardian.com   (no accedido: requiere credenciales)
```

Extracción de la tabla del `output.text` mediante grupos de captura y enmascaramiento (solo longitudes/forma, nunca contenido):

```
L8  (cabecera, 6 celdas): largos = 14, 18, 6, 6, 8, 0
L10 (única fila de hallazgo):
  celda1: largo=102  forma=[99999999](https://dashboard.gitguardian.com/.../incidents/40863703?...)
  celda2: largo=9    forma=xxxxxxxxx                       (autor / commits)
  celda3: largo=16   forma=xxxxxxx xxxxxxxx                (coincide con "Generic Password": 7+1+8)
  celda4: largo=40   forma=xx9xx9x9xxx9xxx9x999999x99xx999999xx9x9x  (identificador/huella del hallazgo)
  celda5: largo=18   forma=xxxxxx-xxxxxxx.xxx              (coincide con "docker-compose.yml": 6+1+7+1+3)
  celda6: largo=180  enlace de remediación del dashboard    (no seguido)
```

El `output.text` también contiene enlaces a la documentación del detector `detectors/generics/generic_password` y al incidente `40863703`.

### 3. Confirmación local sobre el ref del PR (valores nunca impresos)

```bash
git show ab9fd0e:docker-compose.yml | python3  # solo clave, longitud y forma enmascarada
```

```
linea 42: clave=[GF_SECURITY_ADMIN_PASSWORD]
  tiene_valor_default=True
  largo_valor_default=12 caracteres
  forma enmascarada: ${GF_SECURITY_ADMIN_PASSWORD:-xxxxxx-xxxxx}
  no empieza con: changeme | change | secret | admin | password | default | example | placeholder | test | dummy | grafana
  es_referencia_entorno=True   (el literal está tras `:-`, por tanto se usa si la variable falta)
```

```bash
git merge-base --is-ancestor ab9fd0e 98b91af   # -> SI
git show 98b91af:docker-compose.yml             # -> clave y longitud idénticas: presente en el HEAD
```

Otros archivos del commit revisionados y descartados como origen del hallazgo:

- `scripts/kaizen-docker:4` → forma `xxxx="$(xx "$(xxxxxxx "$9")/.." && xxx)"` = asignación de ruta, **no secreto**.
- `docs/kaizen/adr/…:11` → mención en prosa ("sin secretos en el repo"), **falso positivo**.
- `.kaizen/finops/token-ledger.jsonl`, `observability/prometheus-container.yml` → sin literales sensibles nuevos.
- Escaneo global de patrones conocidos (`ghp_`, `github_pat_`, `AKIA`, `sk-`, `PRIVATE KEY`) sobre `98b91af` → **sin coincidencias**.

### 4. Nota de discrepancia menor (no bloqueante)

GitGuardian informa 29 commits escaneados; `git rev-list --count origin/main..98b91af` devuelve 12. La base de comparación del PR en GitHub puede diferir de `origin/main` local. No afecta al hallazgo: el archivo y la línea se verifican directamente en el HEAD del PR.

## Impacto

- **S-1 / S-3 / S-6:** hay un valor de credencial escrito en un archivo versionado y con valor por defecto activo. Aun si fuera un placeholder intencional, viola S-3 (sin hardcoding) y S-6 (sin credenciales por defecto).
- **S-12:** un secreto detectado en un repositorio público debe tratarse como **comprometido**. No basta con borrar la línea: requiere rotación por un humano y limpieza de historial. El valor ya estaría expuesto en los 29 commits del PR.
- **S-10 / K-11:** un escáner que falla es **FALLO**, nunca aprobado. No hay supresión (`nosec`, `skip`, `|| true`) que lo autorice; no se encontró ninguna en la misma línea con referencia a issue.
- **S-14:** severidad **HIGH** (credencial en código + gates de seguridad en rojo) → bloquea la fusión.
- **No verificado (unknown):** no se pudo determinar, sin leer el valor (S-12 lo prohíbe) ni el dashboard (requiere credenciales), si el literal es una credencial real en uso o un placeholder deliberado. Esa incertidumbre **no cambia el veto**: el checker está en rojo y S-10/K-11 bloquean de todas formas.
- PR #3 y #4 tienen este check en SUCCESS; el problema es exclusivo de PR #1 (y #1/#5 comparten los gates kaizen en FAILURE).

## Propuesta

1. **No fusionar PR #1** hasta que GitGuardian y los seis gates kaizen estén en verde.
2. Humano responsable (El Presidente o delegado) debe: rotar la credencial afectada, sustituir el default por una variable obligatoria validada al arranque (sin `:-<literal>`, o con placeholder evidente `change-me` documentado), y decidir si se reescribe el historial del PR antes de reabrirlo.
3. Corregir por separado los seis gates kaizen en FAILURE (`audit`, `content-policy`, `ratchet`, `framework`, `secrets-and-silence`, `descriptor-closing`) con evidencia reproducible; no silenciarlos (S-10).
4. **Crear outbox S-11** (lo indica este dictamen; **no lo crea este agente**):
   - `kind: security`, título: `Secreto detectado por GitGuardian en docker-compose.yml (PR #1)`, fingerprint estable sugerido: `gg-generic-password-docker-compose-ab9fd0e`. Incluir solo metadatos de este dictamen, **nunca el valor**.
   - `kind: failure` para los seis gates kaizen en FAILURE del PR #1, si el orquestador los trata como hallazgos separados.
5. Tras la remediación, repetir el escaneo y verificar que el KPI "0 secretos y 0 supresiones sin issue" vuelve a verde (L-9).

## Veto

**BLOCK** — El PR #1 **no puede fusionarse**.

Base del veto: (a) GitGuardian en `FAILURE` con 1 secreto confirmado en `docker-compose.yml:42` vía detector `Generic Password` en el commit `ab9fd0e`, presente en el HEAD; (b) seis gates kaizen en `FAILURE`; (c) S-10/K-11: escáner en rojo nunca aprueba; (d) S-12: requiere rotación humana antes de cualquier fusión. No se invoca "unknown" para el veto: la causa está determinada; solo queda como `unknown` la calificación real-vs-placeholder del literal, que no altera el bloqueo.

## Pregunta concreta

¿El Presidente autoriza la rotación de la credencial y la reescritura de historial del PR #1 antes de reintentar, y quién ejecuta la rotación? Mientras tanto, el veto `security` permanece activo.
