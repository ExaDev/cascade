# Storing content with peers

Peers can keep encrypted copies of each other's files, so that a file is still there when a machine is not. The peer that stores a copy cannot read it. The same store publishes files that anyone you trust may read, such as public model weights, which are fetched by hash and checked.

This is not a synced folder. A stored content is a fixed sequence of bytes with a name that is the hash of what is stored. It never changes: a new version is another content. Do not let a peer have the only copy of anything that matters.

## Offering space

Nothing is stored for anybody until you offer it. Trusting a peer, or sharing a folder with it, is no offer.

```
cascade store offer OWNER-AAAA 200GB
cascade store status
```

The cap is what the peer's content may take on your disk, counted in whole 4 KiB blocks. All the space a content needs is set aside when the peer begins it, so contents that arrive at once cannot go over the cap together. A list of who may read a content counts too, at 512 bytes a reader. Not counted are the few hundred bytes that each 512 KiB takes in the store's ledger, and the audit log.

A lower cap, or `cascade store withdraw`, stops the peer adding anything and removes nothing. `cascade store evict` removes a content.

An offer goes to a device id, and a node has one for each of its peer-to-peer folders. Offer space to the one that the peer stores with, which is that of the first peer-to-peer backend in its configuration (`cascade node-identity` prints it there).

## Storing

```
cascade store keep checkpoint.bin --on HOLDER-BBBB,HOLDER-CCCC,HOLDER-DDDD --copies 2
```

This encrypts the file, stores it with the first two peers of the list that take it, and prints its name. It fails when fewer took it, and says why. The copies that were made stay. The key is written to `store/kept.db` in the configuration directory and nowhere else: back that file up, since without it every copy is unreadable.

What a holder has is the ciphertext. It sees the size, when it is stored and read, and by whom. It is not told the file's name or the hash of what is in it, and storing the same file twice gives two names.

```
cascade store fetch <content> --out checkpoint.bin
cascade store repair <content> --on HOLDER-EEEE
cascade store forget <content>
```

`fetch` reads from the first holder that answers and checks every part against the name. A holder that sends anything else is asked for nothing more, and the next one is. `repair` counts the holders that answer and still have all of it, and makes the missing copies from one of them; the original file is not needed. Nothing runs it for you: run it when a holder is gone. A holder that finds a stored part damaged when it is read reports it as missing, and `repair` then replaces it.

`forget` asks every holder to remove its copy and destroys the key. That a holder removed anything cannot be proven, but without the key what it has cannot be read. If a holder is not reachable the key is kept so that you can ask again, unless you pass `--anyway`.

## Sharing one content

```
cascade store share <content> --with FRIEND-FFFF --out reference.json
```

This tells the holders that the friend may read that one content, and writes a file with its name, its key and the holders. Hand it over privately, since it holds the key. The friend reads the content with `cascade store fetch reference.json --out checkpoint.bin`, from holders that also trust the friend's device.

`cascade store unshare` stops the holders serving it. A peer that has had a key is assumed to keep it, so what it already read stays readable to it.

To a peer that may not read a content, the answer is the same as for one that is not there.

## Publishing

```
cascade store publish weights.safetensors
```

This prints the content's name. The file is not encrypted, and every device that this node trusts may read it, [restricted](directional-data-sharing.md#restricted-peers-closed-by-default) ones too. The store keeps its own copy. Another machine that publishes the same file has the same name for it, so a peer can fetch it from any of them:

```
cascade store fetch <content> --from HOLDER-BBBB,HOLDER-CCCC --out weights.safetensors
```

Only sealed content is stored for a peer: a holder refuses what says it is not.

## When a group removes a member

For a peer that is [linked to a group](directional-data-sharing.md#peers-of-a-wire-mesh-group-one-removal-ends-everything) every request asks whether the group admits it. Once it does not, what the peer stored is frozen from the next request on, over a connection that is already open too:

- The peer cannot read, add, share or remove anything.
- Those it shared content with cannot read it.
- The bytes stay. `cascade store status` says that they are frozen, and `cascade store evict` removes them only with `--frozen`.

It is frozen as well while the group's records are not known to be current. Nothing is deleted because of that, or after any time: a peer that is admitted again finds everything as it was. `cascade membership unlink` stops asking the group, which ends a freeze, so withdraw the offer first if the peer should store nothing more.

On the owner's side, a holder that its group does not admit is not counted, sent anything or read from, and `repair` makes its copy again elsewhere.

## How it is stored

A content is cut into chunks of 512 KiB, each named by its SHA-256. Pages list the names of the chunks, and a root lists the names of the pages, with the length and, for sealed content, a random salt. The content's name is the hash of the root. A holder needs nothing else to check each part it is sent and to know what the whole will take.

Chunks are sealed with AES-256-GCM. The key for a content is derived from its owner's key and the salt with HKDF-SHA256, so one key can seal many contents, and the nonce is the chunk's place and whether it is the last.

Peers use the store through the capabilities `store.begin`, `store.put`, `store.read`, `store.held`, `store.share`, `store.unshare` and `store.remove` over the [node protocol](node-protocol.md), so it works over every connection that proves a device, relayed ones included. They need the capability `store:use`, which cannot be granted: a peer has it when it has an offer, a content, or something it may read. Each call is in the audit log.

`crates/peer-store` holds all of it apart from those capabilities.

On disk, in `store/` in the configuration directory: `ledger.db` and `blobs/` are what the machine stores for others and publishes, and are created by the first offer or publication. `kept.db` is the record of what it stores with others.

## In another application

An application that has identities, rules and connections of its own can use the crate `cascade-peer-store` by itself. It then uses the store under those rules, with none of Cascade's grants, groups, relay, discovery or listeners: the crate opens no connection, and neither does anything it is built from. A test holds its dependencies to that, so there is nothing to turn off.

To store for others, make a `Service` with a directory and an `Admission`, and call it with the id of the peer that the application proved. The id is any text of ASCII letters and digits, so it can be a device's or a person's. Nothing is made on disk before the first `offer` or `publish`. The service asks the `Admission` at every request:

- `admits`: whether this peer may make a request now. When it says no, none of the methods that take a peer does anything.
- `stands`: whether what this owner stored is still open to those it shared it with. When it says no, that content is frozen. It is another question, because an owner that is switched off, or that may ask for nothing at this hour, has not been removed.

To store with others, make an `Owner` with a `Kept`, the file its record is in, and a `Peers`, which gives a `Holder` for each id that may be sent anything. `Owner` keeps, reads, repairs, shares and forgets contents as the commands above do.
