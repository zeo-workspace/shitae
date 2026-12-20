# An AI agent that draws in Shitae

Proposed 2026-12-19, not approved and not built. `12-studio-agent.png` in [`mockups/`](mockups/)
shows it.

**One vocabulary.** A piece has one name and one icon everywhere: the palette, the layers, the list
of an agent's steps and the agent's tools. If a person finds a piece by looking, an agent finds it by
name, and each can follow what the other did.

**The same edits.** A click in the editor already becomes an `EditCommand` (`Insert`, `Move`,
`SetStyle`, `Delete`…), checked against the document and undoable. The MCP server (MCP is the
protocol agents use to call tools) would send those same commands, so an agent cannot write an
invalid design, and gets the refusal in words.

| Tool | What it does | Built on |
|---|---|---|
| `pieces` | the palette: names and what each accepts | new |
| `read` | a screen as a short outline with ids, or only what the person selected | the document |
| `edit` | a list of add, change, move, remove; all of it or none | `EditCommand` |
| `data` | the screen's data and its examples | `AddProp`, fixtures |
| `picture` | a PNG of a screen with one example | the States gallery's drawing |
| `rust` | the generated code of a screen | `shitae-gen` |

Six tools, so that the agent reads little before it starts. `edit` takes a list, so a whole window is
one call, not twenty.

**The person decides.** What the agent draws is marked in red pencil, listed step by step, and stays
a proposal until Keep. Undo works on one step or on all.

**What must exist first**

- Buttons, fields, switches and the other controls as pieces. Today the document has row, column,
  box, text and Rust component; plain GPUI has no ready controls, so each needs drawing or a kit.
- Several screens in one design, and links between them.
- A way to group edits, so that one agent call is one undo.
- A local connection only, opened by the person: nothing listens on the network.
