# Write a plugin

A plugin is a program that Lazi runs as its own process. They exchange JSON messages over stdin and stdout, so any language works, and you do not need the source of Lazi.

For now there is one kind of plugin: a messaging channel. It connects one bot account of a service such as Slack or Telegram. Lazi uses it to send its notifications, and to take commands from the owner of the app. Plugins cannot add pages, tasks, inbox sources or agents.

Lazi does everything that is not about the service: the settings page, pairing with the owner, the text of the messages, the queue, the commands and their limits, and storage.

## Steps

1. Copy [examples/notebook](../examples/notebook). It answers every method in one Python file.
2. Edit `plugin.json`. Choose the `id` with care: it can never change.
3. Answer the five methods of the [protocol](protocol.md#methods), and send `channel.state` and `channel.message`.
4. In Lazi, open Settings › Integrations, click "Add from folder" and choose the folder that has `plugin.json` and the executable `plugin`.
5. Build again and Lazi uses the new file the next time it starts the plugin: turn "Connect" off and on.

A plugin from a folder has "(from folder)" after its name. Its account and data are separate from those of the published version and are deleted when you remove it.

To try the example, add its folder, connect it with any name and a password of 4 characters or more, and click "Get pairing code". Then append the code as a line to `inbox.txt` in its data folder, `~/Library/Application Support/dev.lazi.app/plugin-data/dev:notebook`. What Lazi sends is in `sent.txt` there.

## Rules

- **Trust.** Lazi runs commands of the paired owner, so `chatId`, `senderId` and `direct` must come from what the server of the service says about a message, never from anything the sender can fill in. A plugin that cannot do that must not send `channel.message`.
- **Secret.** The token arrives in `account.secret`. Keep it in memory, send it only to the service, and never put it in an error or a file.
- **Only protocol messages on stdout.** Lazi ends a plugin that writes anything else. stderr is thrown away.
- **Stop.** Exit within 2 seconds after stdin closes.
- **Connection.** Reconnect on your own and report it with `channel.state`. When the process ends, Lazi starts it again after 5, 30, 120 and then every 600 seconds.

## Publish

Lazi installs only what is in the signed catalog of this repository. A plugin runs with all the rights of the user, so each version is read before it is signed.

1. Put the code in a public repository of your own, with a license.
2. Make a release with tag `vX.Y.Z`, the `version` of `plugin.json`. Attach one gzip file per system, each with only the executable in it: `<id>-<version>-<os>-<arch>.gz`. `<os>` is `macos` or `linux`, `<arch>` is `aarch64` or `x86_64`; leave out what you do not support. Build them in public CI from the tag, as the [workflow of the Mezon plugin](https://github.com/phuvinh010701/lazi-plugin-mezon/blob/main/.github/workflows/release.yml) does.
   - Linux: at most glibc 2.34.
   - macOS on Apple silicon: the program needs at least an ad-hoc code signature. The linker of Xcode adds it.
   - The program must be one file. A script works only if its interpreter is on the user's machine.
3. Open an issue here with the link to the release, what the plugin connects to, and how the service proves who sent a message.

A new version is published the same way. Users then see "Update".
