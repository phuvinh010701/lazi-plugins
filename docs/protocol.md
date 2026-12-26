# Lazi plugin protocol, version 1

## Transport

- Lazi starts the executable without arguments, in the data folder of the plugin. The environment has only `HOME`, `PATH`, `LANG`, `TMPDIR`, `HTTP_PROXY`, `HTTPS_PROXY` and `NO_PROXY`.
- Messages are [JSON-RPC 2.0](https://www.jsonrpc.org/specification) in UTF-8, one per line, at most 8 MiB. No batches.
- Only Lazi sends requests, several at a time if it needs to. Answers may come in any order. The plugin sends answers and notifications.
- Ignore fields you do not know. Answer an unknown method with error `-32601`.
- When Lazi closes stdin, exit within 2 seconds.

## plugin.json

```json
{
  "id": "mezon",
  "name": "Mezon",
  "description": "Notifications and commands in Mezon",
  "version": "1.0.0",
  "protocol": 1,
  "capabilities": ["channel"],
  "hosts": ["*.mezon.ai"]
}
```

| Field | Rule |
|---|---|
| `id` | `[a-z][a-z0-9-]{1,31}`, the same in every version; not `dev` |
| `name` | at most 40 characters |
| `description` | at most 80 characters |
| `version` | `X.Y.Z`, digits only |
| `protocol` | `1` |
| `capabilities` | `["channel"]` |
| `hosts` | the hosts it connects to, for the reviewer; Lazi does not enforce it |

## Methods

`account` is `{ "values", "secret" }`: `values` has the saved text fields by id, all strings, and `secret` the token. Set shorter time limits for your own network calls and answer with an error before Lazi gives up.

| Method | `params` | `result` | Limit |
|---|---|---|---|
| `initialize` | `{ protocol, laziVersion, locale }` | `{ manifest, fields: [Field] }` | 5 s |
| `account.check` | `{ account }` | `{ values }`, cleaned up for saving | 30 s |
| `channel.connect` | `{ account, targets: [Target] }` | `{}`, at once | 5 s |
| `channel.targets` | `{ group: null }` | `{ groups: [{ id, label }] }` | 30 s |
| `channel.targets` | `{ group: id }` | `{ targets: [{ id, label, indent, private }] }` | 30 s |
| `channel.send` | `{ target: Target, replyRef, text, boldEnd }` | `{}` | 20 s |

- **`initialize`**: `manifest` is the content of `plugin.json`. `locale` is `en` or `vi`; use it for labels and errors.
- **`Field`**: `{ id, type, label }`, and optionally `identity`, `placeholder`, `help` and `link: { label, url }` with an https URL. `type` is `text` or `secret`. Exactly one field is `secret`. Exactly one is a `text` with `"identity": true`: it says which bot this is, such as a bot ID.
- **`account.check`**: sign in with these values. Lazi saves them only when this succeeds.
- **`channel.connect`**: start connecting and answer; report the rest with `channel.state`. `targets` are the places Lazi sends to, in case the service wants you to join them. A second call only replaces `targets`.
- **`channel.targets`**: the places the bot can send to, in two steps, such as server and then channel. `indent` puts a target under the one before it, as a thread under its channel. `private` says that not everybody of the group can read it.
- **`Target`**: `{ "dm": chatId }` with a `chatId` of `channel.message`, or `{ "id": id }` with an id of `channel.targets`. You make both: at most 512 characters, the same in every version.
- **`channel.send`**: `replyRef` is the one of the message that this answers, or `null`. The first `boldEnd` Unicode characters of `text` are bold.

## Notifications

| Method | `params` |
|---|---|
| `channel.state` | `{ state, retryAt, error }`: `state` is `connecting`, `connected`, `reconnecting` or `failed`; `retryAt` is in Unix milliseconds or `null`; `error` is as `error.data` below or `null` |
| `channel.message` | `{ id, chatId, direct, senderId, senderName, text, replyRef }` |

- Send only new messages: no edits, no deletions, none of the bot itself.
- `chatId`, `senderId` and `direct` must come from the server of the service. Lazi decides with them whose commands to run.
- `direct` is true only for a chat of one person with the bot.
- `replyRef` is any text of at most 32 KiB that lets you answer this message later, also after a restart.

## Errors

An error has `data`: `{ code, message, hint, field, retryable, retryAfterSecs }`.

- `code`: `[A-Z][A-Z0-9_]{2,47}`, for logs.
- `message` (at most 200 characters) and `hint` (at most 300) are shown to the user. Without a secret in them.
- `field`: the id of the field that is wrong, or `null`.
- `retryable`: the same request may work later. `retryAfterSecs`: when, or `null`.
