# FSKit presenter

`cascade-presenter-fskit` presents a tree of the content store as a mounted volume on macOS, through Apple's FSKit and without a kernel extension. It is written in Rust throughout: the classes that FSKit calls are subclasses that the crate defines through `objc2`.

## What it presents

`FsKitPresenter` is a `StatePresenter` of `fabric-traits` with the kind `PosixFuse`, so it presents artefacts by the hash of their root, as `PosixFusePresenter` does on Linux. Quiescing a session unmounts the volume first and stores what a writable one holds afterwards, so no lease on a tree can move while the kernel still holds pages of it.

`policy::admit` decides which volumes may be presented. The host process asks it before it mounts, and the extension asks again before it serves:

| Volume | macOS before 26.0 | macOS 26.x | macOS 27.0 and later |
|---|---|---|---|
| Immutable snapshot | refused | mounted read-only | mounted read-only, with a read cache granted for each item |
| Changed by this mount alone | refused | mounted, and unmounted before its lease moves | mounted, with a write-through cache granted for each item |
| Changed by others too | refused | refused | refused |
| Workload needs advisory locks | refused | refused | refused |
| Workload needs an open or mapped file to stay coherent with other writers | refused | refused | refused |

The reasons lie in FSKit. Before macOS 26.0 it serves block devices only. It forwards no `fcntl(2)` or `flock(2)` lock on any version. A file system can neither flush nor invalidate what the kernel cached before macOS 27.0, which adds `FSVolumeDataCacheHandler`, and that covers whole items only. A volume that others change belongs on the NFSv4 presenter, and a workload that maps files shared with other writers in a Linux microVM.

`cascade start` mounts a volume that the engine changes as it syncs, so it does not use FSKit.

## How a mount works

1. The host process stages the files of the tree in `presented/<session>/content`, inside the container of an application group that it shares with the extension.
2. It runs `mount -F -t cascade cascade-tree://<snapshot|single-writer>/<session> <mount point>`.
3. macOS starts the extension and hands it an `FSGenericURLResource` with that URL. The URL carries no path, and the extension looks nowhere but in `presented`, so a URL that somebody else passes to `mount` cannot have it serve another directory.
4. The extension claims the tree with a lock on its directory: one writer, or any number of readers. It then serves the staged files itself, so no request goes through the host process.

When FSKit asks the extension to synchronise the volume, and when it is unmounted, the extension stores every changed file with `F_FULLFSYNC`.

A mount belongs to the system and outlives the host process. After a crash, quiescing the session unmounts the volume that is still there and stores what was written to it.

## The extension bundle

macOS runs a file system extension from a signed application bundle only. `cascade-fskit-bundle` writes one, with its property lists and entitlements, from the `cascade-fskit-extension` executable:

```bash
cargo build --release -p cascade-presenter-fskit
target/release/cascade-fskit-bundle org.example.cascade group.org.example.cascade \
    target/release/cascade-fskit-extension out
codesign --force --options runtime --sign "$IDENTITY" \
    --entitlements out/extension.entitlements \
    out/Cascade.app/Contents/Extensions/CascadeFileSystem.appex
codesign --force --options runtime --sign "$IDENTITY" out/Cascade.app
```

The entitlement `com.apple.developer.fskit.fsmodule` is restricted, so the extension needs a provisioning profile that grants it, in `Contents/embedded.provisionprofile` of the `.appex`. After the application is installed, the user turns the extension on in System Settings, under General, Login Items & Extensions, File System Extensions.

## References

- FSKit: https://developer.apple.com/documentation/fskit
- `FSVolumeDataCacheHandler.h` and `FSResource.h`, in the FSKit framework of the macOS SDK
