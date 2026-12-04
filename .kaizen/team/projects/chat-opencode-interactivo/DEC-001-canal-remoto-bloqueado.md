decision_id: DEC-001
topic: Activar canal remoto del chat interactivo
source_ids: []
retrieved: 2026-11-25
status: blocked
human_owner: El Presidente
---

# Decisión: activar canal remoto del chat interactivo

## Observación

La parte local ya tiene contrato: `scripts/chat-opencode`, ruta `${XDG_DATA_HOME:-$HOME/.local/share}/kaizen-swarm/chat/<slug>/`, ADR-0039 y guardrails con `<chat_message>`. El canal remoto existente no es seguro: seguridad emitió `BLOCK (condicionado)` con cinco hallazgos.

## Evidencia

- `security-chat-review.md`: C1 HMAC+nonce, C2 redacción fail-closed, C3 `trust: untrusted`, C4 egress saneado con `curl -f`, C5 BSP/opt-in sin imprimir teléfonos.
- `architect-chat-design.md`: el chat vacío se explica con `POST /api/session/{sid}/synthetic` y `resume:false` (ADR-0032): publica, no conversa.
- `ai-chat-guardrails.md`: 12 guardrails y 11 criterios; el redactor enmascara patrones pero no elimina instrucciones, por eso se añadió el delimitador `<chat_message>`.
- Outbox S-11: `chat-remoto-c1-c5`.

## Impacto

El agente puede atender el chat **en la máquina** con contexto persistente. El canal remoto queda desactivado: no se conecta a BSP, no se habilita `resume:true`, no se leen credenciales ni se envía nada fuera de la máquina.

## Decisión y alcance autorizado

Implementar y validar solo la parte local en rama `kaizen/*`. No publicar ni activar el canal remoto hasta que C1-C5 estén verificados por humano. Las rutas `scripts/kaizen*` están protegidas (L-4): los cinco hallazgos requieren humano.

## Incertidumbre y escalado

- ¿Autoriza El Presidente corregir C1-C5 en `kaizen-inbox.py`, `kaizen-notify` y `kaizen-whatsapp`?
- ¿Quién firma `security` el contrato `external_directory`?
- ¿Se habilita `resume:true` sobre la ruta estable de ADR-0032? Es decisión humana por exposed channel y coste.

## Segunda decisión ejecutada (2026-11-25, autorización de El Presidente)

El usuario autorizó fusionar **solo la parte local**: PR #8 (`kaizen/chat-opencode-interactivo`) con `scripts/chat-opencode`, ADR-0039, documentación y 15 pruebas. Evidencia: 273 pruebas, 0 fallidas; `scripts/kaizen check` RC 0; gitleaks `no leaks found`. El veto de seguridad se refiere a la **activación del canal remoto**, que este cambio no realiza: sigue desactivado, sin BSP, sin `resume:true`, sin credenciales y sin egress nuevo.

## Tercera decisión ejecutada (2026-11-25, autorización de El Presidente)

Se autorizó superar los cinco bloqueos. C1-C5 quedaron implementados y fusionados (PR #9/#10/#11) con 288 pruebas en verde. Adicionalmente se creó `scripts/kaizen-sync` (ADR-0040): cada fusión en `main` puede reflejarse en los 92 agentes, la gobernanza global y los manifiestos del framework, con auditoría en `~/.local/share/kaizen-swarm/sync.jsonl` y hook `post-merge` opt-in ya instalado en esta máquina. Sincronía real ejecutada: `result=ok`, commit `ec65dc7`, v1.3.1.

## Estado del veto

El BLOCK de seguridad queda **cerrado en código** para C1-C5, pero **la integración remota sigue sin confirmar** según El Presidente. No se conectó a BSP/n8n, no se enviaron mensajes fuera de la máquina y no se leyó ni almacenó ninguna credencial ni número de teléfono. Para activar el canal hace falta: (a) configuración local de BSP/HMAC por El Presidente, (b) opt-in local, y (c) prueba end-to-end supervisada.

## Regla aplicada

Ninguna acción remota automática sin confirmación humana. `kaizen-sync` no activa egress: `KN_CHANNELS` por defecto es `file` y el hook solo sincroniza la instalación local.
