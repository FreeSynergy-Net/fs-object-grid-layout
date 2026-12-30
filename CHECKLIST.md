# Checklist

- [ ] 30.12. First release: the tag 0.1.0 needs `fs-core-objects` 0.11.0 in the index (the patch file `.fs/ci-patch.toml` names its pushed head until then and is NOT a landing head).
- [ ] 30.12. The settings module (`fs-settings-layout`) and the compositor switch to this crate in ONE wave with the component crate (the compositor keeps `apply` and the key of a description; the settings module drops its own key function).
