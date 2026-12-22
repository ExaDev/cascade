import type {
  CapabilityToken,
  PaginationParams,
  ApiErrorDetail,
  FileEntry,
  HealthResponse,
  SessionResponse,
} from './types';
import { ApiError } from './types';
import {
  isRecord,
  isCapabilityToken,
  isHealthResponse,
  isDeviceCodeResponse,
  isDevicePollResponse,
} from './guards';
import {
  capabilityKinds,
  type CapabilityInput,
  type CapabilityName,
  type CapabilityOutput,
} from './generated/capabilities';
import { createClient as createBridgeClient, type ApiClient as BridgeApiClient, type FileInput, RuntimeMode } from '@/wasm';
import { downloadDriveFile, uploadDriveFile, deleteDriveFile } from '@/wasm/gdrive';

export const API_BASE_KEY = 'cascade-api-base';
export const TOKEN_KEY = 'cascade-token';

/** The version of every capability the page calls. */
const CAPABILITY_VERSION = 1;

function getBase(): string {
  return localStorage.getItem(API_BASE_KEY) ?? '';
}

function getStoredToken(): CapabilityToken | null {
  try {
    const raw = localStorage.getItem(TOKEN_KEY);
    if (raw === null) return null;
    const parsed: unknown = JSON.parse(raw);
    if (!isCapabilityToken(parsed)) return null;
    return parsed;
  } catch {
    return null;
  }
}

function isBridgeMethod(m: string): m is 'GET' | 'POST' | 'PUT' | 'DELETE' {
  return m === 'GET' || m === 'POST' || m === 'PUT' || m === 'DELETE';
}

/** Reads an error body of either shape: the daemon's hand-written routes (`request_id`, `details`) or a capability call's (`detail`). */
function parseApiError(body: unknown): ApiErrorDetail {
  if (isRecord(body) && isRecord(body.error)) {
    const { code, message, request_id: requestId, details, detail } = body.error;
    if (typeof code === 'string' && typeof message === 'string') {
      const result: ApiErrorDetail = { code, message };
      if (typeof requestId === 'string') result.request_id = requestId;
      const extra = details ?? detail;
      if (extra !== undefined) result.details = extra;
      return result;
    }
  }
  return { code: 'internal', message: 'Unknown error' };
}

/** The challenge a `confirmation_required` answer carries, which the retry presents to confirm that exact request. */
function challengeOf(error: ApiError): string | undefined {
  if (isRecord(error.details) && typeof error.details.challenge === 'string') return error.details.challenge;
  return undefined;
}

/** The value of a capability call's successful outcome. An error outcome is thrown with the capability's own code, and an unknown one says the operation may or may not have run. */
function successOf(raw: unknown): unknown {
  if (!isRecord(raw) || !isRecord(raw.outcome)) throw new Error('Invalid capability response');
  const { outcome } = raw;
  if ('Success' in outcome) return outcome.Success;
  if ('Error' in outcome) {
    const failure = outcome.Error;
    const code = isRecord(failure) && typeof failure.code === 'string' ? failure.code : 'failed';
    const message = isRecord(failure) && typeof failure.message === 'string' ? failure.message : 'The capability failed';
    throw new ApiError({ code, message });
  }
  throw new ApiError({
    code: 'outcome_unknown',
    message: 'The outcome is unknown: the operation may or may not have taken effect.',
  });
}

/** Validate that a raw JSON value matches the expected type, throwing on mismatch. */
function validated<T>(value: unknown, guard: (v: unknown) => v is T, label: string): T {
  if (!guard(value)) throw new Error(`Invalid ${label} response`);
  return value;
}

/** What a capability that needs consent is told: `true` when the caller has already asked the person, or the question to ask. */
export interface CallOptions {
  consent?: true | string;
}

/** Asks the person to confirm a capability that needs consent. */
export type Confirmer = (question: string) => boolean | Promise<boolean>;

function askWindow(question: string): boolean {
  return window.confirm(question);
}

export class ApiClient {
  private token: CapabilityToken | null = null;
  private on401: (() => void) | null = null;
  private bridgeClient: BridgeApiClient | null = null;
  private currentMode: RuntimeMode = RuntimeMode.Connected;
  private confirmer: Confirmer = askWindow;

  setMode(mode: RuntimeMode): void {
    if (mode === this.currentMode) return;
    this.currentMode = mode;
    if (mode === RuntimeMode.Connected) {
      this.bridgeClient = null;
    } else {
      this.bridgeClient = createBridgeClient(mode);
    }
  }

  getMode(): RuntimeMode {
    return this.currentMode;
  }

  // Resolves to true once the WASM worker has initialised. Always false in Connected mode.
  wasmReady(): Promise<boolean> {
    if (this.bridgeClient === null) return Promise.resolve(false);
    return this.bridgeClient.ready();
  }

  setToken(token: CapabilityToken | null): void {
    this.token = token;
  }

  getToken(): CapabilityToken | null {
    return this.token ?? getStoredToken();
  }

  setOn401(handler: () => void): void {
    this.on401 = handler;
  }

  /** Replaces how the page asks a person to confirm a capability that needs consent. */
  setConfirmer(confirmer: Confirmer): void {
    this.confirmer = confirmer;
  }

  /** Low-level request returning raw JSON (unknown) or null for 204. */
  private async request(
    method: 'GET' | 'POST' | 'PUT' | 'DELETE' | 'HEAD',
    path: string,
    body?: unknown,
  ): Promise<unknown> {
    // WASM modes route through the bridge worker instead of direct fetch.
    if (this.bridgeClient !== null) {
      if (!isBridgeMethod(method)) {
        throw new Error(`WASM bridge does not support HTTP method: ${method}`);
      }
      const result = await this.bridgeClient.request(method, `/v1${path}`, body);
      if (result.status === 204) return null;
      if (result.status === 401) {
        this.token = null;
        this.on401?.();
        throw new ApiError(parseApiError(result.body));
      }
      if (result.status < 200 || result.status >= 300) {
        throw new ApiError(parseApiError(result.body));
      }
      return result.body;
    }

    const token = this.getToken();
    const headers: Record<string, string> = {};

    if (body !== undefined) {
      headers['Content-Type'] = 'application/json';
    }

    if (token !== null) {
      headers.Authorization = `Bearer ${btoa(JSON.stringify(token))}`;
      headers['X-Cascade-Bearer-Device'] = token.bearer;
    }

    // Generate a request id: 26-char base32 (Crockford) approximation using random bytes.
    const reqBytes = crypto.getRandomValues(new Uint8Array(16));
    headers['X-Cascade-Request-Id'] = Array.from(reqBytes)
      .map((b) => '0123456789ABCDEFGHJKMNPQRSTVWXYZ'[b % 32] ?? '0')
      .join('')
      .slice(0, 26);

    const init: RequestInit = { method, headers };
    if (body !== undefined) {
      init.body = JSON.stringify(body);
    }

    const url = `${getBase()}/v1${path}`;
    const res = await fetch(url, init);

    if (res.status === 401) {
      this.token = null;
      this.on401?.();
      const raw: unknown = await res.json().catch(() => null);
      throw new ApiError(parseApiError(raw));
    }

    if (res.status === 204) {
      return null;
    }

    const raw: unknown = await res.json().catch(() => null);

    if (!res.ok) {
      throw new ApiError(parseApiError(raw));
    }

    return raw;
  }

  // ─── Health / Readiness ────────────────────────────────────────────────────

  async health(): Promise<HealthResponse> {
    if (this.bridgeClient !== null) {
      const result = await this.bridgeClient.request('GET', '/health');
      return validated(result.body, isHealthResponse, 'health');
    }
    const raw: unknown = await fetch(`${getBase()}/v1/health`).then((r) => r.json());
    return validated(raw, isHealthResponse, 'health');
  }

  // ─── Auth (no session required) ──────────────────────────────────────────────

  /** Pairing code: submit a code from `cascade auth pair`. */
  authPair(code: string): Promise<CapabilityToken> {
    const base = getBase();
    return fetch(`${base}/v1/auth/pair`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ code }),
    }).then(async (r) => {
      const raw: unknown = await r.json().catch(() => null);
      if (!r.ok) throw new ApiError(parseApiError(raw));
      return validated(raw, isCapabilityToken, 'auth pair');
    });
  }

  /** Shared secret: submit the daemon secret. */
  authSecret(secret: string): Promise<CapabilityToken> {
    const base = getBase();
    return fetch(`${base}/v1/auth/secret`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ secret }),
    }).then(async (r) => {
      const raw: unknown = await r.json().catch(() => null);
      if (!r.ok) throw new ApiError(parseApiError(raw));
      return validated(raw, isCapabilityToken, 'auth secret');
    });
  }

  /** Device code: request a new code. `code` is shown for the operator to approve; `poll_secret` stays in this page and is the only way to collect the session. */
  authDeviceRequest(): Promise<{ code: string; poll_secret: string; expires_in: number }> {
    const base = getBase();
    return fetch(`${base}/v1/auth/device`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ client: 'Cascade web UI' }),
    }).then(async (r) => {
      const raw: unknown = await r.json().catch(() => null);
      if (!r.ok) throw new ApiError(parseApiError(raw));
      return validated(raw, isDeviceCodeResponse, 'device code request');
    });
  }

  /** Device code: poll for approval with the request's poll secret. Resolves to `pending` until the operator approves the code; throws once the code has expired, been used, or is unknown. */
  authDevicePoll(pollSecret: string): Promise<{ status: string; token?: CapabilityToken }> {
    const base = getBase();
    return fetch(`${base}/v1/auth/device/poll`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ poll_secret: pollSecret }),
    }).then(async (r) => {
      const raw: unknown = await r.json().catch(() => null);
      if (!r.ok) {
        const error = parseApiError(raw);
        if (error.code === 'authorization_pending') return { status: 'pending' };
        throw new ApiError(error);
      }
      return validated(raw, isDevicePollResponse, 'device poll');
    });
  }

  // ─── Capabilities ─────────────────────────────────────────────────────────

  /**
   * Calls a capability by name. The input and output types come from the daemon's contracts, which also
   * validate the input before the handler runs and the output before it is returned, so a payload that
   * reaches here already matches its declaration.
   *
   * An operation carries a fresh idempotency key, so a retry of the same call is not applied twice. A
   * capability that needs consent answers with a challenge; the person is asked (see {@link setConfirmer}
   * and {@link CallOptions}) and the call is repeated with the challenge, so consent is bound to this request.
   */
  async call<N extends CapabilityName>(
    name: N,
    input: CapabilityInput<N>,
    options: CallOptions = {},
  ): Promise<CapabilityOutput<N>> {
    const isOutput = (value: unknown): value is CapabilityOutput<N> => isRecord(value);
    const key = capabilityKinds[name] === 'operation' ? crypto.randomUUID() : undefined;
    const path = `/capabilities/${name}/${String(CAPABILITY_VERSION)}/call`;
    const body = key === undefined ? { input } : { input, idempotency_key: key };
    try {
      return validated(successOf(await this.request('POST', path, body)), isOutput, name);
    } catch (err) {
      if (!(err instanceof ApiError) || err.code !== 'confirmation_required') throw err;
      const consent = options.consent;
      const given = consent === true || (await this.confirmer(consent ?? `Confirm ${name}?`));
      if (!given) throw new ApiError({ code: 'cancelled', message: 'Not confirmed' });
      const challenge = challengeOf(err);
      // The daemon issues a challenge; the in-browser node has none and takes the page's own word.
      const confirmed = challenge === undefined ? { confirmed: true } : { confirmation: challenge };
      return validated(successOf(await this.request('POST', path, { ...body, ...confirmed })), isOutput, name);
    }
  }

  session(): Promise<SessionResponse> {
    return this.call('session.describe', {});
  }

  // ─── Folders ──────────────────────────────────────────────────────────────

  folderChildren(
    folder: string,
    path: string,
    pagination?: PaginationParams,
  ): Promise<CapabilityOutput<'folder.children'>> {
    return this.call('folder.children', {
      folder,
      path,
      ...(pagination?.limit !== undefined && { limit: pagination.limit }),
      ...(pagination?.cursor !== undefined && { cursor: pagination.cursor }),
    });
  }

  // ─── Streams ───────────────────────────────────────────────────────────────

  /**
   * Opens the stream a stream capability serves, as a WebSocket. A browser cannot set headers on a WebSocket, so the page asks
   * with its credentials for a single-use ticket and offers only that, in the subprotocol, when it connects: the credential
   * never appears in the URL. The node authorises the stream when the ticket is issued and again when it is used.
   */
  async openStream<N extends 'terminal.open' | 'process.open'>(name: N, input: CapabilityInput<N>): Promise<WebSocket> {
    if (this.bridgeClient !== null) {
      throw new Error('The in-browser node has no streams to open');
    }
    const issued = await this.request('POST', `/capabilities/${name}/${String(CAPABILITY_VERSION)}/stream`, input);
    if (!isRecord(issued) || typeof issued.protocol !== 'string') {
      throw new ApiError({ code: 'invalid_response', message: 'The daemon did not issue a stream ticket' });
    }
    const socket = new WebSocket(`${getBase().replace(/^http/, 'ws')}/v1/streams`, [issued.protocol]);
    socket.binaryType = 'arraybuffer';
    return socket;
  }

  // ─── Files ─────────────────────────────────────────────────────────────────

  /** The credential headers of a request the page sends itself, because its body is not JSON. */
  private credentialHeaders(): Record<string, string> {
    const token = this.getToken();
    if (token === null) return {};
    return { Authorization: `Bearer ${btoa(JSON.stringify(token))}`, 'X-Cascade-Bearer-Device': token.bearer };
  }

  /** The route of a content capability, which names the file in its `input` query and carries the bytes as the body. */
  private contentUrl(name: 'file.read' | 'file.write', folder: string, path: string): string {
    const input = encodeURIComponent(JSON.stringify({ folder, path }));
    return `${getBase()}/v1/capabilities/${name}/${String(CAPABILITY_VERSION)}/content?input=${input}`;
  }

  /** Download a file's content. In WASM mode, `path` is the Drive file ID. */
  downloadFile(folder: string, path: string): Promise<Response> {
    if (this.bridgeClient !== null) {
      // WASM mode: fetch directly from Drive API using the stored access token.
      return downloadDriveFile(path).then((blob) => new Response(blob));
    }
    return fetch(this.contentUrl('file.read', folder, path), { headers: this.credentialHeaders() });
  }

  /** Upload a new file. In WASM mode, `folder` is the backend ID and `path` is
   *  interpreted as the parent folder ID. `etag` is the version a replacement must land over. */
  uploadFile(folder: string, path: string, content: Blob, etag?: string): Promise<void> {
    if (this.bridgeClient !== null) {
      // WASM mode: upload directly to Drive API. `folder` is backend ID,
      // `path` is the parent Drive folder ID. The file name comes from the
      // Blob if available, or is generated.
      const name = content instanceof File ? content.name : `upload-${String(Date.now())}`;
      return uploadDriveFile(folder, path, name, content, content.type).then(() => undefined);
    }
    const headers = this.credentialHeaders();
    headers['Content-Type'] = content.type === '' ? 'application/octet-stream' : content.type;
    if (etag !== undefined) headers['If-Match'] = etag;
    return fetch(this.contentUrl('file.write', folder, path), { method: 'PUT', headers, body: content })
      .then(async (r) => {
        if (!r.ok) throw new ApiError(parseApiError(await r.json().catch(() => null)));
      });
  }

  /** Delete a file. In WASM mode, `path` is the Drive file ID. The caller has asked the person already. */
  async deleteFile(folder: string, path: string): Promise<void> {
    const bridge = this.bridgeClient;
    if (bridge !== null) {
      await deleteDriveFile(folder, path);
      await bridge.deleteFiles(folder, [path]);
      return;
    }
    await this.call('file.remove', { folder, path }, { consent: true });
  }

  /** Create a directory. Connected mode only. */
  createDir(folder: string, path: string): Promise<FileEntry> {
    return this.call('file.mkdir', { folder, path });
  }

  /** Move or rename an entry. Connected mode only. */
  moveEntry(folder: string, from: string, to: string): Promise<FileEntry> {
    return this.call('file.move', { folder, from, to });
  }

  // ─── Backends ─────────────────────────────────────────────────────────────

  backends(): Promise<CapabilityOutput<'backend.list'>> {
    return this.call('backend.list', {});
  }

  /** Register a backend via the WASM mutator channel (or POST in Connected mode). */
  registerBackend(id: string, type: string, handle?: unknown): Promise<void> {
    if (this.bridgeClient !== null) {
      return this.bridgeClient.registerBackend(id, type, handle);
    }
    return this.request('POST', '/backends', { id, type }).then(() => undefined);
  }

  /** Deregister a backend via the WASM mutator channel (or DELETE in Connected mode). */
  deregisterBackend(id: string): Promise<boolean> {
    if (this.bridgeClient !== null) {
      return this.bridgeClient.deregisterBackend(id);
    }
    return this.request('DELETE', `/backends/${encodeURIComponent(id)}`).then(() => true).catch(() => false);
  }

  /** Store an auth token for a provider via the WASM mutator channel (or POST in Connected mode). */
  storeAuthToken(provider: string, token: { scope: string; expiry: number }): Promise<void> {
    if (this.bridgeClient !== null) {
      return this.bridgeClient.storeAuthToken(provider, token);
    }
    return this.request('POST', `/auth/tokens/${encodeURIComponent(provider)}`, token).then(() => undefined);
  }

  /** Clear an auth token for a provider via the WASM mutator channel (or DELETE in Connected mode). */
  clearAuthToken(provider: string): Promise<boolean> {
    if (this.bridgeClient !== null) {
      return this.bridgeClient.clearAuthToken(provider);
    }
    return this.request('DELETE', `/auth/tokens/${encodeURIComponent(provider)}`).then(() => true).catch(() => false);
  }

  /** Insert or replace file entries in engine storage (WASM modes only). */
  upsertFiles(backendId: string, files: FileInput[]): Promise<void> {
    if (this.bridgeClient !== null) {
      return this.bridgeClient.upsertFiles(backendId, files);
    }
    return Promise.reject(new Error('upsertFiles is only available in WASM mode'));
  }

  /** Make a raw request through the bridge (WASM modes) or fetch (Connected mode). */
  rawRequest(method: 'GET' | 'POST' | 'PUT' | 'DELETE', path: string, body?: unknown): Promise<{ status: number; body: unknown }> {
    if (this.bridgeClient !== null) {
      return this.bridgeClient.request(method, path, body);
    }
    return this.request(method, path, body)
      .then((result) => ({ status: 200, body: result }))
      .catch((err: unknown) => {
        if (err instanceof ApiError) {
          return { status: 500, body: { error: err } };
        }
        return { status: 500, body: { error: String(err) } };
      });
  }
}

export const api = new ApiClient();
