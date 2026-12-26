# lazi-plugins

The plugins of Lazi, a macOS app for coding agents: the catalog that Lazi reads, and what you need to write a plugin.

| Plugin | Code |
|---|---|
| Mezon | [lazi-plugin-mezon](https://github.com/phuvinh010701/lazi-plugin-mezon) |

- [Write a plugin](docs/writing-a-plugin.md)
- [Protocol](docs/protocol.md)
- [Example](examples/notebook): one Python file that needs no service

## The catalog

Lazi reads `catalog.json` and its signature `catalog.json.sig` from the latest release of this repository, only while Settings › Integrations is open. It installs a plugin only when the signature fits `catalog.pub`, whose key is built into Lazi, and the program has the size and SHA-256 of the catalog.

## Publish

For the maintainer, on a Mac with Rust and `gh`.

- **Once:** `cargo run --release --manifest-path tool/Cargo.toml -- key` makes the signing key in the login Keychain and writes `catalog.pub`. Keep a backup of the Keychain item (service `lazi-plugins`, account `signing-key`): without the key, installed copies of Lazi accept no new catalog.
- **For each new version of a plugin**, after reading its code at the tag:

  ```sh
  gh release download v1.0.0 --repo phuvinh010701/lazi-plugin-mezon --dir /tmp/mezon
  cargo run --release --manifest-path tool/Cargo.toml -- entry <its plugin.json> \
    https://github.com/phuvinh010701/lazi-plugin-mezon/releases/download/v1.0.0 /tmp/mezon
  ```

  This writes `plugins/mezon.json`. Commit it, then run `./publish.sh`. It signs the catalog, shows it and asks before it publishes.

To take a plugin out of the catalog, delete its file in `plugins/` and publish. Copies that are already installed keep working.

## License

[Apache-2.0](LICENSE)
