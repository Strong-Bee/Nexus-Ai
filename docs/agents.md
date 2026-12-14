# Custom AI Agents

The **Agents** page turns NEXUS AI Desktop into a platform where you can build
your own AI agents — each with a distinct **role / persona** — similar to custom
bots (Grok bots) or agent templates (n8n). Agents are persisted in the `agents`
SQLite table and can be selected as the chat "role".

## Data model

`src-tauri/migrations/0001_initial_schema.sql` defines the `agents` table:

| Column | Meaning |
|--------|---------|
| `id` | UUID |
| `name` | Display name |
| `mode` | `chat` \| `code` \| `research` \| `mcp` \| `file` \| `autonomous` |
| `description` | Short summary |
| `system_prompt` | The **role / persona** injected as the system message |
| `max_iterations` | Reasoning/tool step limit |
| `max_tokens` | Optional response cap |
| `temperature` | Sampling temperature |
| `permission` | `ask` \| `allow` \| `deny` (tool execution) |
| `tools` | Optional comma-separated allowed tool names |
| `enabled` | 0/1; disabled agents are hidden from the chat selector |

## Backend commands

`src-tauri/src/commands/agents.rs`:

- `create_agent(payload)` — validate mode/permission, insert, apply extended fields
- `list_agents()` — enabled first, then name
- `get_agent(id)`
- `update_agent(payload)` — partial update (dynamic SQL)
- `toggle_agent(id, enabled)`
- `delete_agent(id)`

Repository helpers live in `database/repo.rs` (`create_agent`, `update_agent`,
`set_agent_enabled`, `delete_agent`, ...).

## UI (`src/features/agents/`)

- **AgentsPage** — grid of agent cards + a slide-over **AgentEditor**.
  - Cards show name, mode badge, description, persona snippet, and actions
    (toggle, edit, delete, **Use in chat**).
  - **Start from a template** — one-click presets.
- **AgentEditor** — name, **avatar picker**, mode, description, role/system prompt,
  temperature, max tokens, max iterations, tool permission, allowed tools, enabled
  toggle. Includes inline **Quick role templates** that prefill the form.
- **presets.ts** — 9 ready-made roles (Code Reviewer, Debugger, Research
  Analyst, Creative Writer, Tutor, Data Analyst, Translator, DevOps/SRE, …).

## Avatars

Each agent can have an avatar icon chosen from the robot collection. The icons
are **native SVG vectors** in `public/agent-icons/<key>.svg` (22 icons: developer,
detective, scholar, king, ninja, doctor, artist, dj, gamer, analyst, builder,
librarian, student, explorer, scientist, guard, assistant, delivery, cat,
navigator, chef, wizard). Each is a clean, role-themed robot (accent color +
accessory), so they stay crisp at any size and add ~1 KB each.

- The avatar key is stored in the agent's `config` JSON column
  (`{"avatar":"developer"}`) via the `set_agent_avatar` command.
- The editor shows an avatar grid; the card renders the chosen icon.
- Preset agents are mapped to avatars by migration `0006_agent_avatars.sql`.

## Using agents in chat

- The **composer** gains a **Role** dropdown listing enabled agents.
- When an agent is selected and a real inference server is running,
  `chat_send` receives the agent's `system_prompt`; the backend prepends a
  `system` message to the request history before calling the model.

## Seeded presets

Migration `0005_seed_agents.sql` seeds five example agents
(`preset-general`, `preset-code-reviewer`, `preset-research`, `preset-writer`,
`preset-tutor`) so the page is useful immediately. They are ordinary rows —
editable and deletable like any custom agent.

## Virtual Office

`src/features/office/VirtualOffice.tsx` (nav: **Virtual Office**) renders a 2D
room where each enabled agent sits at a desk:

- A live indicator lights up an agent's desk while its response is being
  generated (`appStore.isGenerating` + `agentStore.selectedAgentId`), showing a
  pulsing ring, a scanning monitor and typing dots.
- Idle agents gently float.
- **Simulate activity** toggles a demo that rotates a "working" agent so you can
  preview the office without running inference.
- Clicking **Chat** on a desk selects that agent and opens the chat.

## Future (Phase 5)

The full agent execution engine (multi-step reasoning loop, tool selection and
execution with permissions, cancellation) will consume these agent definitions.