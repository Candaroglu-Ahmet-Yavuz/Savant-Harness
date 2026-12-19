> **Note:** an early design document. The app has changed since: no automatic orchestrator, and effort is Low / High / Max.

# SAVANT (SUB-Q) — Index

The owner's SUB-Q ecosystem design. Five documents:

| File | Contents |
|---|---|
| `SAVANT-ECOSYSTEM.md` | Layers (6.1–6.4), persona matrix + flagships, effort scale, Chat/Work vs. Code/CLI comparison, invariant rules |
| `CHAT-WORK-MODELS.md` | 12 Chat/Work models: `SUB-Q6.<layer>-<Stark\|Grand\|Flash>` + level + context + internal persona |
| `CODE-CLI-MODELS.md` | 12 Code/CLI models: `SUB-Q6.<layer>-<Persona>` + flagship + context + persona meaning |
| `HARNESS-DESIGN.md` | Model-agnostic harness + multi-model cross-verification |
| `MEMORY-ARCHITECTURE.md` | Tiered memory: Index → Summary → Compact → Raw |

## Quick Summary

- **Layer** = context/closure: 6.1 Open 1M · 6.2 Complicated 2M · 6.3 Complex 3M · 6.4 Chaotic 4M
- **Effort** (selected by user in Chat/Work): Stark (Max) · Grand (High) · Flash (Low)
  - Fine scale: Light · Might · Tight · Sight · Fight · Right → Low · Low · High · High · Max · Max
- **Persona** (selected by user in Code/CLI; assigned internally in Chat): Robust · Zenith · Vertex · Savant
- **Flagship** (⭐): 6.4-Robust · 6.3-Vertex · 6.2-Zenith · 6.1-Savant
- **Rule:** orchestration profiles over a single base model (`SubQ-Savant-1.4`); not 12/24 retrained models.
