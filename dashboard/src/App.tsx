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
  variantClass = '',
  headerExtra,
  children,
}: {
  id: string;
  title: string;
  icon: LucideIcon;
  className?: string;
  variantClass?: string;
  headerExtra?: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <section
      id={id}
      className={`bento-card ${variantClass} flex scroll-mt-24 flex-col gap-4 rounded-3xl p-[22px] ${className}`}
    >
      <header className="flex items-center gap-2">
        <span className="rounded-full bg-white/70 p-1.5 ring-1 ring-black/5">
          <Icon size={16} aria-hidden />
        </span>
        <h2 className="font-display text-[15px] font-bold tracking-tight">{title}</h2>
        {headerExtra ? <div className="ms-auto">{headerExtra}</div> : null}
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
  insetClass = 'bg-white/70 ring-black/5',
}: {
  label: string;
  sub?: string;
  seconds: number;
  max: number;
  barClass: string;
  insetClass?: string;
}) {
  const pct = max > 0 ? Math.min(100, (seconds / max) * 100) : 0;
  return (
    <li className={`rounded-[14px] p-3 ring-1 ${insetClass}`}>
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

function StatMini({
  label,
  value,
  className = 'bg-white/60 ring-black/5',
}: {
  label: string;
  value: string;
  className?: string;
}) {
  return (
    <div className={`rounded-[14px] p-3 ring-1 ${className}`}>
      <p className="text-[11px] font-semibold tracking-wide text-black/55 uppercase">{label}</p>
      <p className="mt-0.5 font-display text-xl font-bold tabular-nums">{value}</p>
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
  const [journalEditing, setJournalEditing] = useState(false);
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
    setJournalEditing(false);
  };

  const maxAppSeconds = day?.top_apps[0]?.seconds ?? 0;
  const maxTrackSeconds = day?.top_tracks[0]?.played_seconds ?? 0;
  const maxOpenedSeconds = day?.opened_apps?.[0]?.seconds ?? 0;
  const focusPct =
    day && day.laptop_on_seconds > 0
      ? Math.round((day.active_seconds / day.laptop_on_seconds) * 100)
      : 0;
  const paused = status?.paused ?? false;
  const navItems = [
    ['Hari Ini', 'hari-ini'],
    ['Musik', 'musik'],
    ['Aplikasi', 'aplikasi'],
    ['Bulan Ini', 'bulan-ini'],
    ['Jurnal', 'jurnal'],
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
        <h1 className="font-display text-2xl font-bold tracking-tight">Hariku</h1>
        <nav aria-label="Bagian dashboard" className="flex flex-wrap gap-1.5">
          {navItems.map(([label, id], i) => (
            <a
              key={id}
              href={`#${id}`}
              className={`flex min-h-9 items-center rounded-full px-3.5 text-sm font-medium ring-1 transition-transform duration-150 hover:scale-[1.03] ${i === 0 ? 'bg-[#171614] text-white ring-[#171614]' : 'bg-white ring-black/10'}`}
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

      <div className="grid gap-[18px] md:grid-cols-2 xl:grid-cols-4">
        <Tile
          id="hari-ini"
          title={`Hari Ini, ${selectedDay}`}
          icon={Clock}
          variantClass="bento-card--butter"
          className="bg-[#FFE382] xl:col-span-2 xl:row-span-2"
          headerExtra={
            <span className="rounded-full bg-[#FFF2C2] px-2.5 py-1 font-mono text-xs font-bold text-[#6E4F00] ring-1 ring-[#E8C95E]">
              Fokus {focusPct}%
            </span>
          }
        >
          <p className="font-display text-6xl font-bold tracking-tight tabular-nums md:text-7xl">
            {formatDuration(day?.active_seconds ?? 0)}
          </p>
          <p className="text-sm text-black/65">
            waktu aktif di aplikasi. Rentang aktif {formatClock(day?.first_active_at ?? null)} sampai {formatClock(day?.last_active_at ?? null)}.
          </p>
          <div className="flex h-16 items-end gap-2 rounded-[14px] bg-[#FFF2C2] px-4 py-3 ring-1 ring-[#E8C95E]/70" aria-label="Distribusi aplikasi teratas hari ini">
            {day && day.top_apps && day.top_apps.length > 0 ? (
              day.top_apps.slice(0, 10).map((app, i) => (
                <span
                  key={app.app_id}
                  className={`flex-1 rounded-t-md ${i < 2 ? 'bg-[#C98D00]' : 'bg-[#E8C95E]'}`}
                  style={{height: `${Math.max(14, Math.round((app.seconds / Math.max(1, maxAppSeconds)) * 100))}%`}}
                />
              ))
            ) : (
              <span className="text-xs text-black/45">Belum ada segmen fokus hari ini</span>
            )}
          </div>
          <div className="mt-auto grid grid-cols-3 gap-2">
            <StatMini label="Laptop menyala" value={formatDuration(day?.laptop_on_seconds ?? 0)} className="bg-[#FFF2C2] ring-[#E8C95E]/70" />
            <StatMini label="Idle" value={formatDuration(day?.idle_seconds ?? 0)} className="bg-[#FFF2C2] ring-[#E8C95E]/70" />
            <StatMini label="Segmen fokus" value={String(day?.top_apps?.reduce((a, t) => a + t.segments, 0) ?? 0)} className="bg-[#FFF2C2] ring-[#E8C95E]/70" />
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
            <span className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1.5 text-xs font-semibold ring-1 ${paused ? 'bg-[#F4EFE6] text-[#4A463F] ring-[#E9E2D7]' : 'bg-[#E3F5EB] text-[#115735] ring-[#A8DEC0]'}`}>
              <span className={`h-2 w-2 rounded-full ${paused ? 'bg-zinc-400' : 'animate-pulse bg-[#187548]'}`} aria-hidden />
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

        <Tile id="musik" title="Musik" icon={Music} variantClass="bento-card--peach" className="bg-[#FFE2D9] xl:col-span-2">
          {status?.now_playing ? (
            <div className="flex items-center gap-3 rounded-[14px] bg-[#FFF2EE] p-3 ring-1 ring-[#F0C0B2]">
              <span className="shrink-0 rounded-xl bg-[#D4483B] p-2.5 text-white">
                <Music size={20} aria-hidden />
              </span>
              <div className="min-w-0">
                <p className="font-mono text-[11px] font-bold tracking-wide text-[#8F261D] uppercase">Sedang diputar</p>
                <p className="truncate font-display text-base font-bold">{status.now_playing.title}</p>
                <p className="truncate text-sm text-black/60">
                  {status.now_playing.artist} · <span className="font-mono text-xs">{status.now_playing.player}</span>
                </p>
              </div>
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
                  barClass="bg-[#D4483B]"
                  insetClass="bg-[#FFF2EE] ring-[#F0C0B2]"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada musik tercatat pada hari ini.</p>
          )}
        </Tile>

        <Tile
          id="aplikasi"
          title="Aplikasi Teratas Hari Ini"
          icon={LayoutGrid}
          variantClass="bento-card--sky"
          className="bg-[#DCEBFF] xl:col-span-2"
          headerExtra={
            day && day.top_apps && day.top_apps.length > 0 ? (
              <span className="font-mono text-xs font-bold text-[#18467D]">{day.top_apps.length} APLIKASI</span>
            ) : null
          }
        >
          {day && day.top_apps.length > 0 ? (
            <ul className="flex flex-col gap-3">
              {day.top_apps.slice(0, 6).map((app) => (
                <BarRow
                  key={app.app_id}
                  label={app.app_id}
                  sub={app.example_title ?? 'judul privat atau tanpa judul'}
                  seconds={app.seconds}
                  max={maxAppSeconds}
                  barClass="bg-[#2A6BC4]"
                  insetClass="bg-[#EEF5FF] ring-[#B4D0F2]"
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
                  barClass="bg-[#5D97DE]"
                  insetClass="bg-[#EEF5FF] ring-[#B4D0F2]"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada aplikasi terbuka yang tercatat pada hari ini.</p>
          )}
        </Tile>

        <Tile
          id="bulan-ini"
          title={`Bulan Ini, ${selectedMonth}`}
          icon={CalendarDays}
          variantClass="bento-card--mint"
          className="bg-[#D7F2E2] xl:col-span-2"
          headerExtra={
            month ? (
              <span className="font-mono text-xs font-bold text-[#115735]">{month.active_days} HARI AKTIF</span>
            ) : null
          }
        >
          <div className="grid grid-cols-2 gap-2">
            <StatMini label="Total aktif" value={formatDuration(month?.focus_seconds ?? 0)} className="bg-[#EDFAF2] ring-[#A8DEC0]/80" />
            <StatMini label="Musik didengar" value={formatDuration(month?.music_seconds ?? 0)} className="bg-[#EDFAF2] ring-[#A8DEC0]/80" />
            <StatMini label="Laptop menyala" value={formatDuration(month?.laptop_on_seconds ?? 0)} className="bg-[#EDFAF2] ring-[#A8DEC0]/80" />
            <StatMini label="Hari aktif" value={`${month?.active_days ?? 0} hari`} className="bg-[#EDFAF2] ring-[#A8DEC0]/80" />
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

        <Tile
          id="jurnal"
          title="Jurnal Hari Ini"
          icon={NotebookPen}
          variantClass="bento-card--blossom"
          className="bg-[#FBE1F0] xl:col-span-4"
          headerExtra={
            <button
              type="button"
              onClick={() => setJournalEditing((v) => !v)}
              disabled={busy}
              className="flex min-h-9 items-center rounded-full bg-white/80 px-3.5 text-xs font-semibold text-[#7E1F55] ring-1 ring-[#E8B8D4] transition-transform duration-150 hover:scale-[1.03] disabled:opacity-50"
            >
              {journalEditing ? 'Tutup' : 'Edit catatan'}
            </button>
          }
        >
          {day && day.notes.length > 0 ? (
            <ul className="flex flex-col gap-2">
              {day.notes.map((n, i) => (
                <li key={`${n.created_at}-${i}`} className="rounded-[14px] bg-[#FDF2F8] p-3 text-sm ring-1 ring-[#E8B8D4]/70">
                  {n.mood ? (
                    <span className="mr-2 rounded-full bg-[#BE3982] px-2 py-0.5 text-xs font-semibold text-white">{n.mood}</span>
                  ) : null}
                  {n.body}
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-sm text-black/55">Belum ada catatan. Tulis satu supaya hari ini punya penanda.</p>
          )}
          {journalEditing ? (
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
          ) : null}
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
