# Sagnir Container Image Policy

Status: policy

Container base images are supply-chain inputs.

Both image definitions must pin the same approved Rust builder and Debian
runtime by tag and digest. The Rust tag must match the stable toolchain. A
missing official build blocks the container gate; never silently use an
unpinned tag or an older compiler. Review any change to the base policy.

Before any Sagnir container image is release-published:

- fetch the current base image digest from the registry;
- review the base image update as a dependency change;
- update both `Containerfile` and `containers/Containerfile.cli` deliberately;
- run the rootless Podman smoke;
- record the image digest in release notes.

Both builders copy manifests, Cargo configuration and source from a filtered
context. Do not copy the checkout wholesale or send local `.saga/` state,
credentials or reports to a builder. Use a clean checkout for release builds.
Sagnir does not yet publish release images.

The local release smoke runs `skopeo inspect` against each approved tag and
compares the registry digest with both files before building. It requires
rootless Podman and uses a disposable, owner-only project for a dry run and
two initializations. The CLI has no network, a read-only container filesystem,
no added capabilities and only the disposable project mounted for writing.
An idempotent retry must preserve the format, identity and configuration.
