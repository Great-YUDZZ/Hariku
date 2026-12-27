import {useCallback, useEffect, useState} from 'react';
import {
  CalendarDays,
  Clock,
  Crosshair,
  LayoutGrid,
  Maximize2,
  Music,
  NotebookPen,
  Pause,
  Play,
  RefreshCw,
  X,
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
  onExpand,
  children,
}: {
  id: string;
  title: string;
  icon: LucideIcon;
  className?: string;
  variantClass?: string;
  headerExtra?: React.ReactNode;
  onExpand?: () => void;
  children: React.ReactNode;
}) {
  return (
    <section
      id={id}
      onClick={
        onExpand
          ? (e) => {
              if (e.target instanceof Element && e.target.closest('button, input, textarea, select, a')) {
                return;
              }
              onExpand();
            }
          : undefined
      }
      className={`bento-card ${variantClass} flex min-h-0 scroll-mt-24 flex-col gap-4 overflow-hidden rounded-3xl p-[22px] ${onExpand ? 'cursor-pointer' : ''} ${className}`}
    >
      <header className="flex items-center gap-2">
        <span className="rounded-full bg-white/70 p-1.5 text-[#171614] ring-1 ring-black/5">
          <Icon size={16} aria-hidden />
        </span>
        <h2 className="font-display text-[15px] font-bold tracking-tight">{title}</h2>
        {headerExtra ? <div className="ms-auto flex items-center gap-2">{headerExtra}</div> : null}
        {onExpand ? (
          <button
            type="button"
            onClick={onExpand}
            aria-label={`Perbesar ${title}`}
            title="Klik untuk detail"
            className="flex min-h-9 min-w-9 items-center justify-center rounded-full bg-white/70 text-[#171614] ring-1 ring-black/10 transition-transform duration-150 hover:scale-105"
          >
            <Maximize2 size={14} aria-hidden />
          </button>
        ) : null}
      </header>
      {children}
    </section>
  );
}

const DETAIL_META = {
  hari: {title: 'Detail Hari Ini', bg: 'bg-[#1161FF]'},
  berlangsung: {title: 'Detail Sedang Berlangsung', bg: 'bg-[#171614]'},
  musik: {title: 'Detail Musik', bg: 'bg-[#FC542B]'},
  aplikasi: {title: 'Detail Aplikasi', bg: 'bg-[#7B2FFF]'},
  bulan: {title: 'Detail Bulan Ini', bg: 'bg-[#01C451]'},
  jurnal: {title: 'Detail Jurnal', bg: 'bg-[#FCBA01]'},
} as const;

type DetailKind = keyof typeof DETAIL_META;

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
      <p className="mt-0.5 font-display text-xl font-bold text-[#171614] tabular-nums">{value}</p>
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
  const [selectedDetail, setSelectedDetail] = useState<DetailKind | null>(null);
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

  useEffect(() => {
    if (!selectedDetail) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setSelectedDetail(null);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [selectedDetail]);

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
    <main className="mx-auto flex min-h-screen w-full max-w-[1200px] flex-col px-4 pt-5 pb-10 sm:px-6 md:h-screen md:overflow-hidden md:pb-4">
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

      <div className="flex flex-col gap-[18px] md:min-h-0 md:flex-1">
        <div className="bento-row flex flex-col gap-[18px] md:min-h-0 md:flex-1 md:flex-row">
        <Tile
          id="hari-ini"
          title={`Hari Ini, ${selectedDay}`}
          icon={Clock}
          variantClass="vivid-blue"
          className="bento-flex bento-flex--wide bg-[#1161FF] text-white"
          onExpand={() => setSelectedDetail('hari')}
          headerExtra={
            <span className="rounded-full bg-white/20 px-2.5 py-1 font-mono text-xs font-bold text-white ring-1 ring-white/40">
              Fokus {focusPct}%
            </span>
          }
        >
          <p className="font-display text-6xl font-bold tracking-tight tabular-nums">
            {formatDuration(day?.active_seconds ?? 0)}
          </p>
          <p className="text-sm text-white/85">
            waktu aktif di aplikasi. Rentang aktif {formatClock(day?.first_active_at ?? null)} sampai {formatClock(day?.last_active_at ?? null)}.
          </p>
          <div className="flex h-16 items-end gap-2 rounded-[14px] bg-white/15 px-4 py-3 ring-1 ring-white/35" aria-label="Distribusi aplikasi teratas hari ini">
            {day && day.top_apps && day.top_apps.length > 0 ? (
              day.top_apps.slice(0, 10).map((app, i) => (
                <span
                  key={app.app_id}
                  className={`flex-1 rounded-t-md ${i < 2 ? 'bg-white' : 'bg-white/55'}`}
                  style={{height: `${Math.max(14, Math.round((app.seconds / Math.max(1, maxAppSeconds)) * 100))}%`}}
                />
              ))
            ) : (
              <span className="text-xs text-white/70">Belum ada segmen fokus hari ini</span>
            )}
          </div>
          <div className="mt-auto grid grid-cols-3 gap-2">
            <StatMini label="Laptop menyala" value={formatDuration(day?.laptop_on_seconds ?? 0)} className="bg-white/90 ring-white/60" />
            <StatMini label="Idle" value={formatDuration(day?.idle_seconds ?? 0)} className="bg-white/90 ring-white/60" />
            <StatMini label="Segmen fokus" value={String(day?.top_apps?.reduce((a, t) => a + t.segments, 0) ?? 0)} className="bg-white/90 ring-white/60" />
          </div>
        </Tile>

        <Tile id="berlangsung" title="Sedang Berlangsung" icon={Crosshair} className="bento-flex bg-white" onExpand={() => setSelectedDetail('berlangsung')}>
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

        <Tile id="musik" title="Musik" icon={Music} variantClass="vivid-red" className="bento-flex bg-[#FC542B]" onExpand={() => setSelectedDetail('musik')}>
          {status?.now_playing ? (
            <div className="flex items-center gap-3 rounded-[14px] bg-white/90 p-3 ring-1 ring-white/70">
              <span className="shrink-0 rounded-xl bg-[#E0441F] p-2.5 text-white">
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
            <p className="text-sm font-medium text-black/70">Tidak ada lagu yang sedang tercatat dari player MPRIS mana pun.</p>
          )}
          {day && day.top_tracks.length > 0 ? (
            <ul className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
              {day.top_tracks.slice(0, 3).map((t) => (
                <BarRow
                  key={`${t.title}-${t.artist}`}
                  label={t.title}
                  sub={`${t.artist || 'tanpa artis'} · plays ${t.plays} · skip ${t.skips} · replay ${t.replays}`}
                  seconds={t.played_seconds}
                  max={maxTrackSeconds}
                  barClass="bg-[#E0441F]"
                  insetClass="bg-white/90 ring-white/70"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm font-medium text-black/70">Belum ada musik tercatat pada hari ini.</p>
          )}
        </Tile>
        </div>

        <div className="bento-row flex flex-col gap-[18px] md:min-h-0 md:flex-1 md:flex-row">
        <Tile
          id="aplikasi"
          title="Aplikasi Teratas Hari Ini"
          icon={LayoutGrid}
          variantClass="vivid-violet"
          className="bento-flex bg-[#7B2FFF] text-white"
          onExpand={() => setSelectedDetail('aplikasi')}
          headerExtra={
            day && day.top_apps && day.top_apps.length > 0 ? (
              <span className="font-mono text-xs font-bold text-white/85">{day.top_apps.length} APLIKASI</span>
            ) : null
          }
        >
          <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto pr-1">
          {day && day.top_apps.length > 0 ? (
            <ul className="flex flex-col gap-3">
              {day.top_apps.slice(0, 3).map((app) => (
                <BarRow
                  key={app.app_id}
                  label={app.app_id}
                  sub={app.example_title ?? 'judul privat atau tanpa judul'}
                  seconds={app.seconds}
                  max={maxAppSeconds}
                  barClass="bg-[#6A28E8]"
                  insetClass="bg-white/90 ring-white/70"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-white/75">Belum ada fokus aplikasi tercatat. Durasi fokus muncul setelah ekstensi GNOME aktif.</p>
          )}
          <h3 className="mt-1 text-xs font-bold tracking-wide text-white/85 uppercase">Semua aplikasi yang terbuka</h3>
          {day && day.opened_apps && day.opened_apps.length > 0 ? (
            <ul className="flex flex-col gap-3">
              {day.opened_apps.slice(0, 3).map((app) => (
                <BarRow
                  key={app.app_id}
                  label={app.app_id}
                  sub={`terbuka ${app.sessions}x, termasuk aplikasi di latar belakang`}
                  seconds={app.seconds}
                  max={maxOpenedSeconds}
                  barClass="bg-[#A483FF]"
                  insetClass="bg-white/90 ring-white/70"
                />
              ))}
            </ul>
          ) : (
            <p className="text-sm text-white/75">Belum ada aplikasi terbuka yang tercatat pada hari ini.</p>
          )}
          </div>
        </Tile>

        <Tile
          id="bulan-ini"
          title={`Bulan Ini, ${selectedMonth}`}
          icon={CalendarDays}
          variantClass="vivid-green"
          className="bento-flex bg-[#01C451]"
          onExpand={() => setSelectedDetail('bulan')}
          headerExtra={
            month ? (
              <span className="font-mono text-xs font-bold text-black/75">{month.active_days} HARI AKTIF</span>
            ) : null
          }
        >
          <div className="grid grid-cols-2 gap-2">
            <StatMini label="Total aktif" value={formatDuration(month?.focus_seconds ?? 0)} className="bg-white/90 ring-white/70" />
            <StatMini label="Musik didengar" value={formatDuration(month?.music_seconds ?? 0)} className="bg-white/90 ring-white/70" />
            <StatMini label="Laptop menyala" value={formatDuration(month?.laptop_on_seconds ?? 0)} className="bg-white/90 ring-white/70" />
            <StatMini label="Hari aktif" value={`${month?.active_days ?? 0} hari`} className="bg-white/90 ring-white/70" />
          </div>
          <div className="text-sm">
            <p className="truncate">
              <span className="font-semibold text-black/75">Lagu bulan ini: </span>
              <span className="font-semibold">{month?.top_tracks[0] ? `${month.top_tracks[0].title} - ${month.top_tracks[0].artist}` : 'belum ada'}</span>
            </p>
            <p className="truncate">
              <span className="font-semibold text-black/75">Artis bulan ini: </span>
              <span className="font-semibold">{month?.top_artists[0]?.artist ?? 'belum ada'}</span>
            </p>
            <p className="truncate">
              <span className="font-semibold text-black/75">Aplikasi bulan ini: </span>
              <span className="font-mono font-semibold">{month?.top_apps[0]?.app_id ?? 'belum ada'}</span>
            </p>
          </div>
        </Tile>

        <Tile
          id="jurnal"
          title="Jurnal Hari Ini"
          icon={NotebookPen}
          variantClass="vivid-yellow"
          className="bento-flex bento-flex--wide bg-[#FCBA01]"
          onExpand={() => setSelectedDetail('jurnal')}
          headerExtra={
            <button
              type="button"
              onClick={() => setJournalEditing((v) => !v)}
              disabled={busy}
              className="flex min-h-9 items-center rounded-full bg-white/90 px-3.5 text-xs font-semibold text-[#171614] ring-1 ring-black/15 transition-transform duration-150 hover:scale-[1.03] disabled:opacity-50"
            >
              {journalEditing ? 'Tutup' : 'Edit catatan'}
            </button>
          }
        >
          {day && day.notes.length > 0 ? (
            <ul className="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto pr-1">
              {day.notes.map((n, i) => (
                <li key={`${n.created_at}-${i}`} className="rounded-[14px] bg-white/90 p-3 text-sm ring-1 ring-white/70">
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
      </div>

      {selectedDetail ? (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
          role="dialog"
          aria-modal="true"
          aria-label={DETAIL_META[selectedDetail].title}
          onClick={() => setSelectedDetail(null)}
        >
          <div
            className="max-h-[88vh] w-full max-w-3xl overflow-y-auto rounded-[24px] bg-white p-6 shadow-2xl"
            onClick={(e) => e.stopPropagation()}
          >
            <header className="mb-5 flex items-center gap-3">
              <span className={`rounded-xl p-2 text-white ${DETAIL_META[selectedDetail].bg}`}>
                {selectedDetail === 'hari' && <Clock size={20} aria-hidden />}
                {selectedDetail === 'berlangsung' && <Crosshair size={20} aria-hidden />}
                {selectedDetail === 'musik' && <Music size={20} aria-hidden />}
                {selectedDetail === 'aplikasi' && <LayoutGrid size={20} aria-hidden />}
                {selectedDetail === 'bulan' && <CalendarDays size={20} aria-hidden />}
                {selectedDetail === 'jurnal' && <NotebookPen size={20} aria-hidden />}
              </span>
              <h2 className="font-display text-xl font-bold tracking-tight">{DETAIL_META[selectedDetail].title}</h2>
              <button
                type="button"
                onClick={() => setSelectedDetail(null)}
                aria-label="Tutup detail"
                className="ms-auto flex min-h-11 min-w-11 items-center justify-center rounded-full bg-black/5 ring-1 ring-black/10 transition-transform duration-150 hover:scale-105"
              >
                <X size={18} aria-hidden />
              </button>
            </header>

            {selectedDetail === 'hari' && (
              <div className="flex flex-col gap-4">
                <p className="font-display text-6xl font-bold tabular-nums">{formatDuration(day?.active_seconds ?? 0)}</p>
                <p className="text-sm text-black/60">
                  waktu aktif di aplikasi. Rentang aktif {formatClock(day?.first_active_at ?? null)} sampai {formatClock(day?.last_active_at ?? null)}.
                </p>
                <div className="flex h-20 items-end gap-2 rounded-[14px] bg-[#1161FF]/10 px-4 py-3 ring-1 ring-[#1161FF]/25">
                  {day && day.top_apps && day.top_apps.length > 0 ? (
                    day.top_apps.slice(0, 12).map((app, i) => (
                      <span key={app.app_id} className={`flex-1 rounded-t-md ${i < 2 ? 'bg-[#1161FF]' : 'bg-[#1161FF]/50'}`} style={{height: `${Math.max(14, Math.round((app.seconds / Math.max(1, maxAppSeconds)) * 100))}%`}} />
                    ))
                  ) : (
                    <span className="text-xs text-black/50">Belum ada segmen fokus hari ini</span>
                  )}
                </div>
                <div className="grid grid-cols-3 gap-2">
                  <StatMini label="Laptop menyala" value={formatDuration(day?.laptop_on_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Idle" value={formatDuration(day?.idle_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Segmen fokus" value={String(day?.top_apps?.reduce((a, t) => a + t.segments, 0) ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                </div>
                <h3 className="font-display font-bold">Aplikasi teratas</h3>
                {day && day.top_apps && day.top_apps.length > 0 ? (
                  <ul className="flex flex-col gap-3">
                    {day.top_apps.slice(0, 20).map((app) => (
                      <BarRow key={app.app_id} label={app.app_id} sub={app.example_title ?? 'judul privat atau tanpa judul'} seconds={app.seconds} max={maxAppSeconds} barClass="bg-[#1161FF]" insetClass="bg-[#F4EFE6] ring-black/10" />
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada fokus aplikasi tercatat.</p>
                )}
              </div>
            )}

            {selectedDetail === 'berlangsung' && (
              <div className="flex flex-col gap-4">
                {status?.current_focus ? (
                  <div>
                    <p className="font-display text-2xl font-bold">{status.current_focus[0]}</p>
                    <p className="text-sm text-black/60">{status.current_focus[1] ?? 'tanpa judul window'}</p>
                  </div>
                ) : (
                  <p className="text-black/60">Belum ada fokus yang tercatat. Buka aplikasi apa pun dan tunggu sebentar.</p>
                )}
                <div className="flex flex-wrap items-center gap-2">
                  <span className={`inline-flex items-center gap-1.5 rounded-full px-3 py-1.5 text-xs font-semibold ring-1 ${paused ? 'bg-[#F4EFE6] text-[#4A463F] ring-[#E9E2D7]' : 'bg-[#E3F5EB] text-[#115735] ring-[#A8DEC0]'}`}>
                    <span className={`h-2 w-2 rounded-full ${paused ? 'bg-zinc-400' : 'animate-pulse bg-[#187548]'}`} aria-hidden />
                    {paused ? 'Perekaman dijeda' : 'Merekam'}
                  </span>
                  <button type="button" disabled={busy || !status} onClick={() => void control({command: paused ? 'resume' : 'pause'})} className="flex min-h-11 items-center gap-1.5 rounded-full bg-[#171614] px-4 text-sm font-medium text-white disabled:opacity-50">
                    {paused ? <Play size={15} aria-hidden /> : <Pause size={15} aria-hidden />}
                    {paused ? 'Lanjutkan' : 'Jeda perekaman'}
                  </button>
                </div>
                <div>
                  <h3 className="font-display font-bold">Player MPRIS terbaca</h3>
                  {status && status.known_players.length > 0 ? (
                    <div className="mt-2 flex flex-wrap gap-1.5">
                      {status.known_players.map((p) => (
                        <span key={p} className="rounded-full bg-[#F4EFE6] px-2.5 py-1 font-mono text-xs ring-1 ring-black/10">{p}</span>
                      ))}
                    </div>
                  ) : (
                    <p className="mt-1 text-sm text-black/55">Tidak ada player yang sedang terbuka.</p>
                  )}
                </div>
              </div>
            )}

            {selectedDetail === 'musik' && (
              <div className="flex flex-col gap-4">
                {status?.now_playing ? (
                  <div className="flex items-center gap-3 rounded-[14px] bg-[#FFF2EE] p-4 ring-1 ring-[#F0C0B2]">
                    <span className="shrink-0 rounded-xl bg-[#E0441F] p-3 text-white"><Music size={24} aria-hidden /></span>
                    <div className="min-w-0">
                      <p className="font-mono text-[11px] font-bold tracking-wide text-[#8F261D] uppercase">Sedang diputar</p>
                      <p className="truncate font-display text-xl font-bold">{status.now_playing.title}</p>
                      <p className="truncate text-sm text-black/60">{status.now_playing.artist} · <span className="font-mono text-xs">{status.now_playing.player}</span></p>
                    </div>
                  </div>
                ) : (
                  <p className="text-black/60">Tidak ada lagu yang sedang tercatat dari player MPRIS mana pun.</p>
                )}
                <h3 className="font-display font-bold">Musik teratas hari ini</h3>
                {day && day.top_tracks.length > 0 ? (
                  <ul className="flex flex-col gap-3">
                    {day.top_tracks.slice(0, 20).map((t) => (
                      <BarRow key={`${t.title}-${t.artist}`} label={t.title} sub={`${t.artist || 'tanpa artis'} · plays ${t.plays} · skip ${t.skips} · replay ${t.replays}`} seconds={t.played_seconds} max={maxTrackSeconds} barClass="bg-[#E0441F]" insetClass="bg-[#FFF2EE] ring-[#F0C0B2]" />
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada musik tercatat pada hari ini.</p>
                )}
              </div>
            )}

            {selectedDetail === 'aplikasi' && (
              <div className="flex flex-col gap-5">
                <div className="flex flex-col gap-3">
                  <h3 className="font-display font-bold">Fokus teratas</h3>
                  {day && day.top_apps && day.top_apps.length > 0 ? (
                    <ul className="flex flex-col gap-3">
                      {day.top_apps.slice(0, 20).map((app) => (
                        <BarRow key={app.app_id} label={app.app_id} sub={app.example_title ?? 'judul privat atau tanpa judul'} seconds={app.seconds} max={maxAppSeconds} barClass="bg-[#6A28E8]" insetClass="bg-[#F4EFE6] ring-black/10" />
                      ))}
                    </ul>
                  ) : (
                    <p className="text-sm text-black/55">Belum ada fokus aplikasi tercatat.</p>
                  )}
                </div>
                <div className="flex flex-col gap-3">
                  <h3 className="font-display font-bold">Semua aplikasi yang terbuka</h3>
                  {day && day.opened_apps && day.opened_apps.length > 0 ? (
                    <ul className="flex flex-col gap-3">
                      {day.opened_apps.slice(0, 20).map((app) => (
                        <BarRow key={app.app_id} label={app.app_id} sub={`terbuka ${app.sessions}x, termasuk aplikasi di latar belakang`} seconds={app.seconds} max={maxOpenedSeconds} barClass="bg-[#A483FF]" insetClass="bg-[#F4EFE6] ring-black/10" />
                      ))}
                    </ul>
                  ) : (
                    <p className="text-sm text-black/55">Belum ada aplikasi terbuka yang tercatat.</p>
                  )}
                </div>
              </div>
            )}

            {selectedDetail === 'bulan' && (
              <div className="flex flex-col gap-4">
                <div className="grid grid-cols-2 gap-2">
                  <StatMini label="Total aktif" value={formatDuration(month?.focus_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Musik didengar" value={formatDuration(month?.music_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Laptop menyala" value={formatDuration(month?.laptop_on_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Hari aktif" value={`${month?.active_days ?? 0} hari`} className="bg-[#F4EFE6] ring-black/10" />
                </div>
                <div className="text-sm">
                  <p className="truncate"><span className="font-semibold text-black/60">Lagu bulan ini: </span><span className="font-semibold">{month?.top_tracks[0] ? `${month.top_tracks[0].title} - ${month.top_tracks[0].artist}` : 'belum ada'}</span></p>
                  <p className="truncate"><span className="font-semibold text-black/60">Artis bulan ini: </span><span className="font-semibold">{month?.top_artists[0]?.artist ?? 'belum ada'}</span></p>
                  <p className="truncate"><span className="font-semibold text-black/60">Aplikasi bulan ini: </span><span className="font-mono font-semibold">{month?.top_apps[0]?.app_id ?? 'belum ada'}</span></p>
                </div>
                <h3 className="font-display font-bold">Lagu bulan ini</h3>
                {month && month.top_tracks.length > 0 ? (
                  <ul className="flex flex-col gap-3">
                    {month.top_tracks.slice(0, 10).map((t) => (
                      <BarRow key={`${t.title}-${t.artist}`} label={t.title} sub={`${t.artist || 'tanpa artis'} · plays ${t.plays} · skip ${t.skips} · replay ${t.replays}`} seconds={t.played_seconds} max={month.top_tracks[0]?.played_seconds ?? 0} barClass="bg-[#01C451]" insetClass="bg-[#F4EFE6] ring-black/10" />
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada musik tercatat pada bulan ini.</p>
                )}
                <h3 className="font-display font-bold">Artis bulan ini</h3>
                {month && month.top_artists.length > 0 ? (
                  <ul className="flex flex-col gap-2">
                    {month.top_artists.slice(0, 10).map((a) => (
                      <li key={a.artist} className="flex items-baseline justify-between gap-3 rounded-[14px] bg-[#F4EFE6] p-3 ring-1 ring-black/10">
                        <span className="min-w-0 truncate text-sm font-medium">{a.artist}</span>
                        <span className="shrink-0 font-mono text-sm tabular-nums">{formatDuration(a.played_seconds)} · plays {a.plays}</span>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada artis tercatat pada bulan ini.</p>
                )}
              </div>
            )}

            {selectedDetail === 'jurnal' && (
              <div className="flex flex-col gap-4">
                {day && day.notes.length > 0 ? (
                  <ul className="flex flex-col gap-2">
                    {day.notes.map((n, i) => (
                      <li key={`${n.created_at}-${i}`} className="rounded-[14px] bg-[#F4EFE6] p-3 text-sm ring-1 ring-black/10">
                        {n.mood ? <span className="mr-2 rounded-full bg-[#BE3982] px-2 py-0.5 text-xs font-semibold text-white">{n.mood}</span> : null}
                        {n.body}
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-black/60">Belum ada catatan pada hari ini.</p>
                )}
                <form onSubmit={saveNote} className="flex flex-col gap-2">
                  <label className="text-xs font-medium text-black/60" htmlFor="note-mood-modal">Mood (opsional)</label>
                  <input id="note-mood-modal" value={mood} onChange={(e) => setMood(e.target.value)} placeholder="misal senang, lelah, fokus" className="min-h-11 rounded-2xl bg-[#F4EFE6] px-3 text-sm ring-1 ring-black/10" />
                  <label className="text-xs font-medium text-black/60" htmlFor="note-body-modal">Catatan</label>
                  <textarea id="note-body-modal" value={noteBody} onChange={(e) => setNoteBody(e.target.value)} rows={3} placeholder="Hari ini kubuat apa saja..." className="rounded-2xl bg-[#F4EFE6] px-3 py-2 text-sm ring-1 ring-black/10" />
                  <button type="submit" disabled={busy || !noteBody.trim()} className="min-h-11 rounded-full bg-[#171614] px-4 text-sm font-medium text-white disabled:opacity-50">Simpan jurnal</button>
                </form>
              </div>
            )}
          </div>
        </div>
      ) : null}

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
