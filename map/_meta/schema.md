# schema: card types and fields

Node types (closed): `object`, `process`. File names are kebab-case slugs.

| Field | Values |
|---|---|
| `type` | `object` \| `process` |
| `cluster` | `ui` \| `bridge` \| `engine` \| `fork-identity` \| `vendored` |
| `universe` | `live` \| `leftover` \| `ghost` |
| `status` | `stub` \| `verified` \| `stale` |
| `entity` | repo-relative path of the owning file or folder |
| `description` | one line; `index.py` shows it |
| `verified` | `YYYY-MM-DD @ <commit>`; required when `status: verified` |

`verified` needs a date, a commit and `path:line` citations. A card whose cited code has moved is `stale`, not deleted.
