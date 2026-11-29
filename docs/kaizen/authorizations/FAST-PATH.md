# Fast-path de autorización por lote — procedimiento

Rige bajo **ADR-0036**. Una autorización explícita de El Presidente puede cubrir un bloque de
comandos acotado y caducable. **Esto no desactiva ningún gate**: `kaizen check`, `tests/run.sh`,
`gitleaks`, `kaizen-security` y los vetos siguen aplicando igual.

## Qué resuelve y qué no

| Sí resuelve | No resuelve |
| --- | --- |
| Repetir la misma autorización para cada comando de un bloque ya aprobado | Evitar que un gate en rojo se corrija solo |
| Saber qué autorización cubrió cada operación (`id` + hash) | Saltar pruebas, hooks o escáneres |
| Caducar y revocar un permiso en un solo lugar | Eludir L-3/L-4: cumplimiento, dinero, datos, seguridad y rutas protegidas |

## Formato del registro

`docs/kaizen/authorizations/records/<id>.json`, versionado y auditable:

| Campo | Significado |
| --- | --- |
| `id` | Identificador del lote (kebab-case) |
| `autorizado_por` | Siempre `El Presidente` |
| `alcance` | Lista de prefijos de comando permitidos |
| `motivo` / `evidencia` | Por qué se dio y qué mensaje/sesión la originó |
| `emitido` / `expira` | UTC ISO 8601; caducidad por defecto 30 días |
| `estado` | `active` o `revoked` |
| `record_sha256` | Hash del registro antes de insertar el propio hash |

## Uso

```bash
# Crear lote (solo con autorización explícita del dueño)
bash contrib/fastpath/kaizen-authorize.sh create \
  --id ciac-2026-11 --scope "git commit,git push -u origin kaizen/,scripts/kaizen-org ,scripts/kaizen-team ,bash tests/run.sh" \
  --days 30 --reason "Entrega CIAC autorizada" \
  --evidence "El Presidente, 2026-11-29: procede documenta e implementa"

#Decidir si un comando está cubierto (NO lo ejecuta)
bash contrib/fastpath/kaizen-authorize.sh check "git push -u origin kaizen/ejemplo"   # ALLOW
bash contrib/fastpath/kaizen-authorize.sh check "git push origin main"               # DENY

bash contrib/fastpath/kaizen-authorize.sh list
bash contrib/fastpath/kaizen-authorize.sh revoke ciac-2026-11 --reason "fin del trabajo"
```

## Denegación incondicional

Ningún lote puede habilitar: `git push` a `main`, `--no-verify`, `rm -rf`, lectura de `.env`, ni
modificación de `.kaizen/security/*`. `check` los rechaza antes de mirar los registros.

## Reglas de operación

1. Si `check` devuelve `DENY`, se pide autorización específica; **nunca** se asume permiso.
2. Si un gate está rojo, se corrige la causa raíz y se reporta por outbox S-11 (ADR-0034).
3. Un lote caduca solo: pasado `expira`, `check` devuelve `DENY`.
4. El Presidente puede revocar en cualquier momento; la revocación queda registrada.
5. Ningún agente crea ni amplía un lote por sí mismo: `create` solo se usa con autorización
   explícita y deja constancia de la evidencia.

## Verificación de este procedimiento

```bash
bash contrib/fastpath/kaizen-authorize.sh list
bash contrib/fastpath/kaizen-authorize.sh check "git push origin main"   # DENY esperado
bash contrib/fastpath/kaizen-authorize.sh check "git commit -m prueba"  # ALLOW si hay lote activo
bash tests/run.sh
scripts/kaizen check
```
