import {useCallback, useEffect, useState} from 'react';
import {
  CalendarDays,
  Clock,
  Crosshair,
  LayoutGrid,
  Music,
  NotebookPen,
  Pause,
  Play,
  RefreshCw,
  ShieldCheck,
  Trash2,
  type LucideIcon,
} from 'lucide-react';
import {getDaySummary, getMonthSummary, getStatus, sendControl} from './api';
import {currentMonthString, formatClock, formatDuration, todayString} from './format';
import type {DaySummary, HarikuStatus, MonthSummary} from './types';
import logoUrl from './assets/logo.png';

function Tile({
  id,
  title,
  icon: Icon,
  className = '',
  children,
}: {
  id: string;
  title: string;
  icon: LucideIcon;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <section
      id={id}
      className={`flex scroll-mt-24 flex-col gap-4 rounded-3xl p-5 shadow-[0_4px_16px_rgba(29,29,31,0.06)] ring-1 ring-black/5 ${className}`}
    >
      <header className="flex items-center gap-2">
        <span className="rounded-full bg-white/70 p-1.5 ring-1 ring-black/5">
          <Icon size={16} aria-hidden />
        </span>
        <h2 className="text-sm font-semibold tracking-tight">{title}</h2>
      </header>
      {children}
    </section>
  );
}

function BarRow({
  label,
  sub,
  seconds,
  max,
  barClass,
}: {
  label: string;
  sub?: string;
  seconds: number;
  max: number;
  barClass: string;
}) {
  const pct = max > 0 ? Math.min(100, (seconds / max) * 100) : 0;
  return (
    <li>
      <div className="flex items-baseline justify-between gap-3">
        <span className="min-w-0 truncate text-sm font-medium">{label}</span>
        <span className="shrink-0 font-mono text-sm tabular-nums">{formatDuration(seconds)}</span>
      </div>
      {sub ? <p className="truncate text-xs text-black/55">{sub}</p> : null}
      <div className="mt-1.5 h-2.5 overflow-hidden rounded-full bg-black/10">
        <div className={`h-full rounded-full ${barClass}`} style={{width: `${pct}%`}} />
      </div>
    </li>
  );
}

function StatMini({label, value}: {label: string; value: string}) {
  return (
    <div className="rounded-2xl bg-white/60 p-3 ring-1 ring-black/5">
      <p className="text-[11px] font-medium tracking-wide text-black/55 uppercase">{label}</p>
      <p className="mt-0.5 font-mono text-base font-bold tabular-nums">{value}</p>
    </div>
  );
}

export default function App() {
  const [selectedDay, setSelectedDay] = useState(todayString());
  const [selectedMonth, setSelectedMonth] = useState(currentMonthString());
  const [day, setDay] = useState<DaySummary | null>(null);
  const [month, setMonth] = useState<MonthSummary | null>(null);
  const [status, setStatus] = useState<HarikuStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshedAt, setRefreshedAt] = useState<Date | null>(null);
  const [mood, setMood] = useState('');
  const [noteBody, setNoteBody] = useState('');
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [busy, setBusy] = useState(false);

  const load = useCallback(
    async (silent = false) => {
      if (!silent) setLoading(true);
      try {
        const [d, m, s] = await Promise.all([
          getDaySummary(selectedDay),
          getMonthSummary(selectedMonth),
          getStatus(),
        ]);
        setDay(d);
        setMonth(m);
        setStatus(s);
        setError(null);
        setRefreshedAt(new Date());
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    },
    [selectedDay, selectedMonth],
  );

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    const timer = window.setInterval(() => void load(true), 15_000);
    return () => window.clearInterval(timer);
  }, [load]);

  const control = useCallback(
    async (command: Record<string, unknown>) => {
      setBusy(true);
      try {
        const resp = await sendControl(command);
        if (!resp.ok) setError(resp.message);
        else setError(null);
      } catch (e) {
        setError(String(e));
      } finally {
        setBusy(false);
        await load(true);
      }
    },
    [load],
  );

  const saveNote = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!noteBody.trim()) return;
    await control({
      command: 'note_add',
      day: selectedDay,
      mood: mood.trim() ? mood.trim() : null,
      body: noteBody.trim(),
    });
    setNoteBody('');
    setMood('');
  };

  const maxAppSeconds = day?.top_apps[0]?.seconds ?? 0;
  const maxTrackSeconds = day?.top_tracks[0]?.played_seconds ?? 0;
  const maxOpenedSeconds = day?.opened_apps?.[0]?.seconds ?? 0;
  const paused = status?.paused ?? false;
  const navItems = [
    ['Hari Ini', 'hari-ini'],
    ['Musik', 'musik'],
    ['Aplikasi', 'aplikasi'],
    ['Bulan Ini', 'bulan-ini'],
    ['Jurnal', 'jurnal'],
    ['Privasi', 'privasi'],
  ] as const;

  if (loading && !day) {
    return (
      <main className="flex min-h-screen items-center justify-center">
        <p className="font-mono text-sm text-black/60">Memuat Hariku...</p>
      </main>
    );
  }

  return (
    <main className="mx-auto w-full max-w-[1200px] px-4 pt-5 pb-10 sm:px-6">
      <header className="mb-5 flex flex-wrap items-center gap-3">
        <img src={logoUrl} alt="" className="h-9 w-9 rounded-xl ring-1 ring-black/10" />
        <h1 className="text-2xl font-bold tracking-tight">Hariku</h1>
        <nav aria-label="Bagian dashboard" className="flex flex-wrap gap-1.5">
          {navItems.map(([label, id]) => (
            <a
              key={id}
              href={`#${id}`}
              className="flex min-h-9 items-center rounded-full bg-white px-3 text-sm ring-1 ring-black/10 transition-transform duration-150 hover:scale-[1.03]"
            >
              {label}
            </a>
          ))}
        </nav>
        <div className="ms-auto flex flex-wrap items-center gap-2">
          <label className="sr-only" htmlFor="pick-day">Tanggal</label>
          <input
            id="pick-day"
            type="date"
            value={selectedDay}
            onChange={(e) => setSelectedDay(e.target.value)}
            className="min-h-11 rounded-full bg-white px-3 font-mono text-sm ring-1 ring-black/10"
          />
          <label className="sr-only" htmlFor="pick-month">Bulan</label>
          <input
            id="pick-month"
            type="month"
            value={selectedMonth}
            onChange={(e) => setSelectedMonth(e.target.value)}
            className="min-h-11 rounded-full bg-white px-3 font-mono text-sm ring-1 ring-black/10"
          />
          <button
            type="button"
            onClick={() => void load()}
            className="flex min-h-11 items-center gap-1.5 rounded-full bg-[#1D1D1F] px-4 text-sm font-medium text-white transition-transform duration-150 hover:scale-[1.03] disabled:opacity-50"
            disabled={busy}
          >
            <RefreshCw size={15} aria-hidden /> Segarkan
          </button>
        </div>
      </header>

      {error ? (
        <p role="alert" className="mb-4 rounded-2xl bg-red-100 p-4 text-sm ring-1 ring-red-300">
          {error} Pastikan daemon Hariku berjalan, cek lewat terminal: hariku status
        </p>
      ) : null}

      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
        <Tile id="hari-ini" title={`Hari Ini, ${selectedDay}`} icon={Clock} className="bg-[#FFD66B] xl:col-span-2 xl:row-span-2">
          <p className="font-mono text-5xl font-bold tracking-tight tabular-nums md:text-6xl">
            {formatDuration(day?.active_seconds ?? 0)}
          </p>
          <p className="text-sm text-black/65">
            waktu aktif di aplikasi. Rentang aktif {formatClock(day?.first_active_at ?? null)} sampai {formatClock(day?.last_active_at ?? null)}.
          </p>
          <div className="mt-auto grid grid-cols-3 gap-2">
            <StatMini label="Laptop menyala" value={formatDuration(day?.laptop_on_seconds ?? 0)} />
            <StatMini label="Idle" value={formatDuration(day?.idle_seconds ?? 0)} />
            <StatMini label="Segmen fokus" value={String(day?.top_apps.reduce((a, t) => a + t.segments, 0) ?? 0)} />
          </div>
        </Tile>

        <Tile id="berlangsung" title="Sedang Berlangsung" icon={Crosshair} className="bg-white xl:col-span-2">
          {status?.current_focus ? (
            <div className="min-w-0">
              <p className="truncate text-lg font-semibold">{status.current_focus[0]}</p>
              <p className="truncate text-sm text-black/55">{status.current_focus[1] ?? 'tanpa judul window'}</p>
            </div>
          ) : (
            <p className="text-sm text-black/55">Belum ada fokus yang tercatat. Buka aplikasi apa pun dan tunggu sebentar.</p>
          )}
          <div className="mt-auto flex flex-wrap items-center gap-2">
            <span className="inline-flex items-center gap-1.5 rounded-full bg-black/5 px-3 py-1.5 text-xs font-medium ring-1 ring-black/5">
              <span className={`h-2 w-2 rounded-full ${paused ? 'bg-zinc-400' : 'animate-pulse bg-green-500'}`} aria-hidden />
              {paused ? 'Perekaman dijeda' : 'Merekam'}
            </span>
            <button
              type="button"
              disabled={busy || !status}
              onClick={() => void control({command: paused ? 'resume' : 'pause'})}
              className="flex min-h-11 items-center gap-1.5 rounded-full bg-[#1D1D1F] px-4 text-sm font-medium text-white transition-transform duration-150 hover:scale-[1.03] disabled:opacity-50"
            >
              {paused ? <Play size={15} aria-hidden /> : <Pause size={15} aria-hidden />}
              {paused ? 'Lanjutkan' : 'Jeda perekaman'}
            </button>
          </div>
        </Tile>

        <Tile id="musik" title="Musik" icon={Music} className="bg-[#FFE0D6] xl:col-span-2">
          {status?.now_playing ? (
            <div className="rounded-2xl bg-white/70 p-3 ring-1 ring-black/5">
              <p className="text-[11px] font-medium tracking-wide text-black/55 uppercase">Sedang diputar</p>
              <p className="truncate font-semibold">{status.now_playing.title}</p>
              <p className="truncate text-sm text-black/60">
                {status.now_playing.artist} · <span className="font-mono">{status.now_playing.player}</span>
              </p>
            </div>
          ) : (
            <p className="text-sm text-black/55">Tidak ada lagu yang sedang tercatat dari player MPRIS mana pun.</p>
          )}
          {day && day.top_tracks.length > 0 ? (
            <ul className="flex flex-col gap-3">
              {day.top_tracks.slice(0, 5).map((t) => (
                <BarRow
                  key={`${t.title}-${t.artist}`}
                  label={t.title}
                  sub={`${t.artist || 'tanpa artis'} · plays ${t.plays} · skip ${t.skips} · replay ${t.replays}`}
                  seconds={t.played_seconds}
                  max={maxTrackSeconds}
                  barClass="bg-[#FF5A4E]"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada musik tercatat pada hari ini.</p>
          )}
        </Tile>

        <Tile id="aplikasi" title="Aplikasi Teratas Hari Ini" icon={LayoutGrid} className="bg-[#DBEAFE] xl:col-span-2">
          {day && day.top_apps.length > 0 ? (
            <ul className="flex flex-col gap-3">
              {day.top_apps.slice(0, 6).map((app) => (
                <BarRow
                  key={app.app_id}
                  label={app.app_id}
                  sub={app.example_title ?? 'judul privat atau tanpa judul'}
                  seconds={app.seconds}
                  max={maxAppSeconds}
                  barClass="bg-[#2563EB]"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada fokus aplikasi tercatat. Durasi fokus muncul setelah ekstensi GNOME aktif.</p>
          )}
          <h3 className="mt-1 text-xs font-semibold tracking-wide text-black/55 uppercase">Semua aplikasi yang terbuka</h3>
          {day && day.opened_apps && day.opened_apps.length > 0 ? (
            <ul className="flex flex-col gap-3">
              {day.opened_apps.slice(0, 6).map((app) => (
                <BarRow
                  key={app.app_id}
                  label={app.app_id}
                  sub={`terbuka ${app.sessions}x, termasuk aplikasi di latar belakang`}
                  seconds={app.seconds}
                  max={maxOpenedSeconds}
                  barClass="bg-[#0EA5E9]"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada aplikasi terbuka yang tercatat pada hari ini.</p>
          )}
        </Tile>

        <Tile id="bulan-ini" title={`Bulan Ini, ${selectedMonth}`} icon={CalendarDays} className="bg-[#D9F7E8] xl:col-span-2">
          <div className="grid grid-cols-2 gap-2">
            <StatMini label="Total aktif" value={formatDuration(month?.focus_seconds ?? 0)} />
            <StatMini label="Musik didengar" value={formatDuration(month?.music_seconds ?? 0)} />
            <StatMini label="Laptop menyala" value={formatDuration(month?.laptop_on_seconds ?? 0)} />
            <StatMini label="Hari aktif" value={`${month?.active_days ?? 0} hari`} />
          </div>
          <div className="text-sm">
            <p className="truncate">
              <span className="text-black/55">Lagu bulan ini: </span>
              <span className="font-semibold">{month?.top_tracks[0] ? `${month.top_tracks[0].title} - ${month.top_tracks[0].artist}` : 'belum ada'}</span>
            </p>
            <p className="truncate">
              <span className="text-black/55">Artis bulan ini: </span>
              <span className="font-semibold">{month?.top_artists[0]?.artist ?? 'belum ada'}</span>
            </p>
            <p className="truncate">
              <span className="text-black/55">Aplikasi bulan ini: </span>
              <span className="font-mono font-semibold">{month?.top_apps[0]?.app_id ?? 'belum ada'}</span>
            </p>
          </div>
        </Tile>

        <Tile id="jurnal" title="Jurnal Hari Ini" icon={NotebookPen} className="bg-[#FFE3F1] xl:col-span-2">
          {day && day.notes.length > 0 ? (
            <ul className="flex flex-col gap-2">
              {day.notes.map((n, i) => (
                <li key={`${n.created_at}-${i}`} className="rounded-2xl bg-white/70 p-3 text-sm ring-1 ring-black/5">
                  {n.mood ? (
                    <span className="mr-2 rounded-full bg-[#FF8FB5] px-2 py-0.5 text-xs font-semibold text-white">{n.mood}</span>
                  ) : null}
                  {n.body}
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada catatan. Tulis satu supaya hari ini punya penanda.</p>
          )}
          <form onSubmit={saveNote} className="mt-auto flex flex-col gap-2">
            <label className="text-xs font-medium text-black/60" htmlFor="note-mood">Mood (opsional)</label>
            <input
              id="note-mood"
              value={mood}
              onChange={(e) => setMood(e.target.value)}
              placeholder="misal senang, lelah, fokus"
              className="min-h-11 rounded-2xl bg-white px-3 text-sm ring-1 ring-black/10"
            />
            <label className="text-xs font-medium text-black/60" htmlFor="note-body">Catatan</label>
            <textarea
              id="note-body"
              value={noteBody}
              onChange={(e) => setNoteBody(e.target.value)}
              rows={2}
              placeholder="Hari ini kubuat apa saja..."
              className="rounded-2xl bg-white px-3 py-2 text-sm ring-1 ring-black/10"
            />
            <button
              type="submit"
              disabled={busy || !noteBody.trim()}
              className="min-h-11 rounded-full bg-[#1D1D1F] px-4 text-sm font-medium text-white transition-transform duration-150 hover:scale-[1.03] disabled:opacity-50"
            >
              Simpan jurnal
            </button>
          </form>
        </Tile>

        <Tile id="privasi" title="Privasi dan Data" icon={ShieldCheck} className="bg-[#E9E4FF] xl:col-span-4">
          <div className="flex flex-wrap items-start gap-x-8 gap-y-3 text-sm">
            <div>
              <p className="font-medium">Aplikasi privat (judul window tidak disimpan)</p>
              {status && status.private_apps.length > 0 ? (
                <div className="mt-1.5 flex flex-wrap gap-1.5">
                  {status.private_apps.map((app) => (
                    <span key={app} className="rounded-full bg-white/80 px-2.5 py-1 font-mono text-xs ring-1 ring-black/5">{app}</span>
                  ))}
                </div>
              ) : (
                <p className="mt-1 text-black/55">Belum ada. Kelola lewat terminal: hariku private add APP_ID</p>
              )}
            </div>
            <div>
              <p className="font-medium">Player MPRIS terbaca</p>
              {status && status.known_players.length > 0 ? (
                <div className="mt-1.5 flex flex-wrap gap-1.5">
                  {status.known_players.map((p) => (
                    <span key={p} className="rounded-full bg-white/80 px-2.5 py-1 font-mono text-xs ring-1 ring-black/5">{p}</span>
                  ))}
                </div>
              ) : (
                <p className="mt-1 text-black/55">Tidak ada player yang sedang terbuka.</p>
              )}
            </div>
            <p className="max-w-sm text-black/60">
              Semua data tersimpan lokal di SQLite pada mesin ini, tanpa cloud dan tanpa merekam isi ketikan.
            </p>
          </div>
          <div className="mt-auto flex flex-wrap items-center gap-2">
            {!confirmDelete ? (
              <button
                type="button"
                disabled={busy}
                onClick={() => setConfirmDelete(true)}
                className="flex min-h-11 items-center gap-1.5 rounded-full bg-white px-4 text-sm font-medium text-red-700 ring-1 ring-red-300 transition-transform duration-150 hover:scale-[1.03] disabled:opacity-50"
              >
                <Trash2 size={15} aria-hidden /> Hapus data {selectedDay}
              </button>
            ) : (
              <>
                <span className="text-sm font-medium">Yakin hapus permanen data {selectedDay}, termasuk jurnal hari itu?</span>
                <button
                  type="button"
                  disabled={busy}
                  onClick={async () => {
                    await control({command: 'delete_day', day: selectedDay});
                    setConfirmDelete(false);
                  }}
                  className="min-h-11 rounded-full bg-red-600 px-4 text-sm font-medium text-white disabled:opacity-50"
                >
                  Ya, hapus permanen
                </button>
                <button
                  type="button"
                  onClick={() => setConfirmDelete(false)}
                  className="min-h-11 rounded-full bg-white px-4 text-sm font-medium ring-1 ring-black/10"
                >
                  Batal
                </button>
              </>
            )}
          </div>
        </Tile>
      </div>

      <footer className="mt-5 flex flex-wrap justify-between gap-2 text-xs text-black/50">
        <span>Hariku mencatat lokal tanpa cloud.</span>
        <span>
          Terakhir diperbarui{' '}
          <span className="font-mono tabular-nums">
            {refreshedAt ? refreshedAt.toLocaleTimeString('id-ID') : '--:--:--'}
          </span>
        </span>
      </footer>
    </main>
  );
}
