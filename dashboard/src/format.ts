// Helper tampilan format durasi dan jam berbahasa Indonesia.

export function formatDuration(totalSeconds: number): string {
  const s = Math.max(0, Math.floor(totalSeconds));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const d = s % 60;
  if (h > 0) return `${h}j ${m}m ${d}d`;
  if (m > 0) return `${m}m ${d}d`;
  return `${d}d`;
}

export function formatClock(ts: number | null): string {
  if (ts === null) return '--:--';
  return new Date(ts * 1000).toLocaleTimeString('id-ID', {
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function todayString(): string {
  const now = new Date();
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

export function currentMonthString(): string {
  return todayString().slice(0, 7);
}
