// The capabilities a network caller is offered, with their input and output types.
// Derived from the registry's JSON Schemas by `cargo test -p cascade-contracts` (regenerate with
// `UPDATE_CAPABILITY_TYPES=1 cargo test -p cascade-contracts`). Do not edit by hand.

export interface CapabilityMap {
  'audit.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      entries: Array<{
        actor: string;
        capability: string;
        command: string;
        id: number;
        outcome: string;
        scope: string;
        timestamp: string;
      }>;
    };
  };
  'backend.add': {
    kind: 'operation';
    input: {
      backend_type: string;
      config_toml: string;
      mount_path: string;
      name: string;
    };
    output: {
      mount_path: string;
      name: string;
      summary: string;
    };
  };
  'backend.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      backends: Array<{
        backend_type: string;
        cursor?: string | null;
        display_name: string;
        folder_id?: string | null;
        id: string;
        mount_path?: string | null;
      }>;
    };
  };
  'backend.remove': {
    kind: 'operation';
    input: {
      mount_path: string;
      name: string;
    };
    output: {
      mount_path: string;
      name: string;
      summary: string;
    };
  };
  'cache.clear': {
    kind: 'operation';
    input: {
      path: string;
    };
    output: {
      cleared: number;
      path: string;
    };
  };
  'cache.evict': {
    kind: 'operation';
    input: {
      all?: boolean;
    };
    output: {
      bytes_freed: number;
      evicted: number;
      lifecycle_evicted: number;
      size_evicted: number;
    };
  };
  'cache.stats': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      cached: number;
      max_bytes?: number | null;
      online: number;
      pinned: number;
      total_bytes: number;
    };
  };
  'cache.warm': {
    kind: 'operation';
    input: {
      path_glob: string;
    };
    output: {
      path_glob: string;
    };
  };
  'config.push': {
    kind: 'operation';
    input: {
      body: string;
      folder: string;
      format: "gitignore" | "toml" | "yaml" | "json";
    };
    output: {
      summary: string;
    };
  };
  'daemon.restart': {
    kind: 'operation';
    input: {
      scope: string;
    };
    output: {
      summary: string;
    };
  };
  'daemon.stop': {
    kind: 'operation';
    input: {
      scope: string;
    };
    output: {
      summary: string;
    };
  };
  'file.archive': {
    kind: 'content';
    input: {
      folder: string;
      path: string;
    };
    output: {
      etag?: string | null;
      length?: number | null;
      location?: string | null;
      media_type: string;
    };
  };
  'file.mkdir': {
    kind: 'operation';
    input: {
      folder: string;
      path: string;
    };
    output: {
      etag?: string | null;
      id?: string | null;
      kind: "file" | "dir";
      mtime?: string | null;
      name: string;
      path: string;
      size?: number | null;
    };
  };
  'file.move': {
    kind: 'operation';
    input: {
      folder: string;
      from: string;
      to: string;
    };
    output: {
      etag?: string | null;
      id?: string | null;
      kind: "file" | "dir";
      mtime?: string | null;
      name: string;
      path: string;
      size?: number | null;
    };
  };
  'file.read': {
    kind: 'content';
    input: {
      folder: string;
      path: string;
    };
    output: {
      etag?: string | null;
      length?: number | null;
      location?: string | null;
      media_type: string;
    };
  };
  'file.remove': {
    kind: 'operation';
    input: {
      folder: string;
      path: string;
    };
    output: {
      folder: string;
      path: string;
    };
  };
  'file.write': {
    kind: 'content';
    input: {
      folder: string;
      path: string;
    };
    output: {
      etag?: string | null;
      length?: number | null;
      location?: string | null;
      media_type: string;
    };
  };
  'folder.changes': {
    kind: 'subscription';
    input: {
      cursor?: number | null;
      folder: string;
      path?: string;
    };
    output: Record<string, never>;
    event: {
      changes: Array<{
        from_name?: string | null;
        id: string;
        is_dir: boolean;
        kind: string;
        mtime?: string | null;
        name: string;
        size?: number | null;
      }>;
      cursor: number;
      resync: boolean;
    };
  };
  'folder.children': {
    kind: 'query';
    input: {
      cursor?: string | null;
      folder: string;
      limit?: number | null;
      path?: string;
    };
    output: {
      entries: Array<{
        etag?: string | null;
        id?: string | null;
        kind: "file" | "dir";
        mtime?: string | null;
        name: string;
        path: string;
        size?: number | null;
      }>;
      folder: string;
      next_cursor?: string | null;
      path: string;
    };
  };
  'folder.entry': {
    kind: 'query';
    input: {
      folder: string;
      path: string;
    };
    output: {
      etag?: string | null;
      id?: string | null;
      kind: "file" | "dir";
      mtime?: string | null;
      name: string;
      path: string;
      size?: number | null;
    };
  };
  'folder.holdings': {
    kind: 'query';
    input: {
      folder: string;
      path: string;
    };
    output: {
      complete_holders: number;
      degraded: boolean;
      fewest_copies: number;
      holders: Array<{
        cache?: boolean;
        error?: string | null;
        held_blocks: number;
        holder: string;
        missing_blocks: number[];
        state: "complete" | "pending" | "streaming";
        total_blocks: number;
        version?: string | null;
      }>;
      path: string;
      required_copies?: number | null;
    };
  };
  'folder.replication': {
    kind: 'query';
    input: {
      folder: string;
    };
    output: {
      budgets?: {
        [key: string]: number;
      };
      files: number;
      met_min_copies: number;
      pass: number;
      promoted_files: number;
      split_files?: number;
      stalled_targets: Array<{
        cause: string;
        target: string;
      }>;
      under_replicated: Array<{
        fewest_copies?: number;
        missing_zones?: number;
        path: string;
        pending: Array<{
          cache?: boolean;
          error?: string | null;
          held_blocks: number;
          holder: string;
          missing_blocks: number[];
          state: "complete" | "pending" | "streaming";
          total_blocks: number;
          version?: string | null;
        }>;
        required_copies: number;
        required_zones?: number;
        verified: string[];
      }>;
      under_replicated_files: number;
      zones?: {
        [key: string]: string;
      };
    };
  };
  'folder.replication.watch': {
    kind: 'subscription';
    input: {
      folder: string;
    };
    output: Record<string, never>;
    event: {
      budgets?: {
        [key: string]: number;
      };
      files: number;
      met_min_copies: number;
      pass: number;
      promoted_files: number;
      split_files?: number;
      stalled_targets: Array<{
        cause: string;
        target: string;
      }>;
      under_replicated: Array<{
        fewest_copies?: number;
        missing_zones?: number;
        path: string;
        pending: Array<{
          cache?: boolean;
          error?: string | null;
          held_blocks: number;
          holder: string;
          missing_blocks: number[];
          state: "complete" | "pending" | "streaming";
          total_blocks: number;
          version?: string | null;
        }>;
        required_copies: number;
        required_zones?: number;
        verified: string[];
      }>;
      under_replicated_files: number;
      zones?: {
        [key: string]: string;
      };
    };
  };
  'folder.search': {
    kind: 'query';
    input: {
      folder: string;
      limit?: number | null;
      query: string;
    };
    output: {
      entries: Array<{
        etag?: string | null;
        id?: string | null;
        kind: "file" | "dir";
        mtime?: string | null;
        name: string;
        path: string;
        size?: number | null;
      }>;
      folder: string;
      query: string;
    };
  };
  'grant.add': {
    kind: 'operation';
    input: {
      capabilities: string[];
      expires?: string | null;
      grantee: string;
      scope: string;
    };
    output: {
      grants: Array<{
        capability: string;
        expires?: string | null;
        grantee: string;
        id: number;
        scope: string;
      }>;
    };
  };
  'grant.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      grants: Array<{
        capability: string;
        expires?: string | null;
        granted_by: string;
        grantee: string;
        id: number;
        scope: string;
      }>;
    };
  };
  'grant.revoke': {
    kind: 'operation';
    input: {
      id: number;
    };
    output: {
      revoked: boolean;
    };
  };
  'membership.import': {
    kind: 'operation';
    input: {
      group: string;
      records?: string[];
      revocations?: string[];
      signer_records?: string[];
    };
    output: {
      group: {
        current_until?: string | null;
        group: string;
        members: string[];
      };
      new: number;
      not_taken: Array<{
        index: number;
        list: string;
        reason: string;
      }>;
    };
  };
  'membership.link': {
    kind: 'operation';
    input: {
      certificate: string;
      device_certificate?: string | null;
      group: string;
    };
    output: {
      admitted: boolean;
      group: string;
      has_device_certificate: boolean;
      key_id: string;
      peer: string;
      refusal?: string | null;
    };
  };
  'membership.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      groups: Array<{
        current_until?: string | null;
        group: string;
        members: string[];
      }>;
      links: Array<{
        admitted: boolean;
        group: string;
        has_device_certificate: boolean;
        key_id: string;
        peer: string;
        refusal?: string | null;
      }>;
    };
  };
  'membership.unlink': {
    kind: 'operation';
    input: {
      peer: string;
    };
    output: {
      unlinked: boolean;
    };
  };
  'node.status': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      backends: Array<{
        backend_type: string;
        cursor?: string | null;
        display_name: string;
        folder_id?: string | null;
        id: string;
        mount_path?: string | null;
      }>;
      pid?: number | null;
      running: boolean;
    };
  };
  'peer.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      peers: Array<{
        data_verb_grants: Array<{
          data_read: boolean;
          data_write: boolean;
          folder: string;
        }>;
        device_id: string;
        explicit_control: Array<{
          data_read: boolean;
          data_write: boolean;
          folder: string;
        }>;
        last_seen?: string | null;
        name?: string | null;
        online: boolean;
        restricted: boolean;
      }>;
    };
  };
  'pin.add': {
    kind: 'operation';
    input: {
      path_glob: string;
      recursive?: boolean;
    };
    output: {
      changed: boolean;
      path_glob: string;
    };
  };
  'pin.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      pins: Array<{
        path_glob: string;
        recursive: boolean;
      }>;
    };
  };
  'pin.remove': {
    kind: 'operation';
    input: {
      path_glob: string;
    };
    output: {
      changed: boolean;
      path_glob: string;
    };
  };
  'policy.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      policies: Array<{
        id: number;
        max_age_secs?: number | null;
        max_file_size?: number | null;
        path_glob: string;
        priority: number;
      }>;
    };
  };
  'policy.remove': {
    kind: 'operation';
    input: {
      id: number;
    };
    output: {
      removed: boolean;
    };
  };
  'policy.set': {
    kind: 'operation';
    input: {
      max_age_secs?: number | null;
      max_file_size?: number | null;
      path_glob: string;
      priority?: number;
    };
    output: {
      id: number;
      max_age_secs?: number | null;
      max_file_size?: number | null;
      path_glob: string;
      priority: number;
    };
  };
  'process.open': {
    kind: 'stream';
    input: {
      argv: string[];
      env?: {
        [key: string]: string;
      };
      folder: string;
    };
    output: Record<string, never>;
  };
  'session.describe': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      abilities: {
        capabilities: string[];
        data_read: string[];
        data_write: string[];
      };
      session: {
        class: string;
        device: string;
      };
      token?: {
        capability: string;
        expires?: string | null;
        issuer: string;
        scope: string;
      } | null;
    };
  };
  'share.add': {
    kind: 'operation';
    input: {
      direction: "read-only" | "write-only" | "read-write";
      expires?: string | null;
      folder: string;
      peer: string;
    };
    output: {
      direction: "read-only" | "write-only" | "read-write";
      folder: string;
      folder_id: string;
      grants: Array<{
        capability: string;
        expires?: string | null;
        grantee: string;
        id: number;
        scope: string;
      }>;
      peer: string;
    };
  };
  'share.list': {
    kind: 'query';
    input: {
      folder?: string | null;
    };
    output: {
      restricted_peers: string[];
      shares: Array<{
        folder?: string | null;
        peer: string;
        posture: string;
        scope: string;
      }>;
    };
  };
  'share.restrict': {
    kind: 'operation';
    input: {
      peer: string;
    };
    output: {
      changed: boolean;
      peer: string;
      restricted: boolean;
    };
  };
  'share.revoke': {
    kind: 'operation';
    input: {
      direction?: "read-only" | "write-only" | "read-write" | null;
      folder: string;
      peer: string;
    };
    output: {
      restricted: boolean;
      revoked: number;
    };
  };
  'share.unrestrict': {
    kind: 'operation';
    input: {
      peer: string;
    };
    output: {
      changed: boolean;
      peer: string;
      restricted: boolean;
    };
  };
  'sync.progress': {
    kind: 'subscription';
    input: Record<string, never>;
    output: Record<string, never>;
    event: {
      backends: Array<{
        backend: string;
        changes_applied: number;
        cycles: number;
        failures: number;
        last_cycle_changes: number;
        last_error?: string | null;
      }>;
    };
  };
  'terminal.open': {
    kind: 'stream';
    input: {
      cols?: number | null;
      folder: string;
      rows?: number | null;
      shell?: string | null;
    };
    output: Record<string, never>;
  };
  'token.issue': {
    kind: 'operation';
    input: {
      bearer: string;
      capability: string;
      expires: string;
      scope: string;
    };
    output: {
      bearer: string;
      capability: string;
      expires: string;
      scope: string;
      token: string;
      token_id: string;
    };
  };
  'token.list': {
    kind: 'query';
    input: Record<string, never>;
    output: {
      tokens: Array<{
        bearer: string;
        capability: string;
        expires: string;
        revoked: boolean;
        scope: string;
        token_id: string;
      }>;
    };
  };
  'token.revoke': {
    kind: 'operation';
    input: {
      token_id: string;
    };
    output: {
      descendants_revoked: number;
      revoked: boolean;
    };
  };
}

export type CapabilityName = keyof CapabilityMap;

export type CapabilityInput<N extends CapabilityName> = CapabilityMap[N]['input'];

export type CapabilityOutput<N extends CapabilityName> = CapabilityMap[N]['output'];

export type CapabilityKind = CapabilityMap[CapabilityName]['kind'];

/** The kind of each capability: an operation changes state and so carries an idempotency key, a query does not. */
export const capabilityKinds: Record<CapabilityName, CapabilityKind> = {
  'audit.list': 'query',
  'backend.add': 'operation',
  'backend.list': 'query',
  'backend.remove': 'operation',
  'cache.clear': 'operation',
  'cache.evict': 'operation',
  'cache.stats': 'query',
  'cache.warm': 'operation',
  'config.push': 'operation',
  'daemon.restart': 'operation',
  'daemon.stop': 'operation',
  'file.archive': 'content',
  'file.mkdir': 'operation',
  'file.move': 'operation',
  'file.read': 'content',
  'file.remove': 'operation',
  'file.write': 'content',
  'folder.changes': 'subscription',
  'folder.children': 'query',
  'folder.entry': 'query',
  'folder.holdings': 'query',
  'folder.replication': 'query',
  'folder.replication.watch': 'subscription',
  'folder.search': 'query',
  'grant.add': 'operation',
  'grant.list': 'query',
  'grant.revoke': 'operation',
  'membership.import': 'operation',
  'membership.link': 'operation',
  'membership.list': 'query',
  'membership.unlink': 'operation',
  'node.status': 'query',
  'peer.list': 'query',
  'pin.add': 'operation',
  'pin.list': 'query',
  'pin.remove': 'operation',
  'policy.list': 'query',
  'policy.remove': 'operation',
  'policy.set': 'operation',
  'process.open': 'stream',
  'session.describe': 'query',
  'share.add': 'operation',
  'share.list': 'query',
  'share.restrict': 'operation',
  'share.revoke': 'operation',
  'share.unrestrict': 'operation',
  'sync.progress': 'subscription',
  'terminal.open': 'stream',
  'token.issue': 'operation',
  'token.list': 'query',
  'token.revoke': 'operation',
};

/** What a capability reports when it fails: a stable code and a message. */
export type CapabilityFailure = {
  code: string;
  message: string;
};
