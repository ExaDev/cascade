import { useEffect, useRef, useState } from 'preact/hooks';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import '@xterm/xterm/css/xterm.css';
import { ErrorBanner, Spinner } from '@/components';
import { api } from '@/api/client';
import { ApiError } from '@/api/types';

interface ServerMessage {
  type: string;
  code?: number | null;
  signal?: number | null;
  message?: string;
}

function isServerMessage(value: unknown): value is ServerMessage {
  if (typeof value !== 'object' || value === null) return false;
  return 'type' in value && typeof value.type === 'string';
}

/** The text of a control message the page sends the node. */
function control(message: { type: 'resize'; cols: number; rows: number } | { type: 'signal'; signal: number }): string {
  return JSON.stringify(message);
}

/** The signal that asks a session to end: SIGTERM. */
const TERMINATE = 15;

export function TerminalPage() {
  const [folder, setFolder] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [connected, setConnected] = useState(false);
  const [exited, setExited] = useState(false);
  const [connecting, setConnecting] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const wsRef = useRef<WebSocket | null>(null);
  // Cleanup thunks for the current session's disposables + listeners.
  const cleanupRef = useRef<(() => void)[]>([]);

  // Tear down any live session on unmount.
  useEffect(() => () => {
    for (const cleanup of cleanupRef.current) cleanup();
    cleanupRef.current = [];
  }, []);

  function teardown() {
    for (const cleanup of cleanupRef.current) cleanup();
    cleanupRef.current = [];
    if (wsRef.current !== null && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.close();
    }
    if (termRef.current !== null) {
      termRef.current.dispose();
      termRef.current = null;
    }
    wsRef.current = null;
    setConnected(false);
  }

  async function connect() {
    if (containerRef.current === null) return;
    const trimmed = folder.trim();
    // A terminal runs code, so exec:pty is authorised over a specific folder
    // (never node-wide); the root folds to node-wide and is refused.
    if (trimmed === '' || trimmed === '/') {
      setError('Enter a specific folder to open the terminal in.');
      return;
    }
    setConnecting(true);
    setError(null);

    const term = new Terminal({
      cursorBlink: true,
      fontSize: 14,
      fontFamily: 'Menlo, Monaco, "Courier New", monospace',
      cols: 80,
      rows: 24,
    });
    termRef.current = term;

    const fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.open(containerRef.current);
    fitAddon.fit();

    // The terminal capability issues a single-use ticket for the stream, so the real credential, which grants code
    // execution, never reaches the WebSocket URL, access logs or proxy history.
    let ws: WebSocket;
    try {
      ws = await api.openStream('terminal.open', { folder: trimmed, cols: term.cols, rows: term.rows });
    } catch (err) {
      term.dispose();
      termRef.current = null;
      setError(err instanceof ApiError ? err.message : 'Could not reach the daemon to open the terminal.');
      setConnecting(false);
      return;
    }
    wsRef.current = ws;

    ws.onmessage = (event) => {
      if (event.data instanceof ArrayBuffer) {
        // Output: one byte names the stream (0 standard output, 1 standard error), then the bytes.
        term.write(new Uint8Array(event.data, 1));
        return;
      }
      if (typeof event.data !== 'string') return;
      let msg: unknown;
      try {
        msg = JSON.parse(event.data);
      } catch {
        return;
      }
      if (!isServerMessage(msg)) return;

      switch (msg.type) {
        case 'ready':
          setConnected(true);
          break;
        case 'exited':
          setExited(true);
          term.write(`\r\n[process exited${msg.code !== null && msg.code !== undefined ? ` code ${String(msg.code)}` : ''}]\r\n`);
          break;
        case 'error':
          setError(msg.message ?? 'Unknown error');
          break;
        default:
          break;
      }
    };

    ws.onerror = () => {
      setError('The terminal stream failed. The daemon may not have exec enabled, or the ticket was rejected.');
    };

    ws.onclose = () => {
      setConnected(false);
      setConnecting(false);
    };

    const disposable = term.onData((data) => {
      if (ws.readyState === WebSocket.OPEN) {
        ws.send(new TextEncoder().encode(data));
      }
    });

    const resizeDisposable = term.onResize(({ cols, rows }) => {
      if (ws.readyState === WebSocket.OPEN) {
        ws.send(control({ type: 'resize', cols, rows }));
      }
    });

    const handleResize = () => {
      fitAddon.fit();
    };
    window.addEventListener('resize', handleResize);

    cleanupRef.current = [
      () => { disposable.dispose(); },
      () => { resizeDisposable.dispose(); },
      () => { window.removeEventListener('resize', handleResize); },
      () => {
        if (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING) {
          ws.close();
        }
      },
      () => { term.dispose(); },
    ];
  }

  function handleDisconnect() {
    if (wsRef.current !== null && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(control({ type: 'signal', signal: TERMINATE }));
    }
    teardown();
  }

  const showTerminal = connecting || connected;

  return (
    <div class="terminal-page">
      <h2>Terminal</h2>
      {error !== null && (
        <ErrorBanner message={error} onDismiss={() => { setError(null); }} />
      )}
      {!showTerminal && (
        <form
          class="terminal-toolbar"
          onSubmit={(e) => {
            e.preventDefault();
            void connect();
          }}
        >
          <input
            type="text"
            placeholder="folder to open the terminal in, e.g. work"
            value={folder}
            onInput={(e) => { setFolder(e.currentTarget.value); }}
            style="flex:1;min-width:12rem"
          />
          <button type="submit" class="primary">Connect</button>
        </form>
      )}
      {showTerminal && !exited && !connected && <Spinner />}
      {exited && <p class="muted">Session ended.</p>}
      {showTerminal && (
        <>
          <div class="terminal-toolbar">
            <button class="secondary" onClick={() => { handleDisconnect(); }}>
              Disconnect
            </button>
          </div>
          <div ref={containerRef} class="terminal-container" />
        </>
      )}
    </div>
  );
}
