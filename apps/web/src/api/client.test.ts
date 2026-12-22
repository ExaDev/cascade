import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ApiClient } from './client';
import { ApiError } from './types';

vi.mock('@/wasm/gdrive', () => ({
  downloadDriveFile: vi.fn(),
  uploadDriveFile: vi.fn(),
  deleteDriveFile: vi.fn(),
}));

interface Sent {
  url: string;
  body: Record<string, unknown>;
}

const sent: Sent[] = [];
const answers: { status: number; body: unknown }[] = [];

function respond(status: number, body: unknown): void {
  answers.push({ status, body });
}

function success(value: unknown): unknown {
  return { outcome: { Success: value } };
}

beforeEach(() => {
  sent.length = 0;
  answers.length = 0;
  // The client reads the daemon's address and the stored token from local storage, which holds neither here.
  vi.stubGlobal('localStorage', { getItem: () => null });
  vi.stubGlobal('fetch', (url: string, init: RequestInit) => {
    const text = typeof init.body === 'string' ? init.body : '{}';
    const parsed: unknown = JSON.parse(text);
    sent.push({ url, body: typeof parsed === 'object' && parsed !== null ? Object.fromEntries(Object.entries(parsed)) : {} });
    const answer = answers.shift();
    if (answer === undefined) return Promise.reject(new Error('no answer queued'));
    return Promise.resolve(new Response(JSON.stringify(answer.body), { status: answer.status }));
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('ApiClient.call', () => {
  it('posts a query to its capability route and returns the successful outcome', async () => {
    respond(200, success({ pins: [] }));
    const result = await new ApiClient().call('pin.list', {});
    expect(result).toEqual({ pins: [] });
    expect(sent).toHaveLength(1);
    expect(sent[0]?.url).toBe('/v1/capabilities/pin.list/1/call');
    expect(sent[0]?.body).toEqual({ input: {} });
  });

  it('gives an operation an idempotency key and a query none', async () => {
    respond(200, success({ path_glob: 'a', changed: true }));
    await new ApiClient().call('pin.add', { path_glob: 'a' });
    expect(typeof sent[0]?.body.idempotency_key).toBe('string');
    expect(sent[0]?.body.input).toEqual({ path_glob: 'a' });
  });

  it('throws a capability failure with the capability code', async () => {
    respond(200, { outcome: { Error: { code: 'not_found', message: 'no such folder' } }, failed: true });
    const failure = new ApiClient().call('folder.entry', { folder: 'f', path: 'p' });
    await expect(failure).rejects.toMatchObject({ code: 'not_found', message: 'no such folder' });
  });

  it('says an unknown outcome is unknown, never a success or a plain failure', async () => {
    respond(200, { outcome: { Unknown: { reason: 'interrupted' } }, uncertain: true });
    const failure = new ApiClient().call('pin.add', { path_glob: 'a' });
    await expect(failure).rejects.toMatchObject({ code: 'outcome_unknown' });
  });

  it('reads the error of a refused request', async () => {
    respond(422, { error: { code: 'invalid_input', message: 'bad input', detail: 'path_glob is required' } });
    const failure = new ApiClient().call('pin.add', { path_glob: '' });
    const error: unknown = await failure.catch((err: unknown) => err);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ code: 'invalid_input', details: 'path_glob is required' });
  });

  it('repeats a call that needs consent with the challenge, under the same key, once the person agrees', async () => {
    respond(428, { error: { code: 'confirmation_required', message: 'confirmation is required', detail: { challenge: 'c1' } } });
    respond(200, success({ revoked: true }));
    const client = new ApiClient();
    const asked: string[] = [];
    client.setConfirmer((question) => {
      asked.push(question);
      return true;
    });
    const result = await client.call('grant.revoke', { id: 3 }, { consent: 'Revoke grant 3?' });
    expect(result).toEqual({ revoked: true });
    expect(asked).toEqual(['Revoke grant 3?']);
    expect(sent).toHaveLength(2);
    expect(sent[1]?.body.confirmation).toBe('c1');
    expect(sent[1]?.body.idempotency_key).toBe(sent[0]?.body.idempotency_key);
  });

  it('does not repeat a call the person declines', async () => {
    respond(428, { error: { code: 'confirmation_required', message: 'confirmation is required', detail: { challenge: 'c1' } } });
    const client = new ApiClient();
    client.setConfirmer(() => false);
    const failure = client.call('grant.revoke', { id: 3 });
    await expect(failure).rejects.toMatchObject({ code: 'cancelled' });
    expect(sent).toHaveLength(1);
  });

  it('skips the question when the caller has already asked, and takes the node at its word where it issues no challenge', async () => {
    respond(428, { error: { code: 'confirmation_required', message: 'confirmation is required' } });
    respond(200, success({ folder: 'f', path: 'p' }));
    const client = new ApiClient();
    client.setConfirmer(() => {
      throw new Error('must not ask');
    });
    await client.call('file.remove', { folder: 'f', path: 'p' }, { consent: true });
    expect(sent[1]?.body.confirmed).toBe(true);
  });
});

describe('ApiClient file content', () => {
  it('reads and writes a file through the content capabilities, naming it in the input query', async () => {
    respond(200, {});
    respond(200, {});
    const client = new ApiClient();
    await client.downloadFile('p2p-docs', 'a b.txt');
    await client.uploadFile('p2p-docs', 'a b.txt', new Blob(['hi'], { type: 'text/plain' }), '"v1"');
    const input = encodeURIComponent(JSON.stringify({ folder: 'p2p-docs', path: 'a b.txt' }));
    expect(sent.map((request) => request.url)).toEqual([
      `/v1/capabilities/file.read/1/content?input=${input}`,
      `/v1/capabilities/file.write/1/content?input=${input}`,
    ]);
  });

  it('refuses an upload the daemon refused, with the daemon\'s code', async () => {
    respond(412, { error: { code: 'precondition_failed', message: 'the version moved' } });
    const failure = new ApiClient().uploadFile('f', 'p', new Blob(['x']), '"old"');
    await expect(failure).rejects.toMatchObject({ code: 'precondition_failed' });
  });
});

describe('ApiClient.openStream', () => {
  it('asks for a ticket with the stream input and offers only the ticket when it connects', async () => {
    const opened: { url: string; protocols: string | string[] | undefined }[] = [];
    class FakeSocket {
      binaryType = 'blob';
      constructor(url: string, protocols?: string | string[]) {
        opened.push({ url, protocols });
      }
    }
    vi.stubGlobal('WebSocket', FakeSocket);
    respond(201, { ticket: 't1', protocol: 'herald.ticket.t1', expires_in: 30 });
    const socket = await new ApiClient().openStream('terminal.open', { folder: 'work', cols: 80, rows: 24 });
    expect(sent[0]?.url).toBe('/v1/capabilities/terminal.open/1/stream');
    expect(sent[0]?.body).toEqual({ folder: 'work', cols: 80, rows: 24 });
    expect(opened).toEqual([{ url: '/v1/streams', protocols: ['herald.ticket.t1'] }]);
    expect(socket.binaryType).toBe('arraybuffer');
  });

  it('reports a daemon that issued no ticket', async () => {
    respond(201, {});
    await expect(new ApiClient().openStream('terminal.open', { folder: 'work' })).rejects.toBeInstanceOf(ApiError);
  });
});
