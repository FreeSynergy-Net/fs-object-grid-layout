# Checklist

- [ ] 30.12. First release: the tag 0.1.0 needs `fs-core-objects` 0.11.0 in the index (the patch file `.fs/ci-patch.toml` names its pushed head until then and is NOT a landing head).
- [ ] 30.12. The settings module (`fs-settings-layout`) and the compositor switch to this crate in ONE wave with the component crate (the compositor keeps `apply` and the key of a description; the settings module drops its own key function).
- [ ] 30.12. The check of the kind id of a key (`kind_id` in `key.rs`: dot-divided words of letters, digits, `-`, `_`, at most 128 characters) is a local check: `KindKey` of `fs-core-value` 0.4.0 does not fit (lower case only, 64 characters, `task`/`note.document`; a program kind id is mixed case as `net.freesynergy.Tasks`). When the core has ONE checked program kind id (define once), the key takes that type and the local check goes (card asked of the owner of `fs-core-value`).
