# Directional data sharing

Two people, two nodes, one shared folder. How much does each side see? Cascade gives you a precise answer per-peer, per-folder, with no new access-control system and no change to the default for anyone who has not configured anything.

---

## The model

Every folder relationship between two peers has two independent dimensions:

- **may-they-read** — whether we serve this peer our index (the file listings) and our blocks (the actual content). Data flows *out* from us to them.
- **may-they-write** — whether we accept this peer's index and blocks, merging their changes into our local state. Data flows *in* from them to us.

Each direction is a yes or no. The combinations give four postures:

| Posture | may-they-read | may-they-write | What it means |
|---------|---------------|----------------|---------------|
| read-only | yes | no | The peer mirrors your folder; they cannot change yours |
| write-only | no | yes | A drop or backup sink; they push to you, learn nothing of what you hold |
| read-write | yes | yes | Full bidirectional sync — the default for a trusted peer |
| no-share | no | no | Trusted for transport but no folder data exchanged |

The language is always from *your* node's point of view. A read-only share *you* grant to a friend means *they* can read from *you*.

---

## Two friends, one shared folder: a worked example

Alice and Bob each run a Cascade node. Alice's device id is `ALICE-XXXX`, Bob's is `BOB-YYYY`. They want to share `/work/photos` — Alice's photos, which Bob can look at but not modify.

**On Alice's node:**

```
cascade share add BOB-YYYY /work/photos --direction read-only
```

This writes a `data:read` grant: Bob may read Alice's index and blocks for `/work/photos`. Because no `data:write` grant exists for Bob over that folder, Bob cannot push changes back — the decision is made automatically from the grant set. Alice sees:

```
Granted data:read to BOB-YYYY over /work/photos (expires never) [grant 1]
Sharing posture for BOB-YYYY over /work/photos: read-only
```

Verify the current state at any time:

```
cascade share list /work/photos
```

```
Directional data shares:
  BOB-YYYY over /work/photos: read-only
```

**On Bob's node:** Bob does not need to run any command. His node syncs against Alice's. From his side the folder behaves like any other read-write peer — he can read and push changes — but any changes he pushes will be rejected by Alice's node (they go into Alice's receive quarantine, described below). If Bob wants the relationship to be symmetric — that is, Bob should also serve Alice read-only — Bob runs the mirror command on his own node.

**To give Bob write access later:**

```
cascade share add BOB-YYYY /work/photos --direction write-only
```

This adds a `data:write` grant. The posture for Bob over `/work/photos` is now read-write (both grants present).

**To make it time-limited** (for example, a collaborator with temporary access):

```
cascade share add BOB-YYYY /work/photos --direction read-only --expires 2026-12-31T00:00:00Z
```

When the grant expires, the read direction lapses. Because any data grant covering the folder opts the peer into explicit directional control, an expired `data:read` grant with no active replacement means Bob's read direction is denied — it does not silently revert to the full-trust default until all data grants for that peer and folder are gone.

**To revoke the share entirely:**

```
cascade share revoke BOB-YYYY /work/photos
```

```
Revoked 1 grant(s). The peer returns to the trusted-peer default (full sharing) once no data grant over the folder is left.
```

For someone who should be left with nothing instead, restrict the peer first: see [Restricted peers](#restricted-peers-closed-by-default).

To revoke only one direction:

```
cascade share revoke BOB-YYYY /work/photos --direction read-only
```

---

## The default: no configuration, no change

A trusted peer in your peer list with no directional share configured keeps the full read-write behaviour that exists today. The feature only ever narrows — you configure a `data:read` or `data:write` grant to *restrict* a peer to one direction. A node that never runs `cascade share` behaves exactly as before.

Revoking the last data grant for a peer and folder returns them to this default. The peer is trusted for transport; both directions are open again.

---

## Restricted peers: closed by default

The default suits your own devices and people you share everything with. It is the wrong way round for a guest, whose access has to end when its grant does. Restrict such a peer, before you trust its device:

```
cascade share restrict GUEST-ZZZZ
cascade share add GUEST-ZZZZ photos --direction read-only
```

A restricted peer reads and writes only the folders it holds a live data grant or token for, in the directions granted. Every other folder is closed to it, and when its last grant is revoked or expires it has no access at all from the next frame on, also on a session that is already open. It can be restricted before the node has ever met it, so there is no moment at which a folder is open to it. While the daemon starts it shares nothing with anybody, until it knows who is restricted.

A node has a device id for each of its peer-to-peer folders: the one you list under that folder's `peers`. `restrict` goes by device id, so restrict every one of the guest's that you trust. An id you do not list is refused the connection.

`cascade share list` names the restricted peers, and `cascade share unrestrict GUEST-ZZZZ` gives the peer the trusted-peer default again. Both changes cover every folder at once, so only the node's owner can make them: a device that administers one folder cannot.

---

## Peers of a wire-mesh group: one removal ends everything

People who share machines keep a [wire-mesh](https://github.com/ExaDev/wire-mesh) group, whose signed records say who is a member. Link a peer to that group, and what you grant it depends on its membership: once the group removes it, it reads, writes and calls nothing on your node, though its grants are still there.

On the peer's node, print the certificate of the folder's identity, which is public. The folder's `data_dir` is in its configuration file:

```
cascade p2p-identity --data-dir <data_dir> --certificate > guest.crt
```

On yours, link it and share as usual:

```
cascade membership link --certificate "$(cat guest.crt)" --group <group id>
cascade share add GUEST-ZZZZ photos --direction read-only
```

The link derives both of the peer's names from the certificate: its Cascade device id, which every connection proves by mutual TLS, and its wire-mesh id, which is the hash of the certificate's public key. It prints the wire-mesh id, for the group's admins to admit. If the group's member is a person with several devices, pass the wire-mesh device certificate that the person's key signed for this peer with `--device-certificate`, and link again with a new one before it lapses.

A node has another certificate, and so another key, for each of its peer-to-peer folders. Link every one of the peer's device ids that you list under `peers`; one that is trusted and not linked goes by its own rules.

A linked peer is also [restricted](#restricted-peers-closed-by-default), and has access while all of these hold:

1. It holds a live data grant or token for the folder and direction.
2. It is a member by the group's records that this node holds.
3. A statement of the group's freshness signers says that those are the last records, and has not ended.
4. Its device certificate, if it was linked with one, has neither lapsed nor been revoked.

The node takes the group's records from whatever has them, since each proves itself:

```
cascade membership import <group id> --records <base64>,... --signer-records <base64>,...
```

Cascade does not fetch them. Whatever takes part in the group on your machine hands them over: a removal as soon as it hears of it, and each new statement before the last one ends. If nothing arrives, the third condition fails when the statement ends and every member is refused, so a removal your node never heard of still takes effect within the time a statement lasts. The daemon goes by an import at the next frame, also when the command line made it.

A subscription, terminal or process stream that the peer had open over the HTTP API when it was removed goes on until it is closed. Restart the daemon to end it at once. Sync, management commands and calls between peers have no such exception.

Membership is asked of the peer that uses a token. A token that a member passed on to another peer holds until it expires or is revoked, so revoke the member's own token to end those too.

`cascade membership list` says whether each linked peer is admitted, and why not. `cascade membership unlink` stops asking the group. The peer stays restricted and can use what it is still granted, so revoke that first if it should have nothing.

---

## How the decision is made (the grant lookup)

The decision is made per frame, at the BEP session level, not at connection time. When Alice's node receives a frame from Bob, it asks: does Bob have a live data grant for this folder?

1. If Bob has an unexpired `data:read` grant covering the folder, the read direction is allowed for this frame.
2. If Bob has an unexpired `data:write` grant covering the folder, the write direction is allowed for this frame.
3. If Bob has *any* data grant at all for this folder — including only an expired one, or only the grant for the other direction — then the absent or lapsed direction is denied. Having any data grant opts the peer into explicit directional control for that folder.
4. If Bob has no data grant of any verb covering the folder, both directions are allowed. This is the trusted-peer default.

A peer [linked to a group](#peers-of-a-wire-mesh-group-one-removal-ends-everything) that is not admitted is denied before any of this. For a [restricted peer](#restricted-peers-closed-by-default) only the first two rules apply: a direction with no live grant is denied.

For any other peer this is a default-open decision, the opposite of the management plane (which is default-closed). The grant set and the revocation list are consulted on every evaluation, so a revoked or expired grant stops working at the next frame — not at next restart.

---

## Capability tokens for portable credentials

The same signed-token machinery used for remote administration works for data sharing. Alice can mint a portable credential for Bob to present:

```
cascade token issue BOB-YYYY data:read /work/photos 2026-12-31T00:00:00Z
```

This prints a JSON token file that Alice can send to Bob out-of-band. Bob places the file somewhere on disk and presents it when his node connects to Alice's:

```
cascade remote ALICE-XXXX --token /path/to/token.json
```

The token is carried on the initial `ClusterConfig` frame of the BEP session (the `data_token` field). Alice's node verifies the signature, the expiry, the revocation list, and that the bearer matches the authenticated connection, then folds the carried grant into the access decision for the session. A token that fails verification is silently ignored: it confers nothing, so it cannot widen access.

Tokens can be delegated. Bob can mint a sub-token from his token for a third device, but the child's scope and expiry must be within the parent's — delegation cannot widen authority, and a child token never outlives the parent it derived from. The chain depth is capped at eight hops.

Alice can revoke a token before it expires:

```
cascade token revoke <token-id>
```

The revocation takes effect at the next frame evaluation — the revocation list is checked on every decision.

---

## What happens when a write is rejected (receive-only semantics)

If a peer tries to push a change to a folder where they do not have `data:write` — because the share is read-only, because their grant expired, or because it was revoked — their proposed file rows are not silently discarded. Following Syncthing's "local additions" model, the rejected rows are written to a quarantine table keyed by `(folder, peer, path)`, holding the proposed file record, and surfaced to the operator as "N rejected local additions from <peer>".

Quarantined rows are never merged into the live index, never block-fetched, and never re-advertised. A newer proposal for the same path from the same peer replaces the older one, so the quarantine stays bounded. The session stays up — the rejection does not break the connection.

If you later grant `data:write` for that peer and folder, their node re-sends its index on the next sync exchange, and the rows become eligible to merge then. Quarantined rows are not replayed automatically, so a stale proposal cannot resurrect content that was since deleted.

---

## What a write-only (drop/backup sink) relationship looks like

When `data:write` is granted but `data:read` is not, the peer is a write-only or drop/backup sink. They push their content in and we merge it; we serve them an empty index and empty block responses, so they learn nothing of what else the folder holds.

Our own local changes are simply never advertised to that peer. The peer, seeing an empty index from us, treats everything it holds as a local addition on its side — which is the symmetric, correct outcome and requires no special handling on ours.

---

## Security model

**Capabilities are signed.** A `data:read` or `data:write` grant in the on-node grants table is stored like any other grant and is evaluated by the same authorisation logic. A capability token is signed by the issuing node's real device-identity private key — the key behind its TLS certificate. A peer who knows only the public device id cannot forge a token.

**Delegation cannot escalate.** A delegated sub-token's capability must equal the parent's, its scope must be covered by the parent's, and its expiry must not exceed the parent's. Every hop in a chain can only narrow authority, never widen it.

**Revocation is prompt.** Both on-node grants and tokens are checked on every frame evaluation. A revoked token stops working at the next BEP frame, not at next restart. An expired grant narrows the decision the instant the clock passes the expiry.

**The route changes nothing.** A session proves its peer's device id before it starts, whether it is direct or through a relay, from which it may move to a hole-punched path, and the relay is not believed about who is at the far end. So a grant, a restriction, a withdrawal and a removal from a group count on a relayed session exactly as on a direct one, and a peer that cannot prove its id gets no session at all.

**No parallel ACL system.** There is no separate access-control table. The access decision is the existing grants table (introduced for the management plane in schema v2) plus the token revocation list (schema v3), filtered to the two data verbs. The `restricted_peers` table (schema v16) decides only what the absence of a grant means for a peer.

---

## Command reference

```
cascade share add <peer-device-id> <folder> --direction <read-only|write-only|read-write>
  [--expires <RFC 3339>]

    Grant a peer the specified sharing direction over a folder. read-only writes
    a data:read grant; write-only writes a data:write grant; read-write writes
    both. The audit trail, granted_by stamping, and storage are identical to
    cascade grant add.

cascade share list [<folder>]

    List all peers with a directional share, shown as read-only / write-only /
    read-write rather than raw capability rows. Pass a folder to filter.

cascade share revoke <peer-device-id> <folder> [--direction <read-only|write-only|read-write>]

    Remove data grants for the peer over the folder. Without --direction, all
    data grants for that peer and folder are removed, returning the peer to the
    trusted-peer default (full sharing while trusted), or to no access when it is
    restricted. With --direction, only the grants for the named direction are
    removed.

cascade share restrict <peer-device-id>

    Close the peer's data access by default, for every folder: it has only what a
    live data grant or token gives it.

cascade share unrestrict <peer-device-id>

    Give the peer the trusted-peer default again.

cascade token issue <bearer-device-id> <data:read|data:write> <folder> <RFC 3339 expiry>

    Mint a portable signed credential for the bearer to present. The token is
    carried on the ClusterConfig frame of the BEP session. No new command is
    needed: data:read and data:write are ordinary capabilities the existing token
    machinery already mints, delegates, and revokes.

cascade token revoke <token-id>

    Add the token to the append-only revocation list. Takes effect at the next
    frame evaluation.
```

---

## Storage

`grants` (schema v2): no change. `data:read` and `data:write` are stored in the existing `capability` column and parsed back by `Capability::from_wire`. Existing rows are unaffected.

`capability_tokens` / `token_revocations` (schema v3): no change. A data-verb token is an ordinary token row.

`data_receive_quarantine` (schema v4): new table added for receive-only local additions.

```sql
CREATE TABLE data_receive_quarantine (
    folder_id     TEXT NOT NULL,
    peer_device   TEXT NOT NULL,
    path          TEXT NOT NULL,
    file_json     TEXT NOT NULL,   -- serialised proposed FileInfo
    observed_at   INTEGER NOT NULL, -- Unix seconds
    PRIMARY KEY (folder_id, peer_device, path)
);
```

`restricted_peers` (schema v16): the peers whose data access is closed by default.

```sql
CREATE TABLE restricted_peers (
    peer_device   TEXT PRIMARY KEY,
    restricted_at INTEGER NOT NULL  -- Unix seconds
);
```

`peer_links` (schema v17): the peers linked to a wire-mesh group.

```sql
CREATE TABLE peer_links (
    peer_device        TEXT PRIMARY KEY,
    group_id           TEXT NOT NULL,   -- hexadecimal
    key_id             TEXT NOT NULL,   -- the wire-mesh id of the peer's key, hexadecimal
    device_certificate BLOB             -- present when the member's key is not the peer's own
);
```

The groups' records are in `membership/` beside the state database, in the layout of wire-mesh's own file storage.

The `trusted` allowlist (the peer list) is unchanged. Directional sharing is a refinement within the trusted set — a peer must be trusted (TLS-authenticated) before any data grant is consulted. Directional sharing does not replace the peer list; it narrows what a listed peer may do.

---

## Open question for a future revision

**Token placement on the wire.** The data-verb token is carried on the optional `data_token` field of `BepMessage::ClusterConfig` — the first frame each side sends — rather than on a dedicated data-authorisation handshake frame. This was chosen for simplicity: the management plane carries its token on `ManageRequest`; carrying the data token on `ClusterConfig` means the serving side has it before it serves anything. A dedicated frame was considered but not adopted.
