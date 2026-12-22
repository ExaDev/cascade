// Types for the hand-written parts of the daemon's HTTP interface: sign-in, health and file content.
// Everything else is a capability, and its types are generated from the daemon's contracts in
// ./generated/capabilities.ts (see crates/cascade-contracts).

import type { CapabilityOutput } from './generated/capabilities';

export type Capability =
  | 'status:read'
  | 'pin:write'
  | 'cache:manage'
  | 'config:push'
  | 'policy:set'
  | 'backend:manage'
  | 'lifecycle:control'
  | 'grant:admin'
  | 'data:read'
  | 'data:write';

export type Scope = { kind: 'node' } | { kind: 'folder'; path: string };

// CapabilityToken: the JSON the user pastes into the login form.
export interface CapabilityToken {
  token_id: string;
  issuer: string;
  bearer: string;
  capability: Capability;
  scope: Scope;
  expires: string; // RFC 3339
  issued_at: string; // RFC 3339
}

export interface HealthResponse {
  status: 'ok';
  version: string;
  node_device_id: string;
}

export type SessionResponse = CapabilityOutput<'session.describe'>;
export type BackendEntry = CapabilityOutput<'backend.list'>['backends'][number];
export type FileEntry = CapabilityOutput<'folder.children'>['entries'][number];
export type ShareEntry = CapabilityOutput<'share.list'>['shares'][number];
export type SharePosture = ShareEntry['posture'];
export type TokenEntry = CapabilityOutput<'token.list'>['tokens'][number];
export type GrantEntry = CapabilityOutput<'grant.list'>['grants'][number];

export interface PaginationParams {
  limit?: number;
  cursor?: string;
}

export interface ApiErrorDetail {
  /** A stable code: the daemon's `unauthorised`, `gone` and so on, or a capability's own (`invalid_input`, `denied`). */
  code: string;
  message: string;
  request_id?: string;
  details?: unknown;
}

export interface ApiErrorResponse {
  error: ApiErrorDetail;
}

export class ApiError extends Error {
  readonly code: string;
  readonly request_id: string | undefined;
  readonly details: unknown;

  constructor(detail: ApiErrorDetail) {
    super(detail.message);
    this.name = 'ApiError';
    this.code = detail.code;
    this.request_id = detail.request_id;
    this.details = detail.details;
  }
}
