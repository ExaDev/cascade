import { useEffect, useState } from 'preact/hooks';
import { api } from '@/api/client';
import type { ShareEntry, SharePosture } from '@/api/types';
import { ErrorBanner, Spinner } from '@/components';

function postureBadgeClass(posture: SharePosture): string {
  if (posture === 'read-only') return 'badge badge-read';
  if (posture === 'write-only') return 'badge badge-write';
  return 'badge badge-readwrite';
}

export function SharesPage() {
  const [shares, setShares] = useState<ShareEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.call('share.list', {})
      .then((r) => { setShares(r.shares); })
      .catch((err: unknown) => { setError(err instanceof Error ? err.message : String(err)); })
      .finally(() => { setLoading(false); });
  }, []);

  async function revoke(share: ShareEntry, folder: string) {
    try {
      await api.call(
        'share.revoke',
        { folder, peer: share.peer },
        { consent: `Withdraw everything ${share.peer} was shared over ${folder}?` },
      );
      setShares((prev) => prev.filter((s) => s !== share));
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  if (loading) return <Spinner />;

  return (
    <div class="shares-page">
      <h2>Shares</h2>
      {error !== null && error !== '' && <ErrorBanner message={error} onDismiss={() => { setError(null); }} />}
      {shares.length === 0 ? (
        <p class="muted">No shares configured.</p>
      ) : (
        <table>
          <thead>
            <tr>
              <th>Peer</th>
              <th>Folder</th>
              <th>Posture</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {shares.map((s) => (
              <tr key={`${s.peer}/${s.scope}`}>
                <td><code>{s.peer}</code></td>
                <td><code>{s.folder ?? s.scope}</code></td>
                <td>
                  <span class={postureBadgeClass(s.posture)}>{s.posture}</span>
                </td>
                <td>
                  {s.folder === undefined || s.folder === null ? (
                    <span class="muted">Revoke on the Grants page</span>
                  ) : (
                    <button class="danger" onClick={() => void revoke(s, s.folder ?? s.scope)}>
                      Revoke
                    </button>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}
