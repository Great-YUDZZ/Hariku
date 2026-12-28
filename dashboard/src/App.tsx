import {useCallback, useEffect, useState} from 'react';
import {
  Activity,
  AppWindow,
  CalendarDays,
  CalendarRange,
  Check,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Clock,
  Flame,
  FolderOpen,
  Layers,
  Music,
  Pause,
  Play,
  RefreshCw,
  TrendingUp,
  X,
  type LucideIcon,
} from 'lucide-react';
import {getDaySummary, getMonthSummary, getStatus, getYearSummary, sendControl} from './api';
import {
  MONTH_LONG_ID,
  MONTH_SHORT_ID,
  formatClock,
  formatDuration,
  formatLongDate,
  todayString,
} from './format';
import type {DaySummary, HarikuStatus, MonthSummary, YearSummary} from './types';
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
      title={onExpand ? 'Klik dua kali untuk memperbesar' : undefined}
      onDoubleClick={
        onExpand
          ? (e) => {
              if (e.target instanceof Element && e.target.closest('button, input, textarea, select, a')) {
                return;
              }
              onExpand();
            }
          : undefined
      }
      className={`bento-card ${variantClass} flex min-h-0 scroll-mt-24 flex-col gap-3 overflow-hidden rounded-3xl p-[22px] ${onExpand ? 'cursor-zoom-in' : ''} ${className}`}
    >
      <header className="flex items-center gap-2">
        <span className="rounded-full bg-white/70 p-1.5 text-[#171614] ring-1 ring-black/5">
          <Icon size={16} aria-hidden />
        </span>
        <h2 className="font-display text-[15px] font-bold tracking-tight">{title}</h2>
        {headerExtra ? <div className="ms-auto flex items-center gap-2">{headerExtra}</div> : null}
      </header>
      {children}
    </section>
  );
}

const DETAIL_META = {
  hari: {title: 'Detail Hari Ini', bg: 'bg-[#1161FF]'},
  ringkasan: {title: 'Detail Ringkasan', bg: 'bg-[#171614]'},
  musik: {title: 'Detail Musik', bg: 'bg-[#FC542B]'},
  proyek: {title: 'Detail Proyek', bg: 'bg-[#7B2FFF]'},
  bulan: {title: 'Detail Bulan Ini', bg: 'bg-[#01C451]'},
  terbuka: {title: 'Detail Sedang Terbuka', bg: 'bg-[#FCBA01]'},
  timeline: {title: 'Detail Timeline Aktivitas', bg: 'bg-[#6051F0]'},
  progres: {title: 'Detail Progres Aplikasi', bg: 'bg-[#171614]'},
  breakdown: {title: 'Detail Breakdown Aplikasi', bg: 'bg-[#6051F0]'},
} as const;

type DetailKind = keyof typeof DETAIL_META;

function radarPoint(cx: number, cy: number, r: number, idx: number, count: number): [number, number] {
  const angle = -Math.PI / 2 + (idx * 2 * Math.PI) / count;
  return [cx + Math.cos(angle) * r, cy + Math.sin(angle) * r];
}

function radarPolygonPoints(count: number, frac: number): string {
  return Array.from({length: count}, (_, i) => {
    const [x, y] = radarPoint(130, 95, 58 * frac, i, count);
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  }).join(' ');
}

function shortAppLabel(appId: string): string {
  const lower = appId.toLowerCase();
  if (lower.includes('opencode')) return 'OpenCode';
  if (lower.includes('brave')) return 'Brave';
  if (lower.includes('antigravity')) return 'Antigravity';
  if (lower.includes('zed')) return 'Zed';
  const parts = appId.split('.');
  const last = parts[parts.length - 1] || appId;
  return last.length > 12 ? `${last.slice(0, 12)}..` : last;
}

function AppIcon({
  icon,
  boxClass = 'bg-white/80 text-[#171614]',
}: {
  icon?: string | null;
  boxClass?: string;
}) {
  if (icon) {
    return <img src={icon} alt="" className="h-6 w-6 shrink-0 object-contain" />;
  }
  return (
    <span className={`flex h-6 w-6 shrink-0 items-center justify-center rounded-md ring-1 ring-black/5 ${boxClass}`}>
      <AppWindow size={14} aria-hidden />
    </span>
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
    <li className={`rounded-[14px] px-3 py-2.5 ring-1 ${insetClass}`}>
      <div className="flex items-baseline justify-between gap-3">
        <span className="min-w-0 truncate text-sm font-medium text-[#171614]">{label}</span>
        <span className="shrink-0 font-mono text-sm text-[#171614] tabular-nums">{formatDuration(seconds)}</span>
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
      <p className="mt-0.5 font-display text-lg font-bold text-[#171614] tabular-nums">{value}</p>
    </div>
  );
}

export default function App() {
  const [selectedDay, setSelectedDay] = useState(todayString());
  const selectedMonth = selectedDay.slice(0, 7);
  const [day, setDay] = useState<DaySummary | null>(null);
  const [month, setMonth] = useState<MonthSummary | null>(null);
  const [yearSummary, setYearSummary] = useState<YearSummary | null>(null);
  const [timelineSummary, setTimelineSummary] = useState<YearSummary | null>(null);
  const [timelineYear, setTimelineYear] = useState(() => Number(todayString().slice(0, 4)));
  const [yearMenuOpen, setYearMenuOpen] = useState(false);
  const [hoverCell, setHoverCell] = useState<{day: string; seconds: number; x: number; y: number} | null>(null);
  const [calendarOpen, setCalendarOpen] = useState(false);
  const [viewMonth, setViewMonth] = useState(selectedDay.slice(0, 7));
  const [status, setStatus] = useState<HarikuStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [refreshedAt, setRefreshedAt] = useState<Date | null>(null);
  const [selectedDetail, setSelectedDetail] = useState<DetailKind | null>(null);
  const [busy, setBusy] = useState(false);

  const load = useCallback(
    async (silent = false) => {
      if (!silent) setLoading(true);
      try {
        const [d, m, s, y, tl] = await Promise.all([
          getDaySummary(selectedDay),
          getMonthSummary(selectedMonth),
          getStatus(),
          getYearSummary(Number(selectedDay.slice(0, 4)), selectedDay),
          getYearSummary(timelineYear, selectedDay),
        ]);
        setDay(d);
        setMonth(m);
        setStatus(s);
        setYearSummary(y);
        setTimelineSummary(tl);
        setError(null);
        setRefreshedAt(new Date());
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    },
    [selectedDay, timelineYear],
  );

  useEffect(() => {
    void load();
  }, [load]);

  useEffect(() => {
    const timer = window.setInterval(() => void load(true), 15_000);
    return () => window.clearInterval(timer);
  }, [load]);

  useEffect(() => {
    if (!selectedDetail && !calendarOpen && !yearMenuOpen) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setSelectedDetail(null);
        setCalendarOpen(false);
        setYearMenuOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [selectedDetail, calendarOpen, yearMenuOpen]);

  useEffect(() => {
    setTimelineYear(Number(selectedDay.slice(0, 4)));
  }, [selectedDay]);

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

  const maxAppSeconds = day?.top_apps[0]?.seconds ?? 0;
  const maxTrackSeconds = day?.top_tracks[0]?.played_seconds ?? 0;
  const maxOpenedSeconds = day?.opened_apps?.[0]?.seconds ?? 0;
  const projectsTenMin = (day?.projects ?? []).filter((p) => p.seconds >= 600);
  const totalOpenedMonth = (month?.opened_apps ?? []).reduce((a, x) => a + x.seconds, 0);
  const breakdownTop = (month?.opened_apps ?? []).slice(0, 5);
  const breakdownMax = breakdownTop[0]?.seconds ?? 0;
  const yearMap = new Map((yearSummary?.days ?? []).map((d) => [d.day, d.seconds] as const));
  const tlMap = new Map((timelineSummary?.days ?? []).map((d) => [d.day, d.seconds] as const));
  const currentYear = Number(todayString().slice(0, 4));
  const yearOptions = Array.from({length: Math.max(1, currentYear - 2026 + 1)}, (_, i) => currentYear - i);
  const tlJan1 = new Date(timelineYear, 0, 1);
  const tlOffset = (tlJan1.getDay() + 6) % 7;
  const tlDaysInYear = Math.floor((new Date(timelineYear, 11, 31).getTime() - tlJan1.getTime()) / 86400000) + 1;
  const tlWeeks = Math.ceil((tlOffset + tlDaysInYear) / 7);
  const viewYear = Number(viewMonth.slice(0, 4));
  const viewMon = Number(viewMonth.slice(5, 7));
  const calOffset = (new Date(viewYear, viewMon - 1, 1).getDay() + 6) % 7;
  const calDaysInMonth = new Date(viewYear, viewMon, 0).getDate();
  const shiftViewMonth = (delta: number) => {
    const d = new Date(viewYear, viewMon - 1 + delta, 1);
    setViewMonth(`${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`);
  };
  const pickCalendarDay = (d: number) => {
    setSelectedDay(`${viewYear}-${String(viewMon).padStart(2, '0')}-${String(d).padStart(2, '0')}`);
    setCalendarOpen(false);
  };
  const paused = status?.paused ?? false;
  const navItems = [
    ['Hari Ini', 'hari-ini'],
    ['Musik', 'musik'],
    ['Proyek', 'aplikasi'],
    ['Bulan Ini', 'bulan-ini'],
    ['Sedang Terbuka', 'terbuka'],
  ] as const;

  if (loading && !day) {
    return (
      <main className="flex min-h-screen items-center justify-center">
        <p className="font-mono text-sm text-black/60">Memuat Hariku...</p>
      </main>
    );
  }

  return (
    <main className="mx-auto flex w-full max-w-[1200px] flex-col px-4 pt-5 pb-10 sm:px-6">
      <header className="mb-5 flex flex-wrap items-center gap-3">
        <img src={logoUrl} alt="" className="h-9 w-9" />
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
          <div className="relative">
            <button
              type="button"
              onClick={() => {
                setViewMonth(selectedDay.slice(0, 7));
                setCalendarOpen((v) => !v);
              }}
              aria-label="Pilih tanggal"
              aria-expanded={calendarOpen}
              className="flex min-h-11 items-center gap-2 rounded-full bg-white px-4 text-sm font-medium ring-1 ring-black/10 transition-transform duration-150 hover:scale-[1.03]"
            >
              <CalendarDays size={16} aria-hidden />
              {formatLongDate(selectedDay)}
            </button>
            {calendarOpen ? (
              <>
                <div className="fixed inset-0 z-40" onClick={() => setCalendarOpen(false)} aria-hidden />
                <div
                  role="dialog"
                  aria-label="Kalender"
                  className="absolute right-0 top-[calc(100%+8px)] z-50 w-[320px] rounded-[20px] bg-white p-4 shadow-xl ring-1 ring-black/10"
                >
                  <div className="mb-3 flex items-center justify-between">
                    <button type="button" onClick={() => shiftViewMonth(-1)} aria-label="Bulan sebelumnya" className="flex min-h-11 min-w-11 items-center justify-center rounded-full ring-1 ring-black/10 transition-transform duration-150 hover:scale-105">
                      <ChevronLeft size={17} aria-hidden />
                    </button>
                    <p className="font-display font-bold">{MONTH_LONG_ID[viewMon - 1]} {viewYear}</p>
                    <button type="button" onClick={() => shiftViewMonth(1)} aria-label="Bulan berikutnya" className="flex min-h-11 min-w-11 items-center justify-center rounded-full ring-1 ring-black/10 transition-transform duration-150 hover:scale-105">
                      <ChevronRight size={17} aria-hidden />
                    </button>
                  </div>
                  <div className="mb-1 grid grid-cols-7 text-center text-[11px] font-bold tracking-wide text-black/45 uppercase">
                    {['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'].map((label) => (
                      <span key={label} className="py-1">{label}</span>
                    ))}
                  </div>
                  <div className="grid grid-cols-7 gap-1">
                    {Array.from({length: calOffset}).map((_, i) => (
                      <span key={`blank-${i}`} />
                    ))}
                    {Array.from({length: calDaysInMonth}).map((_, i) => {
                      const d = i + 1;
                      const ds = `${viewYear}-${String(viewMon).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
                      return (
                        <button
                          key={ds}
                          type="button"
                          onClick={() => pickCalendarDay(d)}
                          className={`flex h-10 items-center justify-center rounded-full text-sm tabular-nums transition-colors ${ds === selectedDay ? 'bg-[#1161FF] font-bold text-white' : 'hover:bg-[#1161FF]/10'} ${ds === todayString() && ds !== selectedDay ? 'font-bold ring-1 ring-[#1161FF]' : ''}`}
                        >
                          {d}
                        </button>
                      );
                    })}
                  </div>
                  <button
                    type="button"
                    onClick={() => {
                      setSelectedDay(todayString());
                      setCalendarOpen(false);
                    }}
                    className="mt-2 min-h-11 w-full rounded-full text-sm font-semibold text-[#1161FF] transition-colors hover:bg-[#1161FF]/10"
                  >
                    Hari ini
                  </button>
                </div>
              </>
            ) : null}
          </div>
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

      <div className="flex flex-col gap-[18px] md:h-[calc(100vh-104px)]">
        <div className="bento-row flex flex-col gap-[18px] md:min-h-0 md:flex-1 md:flex-row">
        <Tile
          id="hari-ini"
          title={`Hari Ini, ${formatLongDate(selectedDay)}`}
          icon={Clock}
          variantClass="vivid-blue"
          className="bento-flex bento-flex--wide bg-[#1161FF] text-white"
          onExpand={() => setSelectedDetail('hari')}
        >
          <ul className="flex flex-col">
            {day && day.opened_apps && day.opened_apps.length > 0 ? (
              day.opened_apps.slice(0, 5).map((app) => (
                <li key={app.app_id} className="flex items-center gap-2.5 border-b border-white/25 py-2 last:border-b-0">
                  <AppIcon icon={app.icon} boxClass="bg-white/20 text-white" />
                  <span className="min-w-0 flex-1 truncate font-display font-bold">{app.app_id}</span>
                  <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(app.seconds)}</span>
                </li>
              ))
            ) : (
              <li className="py-2 text-sm text-white/75">Belum ada aplikasi terbuka yang tercatat hari ini.</li>
            )}
          </ul>
          {day && day.opened_apps && day.opened_apps.length > 5 ? (
            <p className="mt-auto text-xs text-white/70">+{day.opened_apps.length - 5} aplikasi lainnya, double-click untuk semua</p>
          ) : null}
        </Tile>

        <Tile id="ringkasan" title="Ringkasan" icon={Activity} className="bento-flex bg-white" onExpand={() => setSelectedDetail('ringkasan')}>
          <div className="flex flex-col">
            <div className="flex items-baseline justify-between gap-3 border-b border-black/10 py-2">
              <span className="text-sm text-black/60">Laptop menyala</span>
              <span className="font-mono font-bold tabular-nums">{formatDuration(day?.laptop_on_seconds ?? 0)}</span>
            </div>
            <div className="flex items-baseline justify-between gap-3 border-b border-black/10 py-2">
              <span className="text-sm text-black/60">Rentang aktif</span>
              <span className="font-mono font-bold tabular-nums">{formatClock(day?.first_active_at ?? null)} - {formatClock(day?.last_active_at ?? null)}</span>
            </div>
            <div className="flex items-baseline justify-between gap-3 border-b border-black/10 py-2">
              <span className="text-sm text-black/60">Idle</span>
              <span className="font-mono font-bold tabular-nums">{formatDuration(day?.idle_seconds ?? 0)}</span>
            </div>
            <div className="flex items-baseline justify-between gap-3 py-2">
              <span className="text-sm text-black/60">Total fokus</span>
              <span className="font-mono font-bold tabular-nums">{formatDuration(day?.active_seconds ?? 0)}</span>
            </div>
          </div>
          <div className="mt-auto flex flex-wrap items-center gap-2">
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
            <div className="flex items-center gap-3 rounded-[14px] bg-white/90 p-2.5 ring-1 ring-white/70">
              {status.now_playing.art_url ? (
                <img src={status.now_playing.art_url} alt="" className="h-11 w-11 shrink-0 rounded-lg object-cover" />
              ) : (
                <span className="shrink-0 rounded-xl bg-[#E0441F] p-2.5 text-white">
                  <Music size={20} aria-hidden />
                </span>
              )}
              <div className="min-w-0">
                <p className="font-mono text-[11px] font-bold tracking-wide text-[#8F261D] uppercase">Sedang diputar</p>
                <p className="truncate font-display text-base font-bold">{status.now_playing.title}</p>
                <p className="truncate text-sm text-black/60">{status.now_playing.artist}</p>
              </div>
            </div>
          ) : (
            <p className="text-sm font-medium text-black/70">Tidak ada lagu yang sedang tercatat dari player MPRIS mana pun.</p>
          )}
          {day && day.top_tracks.length > 0 ? (
            <ul className="flex flex-col">
              {day.top_tracks.slice(0, 2).map((t) => (
                <li key={`${t.title}-${t.artist}`} className="flex items-center gap-2.5 border-b border-black/20 py-2 last:border-b-0">
                  {t.art_url ? (
                    <img src={t.art_url} alt="" className="h-10 w-10 shrink-0 rounded-md object-cover" />
                  ) : (
                    <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-md bg-white/80 text-[#E0441F]"><Music size={16} aria-hidden /></span>
                  )}
                  <div className="min-w-0 flex-1">
                    <p className="truncate font-medium">{t.title}</p>
                    <p className="truncate text-xs text-black/70">{t.artist || 'tanpa artis'}</p>
                  </div>
                  <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(t.played_seconds)}</span>
                </li>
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
          title="Proyek Hari Ini"
          icon={FolderOpen}
          variantClass="vivid-violet"
          className="bento-flex bg-[#7B2FFF] text-white"
          onExpand={() => setSelectedDetail('proyek')}
          headerExtra={
            projectsTenMin.length > 0 ? (
              <span className="font-mono text-xs font-bold text-white/85">{projectsTenMin.length} PROYEK</span>
            ) : null
          }
        >
          {projectsTenMin.length > 0 ? (
            <ul className="flex flex-col">
              {projectsTenMin.slice(0, 3).map((p) => (
                <li key={`${p.folder}-${p.app_id}`} className="flex items-center gap-2.5 border-b border-white/25 py-2 last:border-b-0">
                  <AppIcon icon={p.icon} boxClass="bg-white/20 text-white" />
                  <div className="min-w-0 flex-1">
                    <p className="truncate font-display font-bold">{p.folder}</p>
                    <p className="truncate font-mono text-xs text-white/75">{p.app_id}</p>
                  </div>
                  <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(p.seconds)}</span>
                </li>
              ))}
            </ul>
          ) : (
            <p className="text-sm text-white/75">Belum ada proyek yang dibuka.</p>
          )}
        </Tile>

        <Tile
          id="bulan-ini"
          title="Bulan Ini"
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
              <span className="font-mono font-semibold">{month?.top_apps[0]?.app_id ?? month?.opened_apps?.[0]?.app_id ?? 'belum ada'}</span>
            </p>
          </div>
        </Tile>

        <Tile
          id="terbuka"
          title="Sedang Terbuka"
          icon={AppWindow}
          variantClass="vivid-yellow"
          className="bento-flex bento-flex--wide bg-[#FCBA01]"
          onExpand={() => setSelectedDetail('terbuka')}
        >
          {status && status.open_apps && status.open_apps.length > 0 ? (
            <>
              <ul className="flex flex-col">
                {status.open_apps.slice(0, 6).map((app) => (
                  <li key={app.app_id} className="flex items-center gap-2.5 border-b border-black/20 py-2 last:border-b-0">
                    <AppIcon icon={app.icon} />
                    <span className="min-w-0 flex-1 truncate font-display font-bold">{app.app_id}</span>
                    <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(app.seconds)}</span>
                  </li>
                ))}
              </ul>
              {status.open_apps.length > 6 ? (
                <p className="mt-auto text-xs font-medium text-black/60">+{status.open_apps.length - 6} lainnya, double-click untuk semua</p>
              ) : null}
            </>
          ) : (
            <p className="text-sm text-black/60">Belum ada aplikasi yang sedang terbuka.</p>
          )}
        </Tile>
        </div>
      </div>

      <section className="mt-[18px] flex flex-col gap-[18px] pb-2" aria-label="Bagian bawah dashboard">
        <section
          className="bento-card cursor-zoom-in rounded-3xl bg-white p-[22px]"
          title="Klik dua kali untuk memperbesar"
          onDoubleClick={(e) => {
            if (e.target instanceof Element && e.target.closest('button, a')) return;
            setSelectedDetail('timeline');
          }}
        >
          <header className="flex flex-wrap items-center gap-2">
            <span className="rounded-full bg-[#ECEBF1] p-1.5 text-[#171614] ring-1 ring-black/5">
              <CalendarRange size={16} aria-hidden />
            </span>
            <h2 className="font-display text-[15px] font-bold tracking-tight">Timeline Aktivitas</h2>
            <div className="relative ms-auto">
              <button
                type="button"
                onClick={() => setYearMenuOpen((v) => !v)}
                aria-label="Pilih tahun timeline"
                aria-expanded={yearMenuOpen}
                className="flex min-h-9 items-center gap-1.5 rounded-full bg-[#F4EFE6] px-3.5 text-xs font-bold tabular-nums ring-1 ring-black/10 transition-transform duration-150 hover:scale-[1.03]"
              >
                {timelineYear}
                <ChevronDown size={14} aria-hidden />
              </button>
              {yearMenuOpen ? (
                <>
                  <div className="fixed inset-0 z-40" onClick={() => setYearMenuOpen(false)} aria-hidden />
                  <div className="absolute right-0 top-[calc(100%+8px)] z-50 w-36 rounded-2xl bg-white p-1.5 shadow-xl ring-1 ring-black/10" role="menu" aria-label="Pilih tahun">
                    {yearOptions.map((y) => (
                      <button
                        key={y}
                        type="button"
                        onClick={() => {
                          setTimelineYear(y);
                          setYearMenuOpen(false);
                        }}
                        className={`flex w-full items-center justify-between rounded-xl px-3 py-2 text-sm tabular-nums transition-colors hover:bg-black/5 ${y === timelineYear ? 'font-bold text-[#1161FF]' : 'font-medium'}`}
                      >
                        {y}
                        {y === timelineYear ? <Check size={14} aria-hidden /> : null}
                      </button>
                    ))}
                  </div>
                </>
              ) : null}
            </div>
          </header>
          <div className="mt-4 overflow-x-auto pb-1" onScroll={() => setHoverCell(null)}>
            <div className="min-w-[820px]">
              <div className="relative mb-1.5 ml-10 h-4">
                {MONTH_SHORT_ID.map((m, mi) => {
                  const firstDoy = Math.floor((new Date(timelineYear, mi, 1).getTime() - tlJan1.getTime()) / 86400000);
                  const weekCol = Math.floor((tlOffset + firstDoy) / 7);
                  return (
                    <span key={m} className="absolute top-0 text-[11px] font-semibold text-black/50" style={{left: `${weekCol * 14}px`}}>
                      {m}
                    </span>
                  );
                })}
              </div>
              <div className="flex gap-2">
                <div className="grid w-8 shrink-0 grid-rows-7 gap-[3px]">
                  {['Sen', '', 'Rab', '', 'Jum', '', ''].map((label, i) => (
                    <span key={i} className="flex h-[11px] items-center text-[10px] font-bold text-black/45">{label}</span>
                  ))}
                </div>
                <div className="grid grid-flow-col grid-rows-7 gap-[3px]" style={{gridTemplateColumns: `repeat(${tlWeeks}, 11px)`}}>
                  {Array.from({length: tlOffset}).map((__, bi) => (
                    <span key={`b${bi}`} className="h-[11px] w-[11px]" />
                  ))}
                  {Array.from({length: tlDaysInYear}).map((__, di) => {
                    const dt = new Date(tlJan1.getTime() + di * 86400000);
                    const ds = `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, '0')}-${String(dt.getDate()).padStart(2, '0')}`;
                    const secs = tlMap.get(ds) ?? 0;
                    const future = ds > todayString();
                    const cls = future
                      ? 'cursor-default bg-[#EDEEF2] opacity-45'
                      : secs <= 0
                        ? 'bg-[#EDEEF2]'
                        : secs < 3600
                          ? 'bg-[#BFD4FF]'
                          : secs < 14400
                            ? 'bg-[#5B8CFF]'
                            : 'bg-[#1161FF]';
                    const showHover = (el: HTMLElement) => {
                      const r = el.getBoundingClientRect();
                      setHoverCell({day: ds, seconds: secs, x: r.left + r.width / 2, y: r.top});
                    };
                    return (
                      <button
                        key={ds}
                        type="button"
                        disabled={future}
                        aria-label={formatLongDate(ds)}
                        onClick={() => setSelectedDay(ds)}
                        onMouseEnter={(e) => showHover(e.currentTarget)}
                        onMouseLeave={() => setHoverCell(null)}
                        onFocus={(e) => showHover(e.currentTarget)}
                        onBlur={() => setHoverCell(null)}
                        className={`h-[11px] w-[11px] rounded-[3px] transition-transform ${future ? '' : 'hover:scale-125'} ${cls} ${ds === selectedDay ? 'ring-1 ring-[#171614] ring-offset-1' : ''}`}
                      />
                    );
                  })}
                </div>
              </div>
              <div className="mt-2 flex items-center justify-end gap-1 text-[11px] text-black/50">
                <span>Sedikit</span>
                {['bg-[#EDEEF2]', 'bg-[#BFD4FF]', 'bg-[#5B8CFF]', 'bg-[#1161FF]'].map((c) => (
                  <span key={c} className={`h-[11px] w-[11px] rounded-[3px] ${c}`} />
                ))}
                <span>Banyak</span>
              </div>
            </div>
          </div>
          <div className="mt-4 flex flex-wrap items-center gap-x-6 gap-y-1 border-t border-black/10 pt-3 text-xs text-black/60">
            <span><strong className="text-black">{timelineSummary?.total_active_days ?? 0} Hari Aktif</strong> di {timelineYear}</span>
            <span>
              Bulan Terbaik:{' '}
              <strong className="text-black">
                {timelineSummary?.best_month ? `${MONTH_LONG_ID[Number(timelineSummary.best_month.month.slice(5, 7)) - 1]} (${timelineSummary.best_month.percent}% hari aktif)` : 'belum ada data'}
              </strong>
            </span>
          </div>
        </section>

        <div className="grid gap-[18px] md:grid-cols-3">
          <section className="bento-card flex min-h-[220px] flex-col rounded-3xl bg-white p-[22px]">
            <header className="flex items-center gap-2">
              <span className="rounded-full bg-[#ECEBF1] p-1.5 text-[#171614] ring-1 ring-black/5">
                <Flame size={16} aria-hidden />
              </span>
              <h2 className="font-display text-[15px] font-bold tracking-tight">Streak Aktif</h2>
            </header>
            <p className="mt-3 font-display text-5xl font-bold tabular-nums">
              {yearSummary?.current_streak ?? 0} <span className="text-2xl">hari</span>
            </p>
            <div className="mt-5 grid grid-cols-7 text-center">
              {['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'].map((label, i) => (
                <div key={label}>
                  <p className="text-[11px] font-bold text-black/50">{label}</p>
                  <span className={`mx-auto mt-2 block h-2.5 w-2.5 rounded-full ${yearSummary?.week[i] ? 'bg-[#1161FF]' : 'bg-[#EDEEF2]'}`} />
                </div>
              ))}
            </div>
            <div className="mt-auto flex items-center justify-between border-t border-black/10 pt-3 text-xs text-black/60">
              <span>Streak saat ini: <strong className="text-black">{yearSummary?.current_streak ?? 0} hari</strong></span>
              <span>Terbaik: <strong className="text-black">{yearSummary?.best_streak ?? 0} hari</strong></span>
            </div>
          </section>

          <section
            className="bento-card cursor-zoom-in rounded-3xl bg-white p-[22px]"
            title="Klik dua kali untuk memperbesar"
            onDoubleClick={(e) => {
              if (e.target instanceof Element && e.target.closest('button, a')) return;
              setSelectedDetail('progres');
            }}
          >
            <header className="flex items-center gap-2">
              <span className="rounded-full bg-[#ECEBF1] p-1.5 text-[#171614] ring-1 ring-black/5">
                <TrendingUp size={16} aria-hidden />
              </span>
              <h2 className="font-display text-[15px] font-bold tracking-tight">Progres Aplikasi</h2>
            </header>
            {month && month.opened_apps && month.opened_apps.length > 0 ? (
              <ul className="mt-2 flex flex-col">
                {month.opened_apps.slice(0, 3).map((app) => (
                  <li key={app.app_id} className="flex items-center gap-3 border-b border-black/10 py-2.5 last:border-b-0">
                    <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-[#F4EFE6] ring-1 ring-black/5">
                      {app.icon ? <img src={app.icon} alt="" className="h-6 w-6 object-contain" /> : <AppWindow size={17} aria-hidden />}
                    </span>
                    <div className="min-w-0 flex-1">
                      <p className="truncate font-display font-bold">{app.app_id}</p>
                      <p className="truncate text-xs text-black/55">{formatDuration(app.seconds)} bulan ini</p>
                    </div>
                    <span className="shrink-0 font-mono font-bold tabular-nums">{totalOpenedMonth > 0 ? Math.round((app.seconds / totalOpenedMonth) * 100) : 0}%</span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="mt-3 text-sm text-black/55">Belum ada aplikasi terbuka bulan ini.</p>
            )}
          </section>

          <section
            className="bento-card cursor-zoom-in rounded-3xl bg-white p-[22px]"
            title="Klik dua kali untuk memperbesar"
            onDoubleClick={(e) => {
              if (e.target instanceof Element && e.target.closest('button, a')) return;
              setSelectedDetail('breakdown');
            }}
          >
            <header className="flex items-center gap-2">
              <span className="rounded-full bg-[#ECEBF1] p-1.5 text-[#171614] ring-1 ring-black/5">
                <Layers size={16} aria-hidden />
              </span>
              <h2 className="font-display text-[15px] font-bold tracking-tight">Breakdown Aplikasi</h2>
            </header>
            {breakdownTop.length >= 3 ? (
              <svg viewBox="0 0 260 190" className="mx-auto mt-1 h-[180px] w-full" role="img" aria-label="Breakdown aplikasi bulan ini">
                {[0.33, 0.66, 1].map((frac) => (
                  <polygon key={frac} points={radarPolygonPoints(breakdownTop.length, frac)} fill="none" stroke="rgba(23,22,20,0.12)" strokeWidth="1" />
                ))}
                {breakdownTop.map((app, i) => {
                  const [x, y] = radarPoint(130, 95, 58, i, breakdownTop.length);
                  return <line key={app.app_id} x1={130} y1={95} x2={x} y2={y} stroke="rgba(23,22,20,0.12)" strokeWidth="1" />;
                })}
                <polygon
                  points={breakdownTop.map((app, i) => {
                    const [x, y] = radarPoint(130, 95, 58 * (breakdownMax > 0 ? app.seconds / breakdownMax : 0), i, breakdownTop.length);
                    return `${x.toFixed(1)},${y.toFixed(1)}`;
                  }).join(' ')}
                  fill="rgba(96,81,240,0.25)"
                  stroke="#6051F0"
                  strokeWidth="2"
                />
                {breakdownTop.map((app, i) => {
                  const [x, y] = radarPoint(130, 95, 58 * (breakdownMax > 0 ? app.seconds / breakdownMax : 0), i, breakdownTop.length);
                  return <circle key={app.app_id} cx={x} cy={y} r="3" fill="#6758F7" />;
                })}
                {breakdownTop.map((app, i) => {
                  const [x, y] = radarPoint(130, 95, 74, i, breakdownTop.length);
                  const anchor = x < 118 ? 'end' : x > 142 ? 'start' : 'middle';
                  return (
                    <text key={app.app_id} x={x} y={y + 3} textAnchor={anchor} fontSize="10" fontWeight="600" fill="#171614">
                      {shortAppLabel(app.app_id)}
                    </text>
                  );
                })}
              </svg>
            ) : breakdownTop.length > 0 ? (
              <ul className="mt-2 flex flex-col">
                {breakdownTop.map((app) => (
                  <li key={app.app_id} className="flex items-baseline justify-between gap-3 border-b border-black/10 py-2 last:border-b-0">
                    <span className="min-w-0 truncate font-medium">{app.app_id}</span>
                    <span className="shrink-0 font-mono font-bold tabular-nums">{totalOpenedMonth > 0 ? Math.round((app.seconds / totalOpenedMonth) * 100) : 0}%</span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="mt-3 text-sm text-black/55">Belum ada data aplikasi bulan ini.</p>
            )}
          </section>
        </div>
      </section>

      {hoverCell ? (
        <div
          className="pointer-events-none fixed z-[60] -translate-x-1/2 -translate-y-full whitespace-nowrap rounded-full bg-white px-3 py-1.5 text-xs font-semibold shadow-lg ring-1 ring-black/10"
          style={{left: hoverCell.x, top: hoverCell.y - 8}}
        >
          {formatLongDate(hoverCell.day)} · {hoverCell.seconds > 0 ? `Aktif ${formatDuration(hoverCell.seconds)}` : 'Tidak ada aktivitas'}
        </div>
      ) : null}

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
                {selectedDetail === 'ringkasan' && <Activity size={20} aria-hidden />}
                {selectedDetail === 'musik' && <Music size={20} aria-hidden />}
                {selectedDetail === 'proyek' && <FolderOpen size={20} aria-hidden />}
                {selectedDetail === 'bulan' && <CalendarDays size={20} aria-hidden />}
                {selectedDetail === 'terbuka' && <AppWindow size={20} aria-hidden />}
                {selectedDetail === 'timeline' && <CalendarRange size={20} aria-hidden />}
                {selectedDetail === 'progres' && <TrendingUp size={20} aria-hidden />}
                {selectedDetail === 'breakdown' && <Layers size={20} aria-hidden />}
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
                <p className="text-sm text-black/60">
                  Aktif {formatDuration(day?.active_seconds ?? 0)} · laptop menyala {formatDuration(day?.laptop_on_seconds ?? 0)} · idle {formatDuration(day?.idle_seconds ?? 0)} · rentang {formatClock(day?.first_active_at ?? null)} sampai {formatClock(day?.last_active_at ?? null)}
                </p>
                <h3 className="font-display font-bold">Semua aplikasi yang terbuka hari ini</h3>
                {day && day.opened_apps && day.opened_apps.length > 0 ? (
                  <ul className="flex flex-col">
                    {day.opened_apps.slice(0, 20).map((app) => (
                      <li key={app.app_id} className="flex items-center gap-2.5 border-b border-black/10 py-2 last:border-b-0">
                        <AppIcon icon={app.icon} boxClass="bg-black/10 text-[#171614]" />
                        <span className="min-w-0 flex-1 truncate font-medium">{app.app_id}</span>
                        <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(app.seconds)}</span>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada aplikasi terbuka yang tercatat.</p>
                )}
              </div>
            )}

            {selectedDetail === 'ringkasan' && (
              <div className="flex flex-col gap-4">
                <div className="grid grid-cols-2 gap-2">
                  <StatMini label="Laptop menyala" value={formatDuration(day?.laptop_on_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Total fokus" value={formatDuration(day?.active_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Idle" value={formatDuration(day?.idle_seconds ?? 0)} className="bg-[#F4EFE6] ring-black/10" />
                  <StatMini label="Rentang aktif" value={`${formatClock(day?.first_active_at ?? null)} - ${formatClock(day?.last_active_at ?? null)}`} className="bg-[#F4EFE6] ring-black/10" />
                </div>
                <div className="flex flex-wrap items-center gap-2">
                  <button type="button" disabled={busy || !status} onClick={() => void control({command: paused ? 'resume' : 'pause'})} className="flex min-h-11 items-center gap-1.5 rounded-full bg-[#171614] px-4 text-sm font-medium text-white disabled:opacity-50">
                    {paused ? <Play size={15} aria-hidden /> : <Pause size={15} aria-hidden />}
                    {paused ? 'Lanjutkan' : 'Jeda perekaman'}
                  </button>
                </div>
              </div>
            )}

            {selectedDetail === 'musik' && (
              <div className="flex flex-col gap-4">
                {status?.now_playing ? (
                  <div className="flex items-center gap-3 rounded-[14px] bg-[#FFF2EE] p-4 ring-1 ring-[#F0C0B2]">
                    {status.now_playing.art_url ? (
                      <img src={status.now_playing.art_url} alt="" className="h-14 w-14 shrink-0 rounded-xl object-cover" />
                    ) : (
                      <span className="shrink-0 rounded-xl bg-[#E0441F] p-3 text-white"><Music size={24} aria-hidden /></span>
                    )}
                    <div className="min-w-0">
                      <p className="font-mono text-[11px] font-bold tracking-wide text-[#8F261D] uppercase">Sedang diputar</p>
                      <p className="truncate font-display text-xl font-bold">{status.now_playing.title}</p>
                      <p className="truncate text-sm text-black/60">{status.now_playing.artist}</p>
                    </div>
                  </div>
                ) : (
                  <p className="text-black/60">Tidak ada lagu yang sedang tercatat dari player MPRIS mana pun.</p>
                )}
                <h3 className="font-display font-bold">Musik teratas hari ini</h3>
                {day && day.top_tracks.length > 0 ? (
                  <ul className="flex flex-col">
                    {day.top_tracks.slice(0, 20).map((t) => (
                      <li key={`${t.title}-${t.artist}`} className="flex items-center gap-2.5 border-b border-black/10 py-2 last:border-b-0">
                        {t.art_url ? (
                          <img src={t.art_url} alt="" className="h-10 w-10 shrink-0 rounded-md object-cover" />
                        ) : (
                          <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-md bg-[#FFF2EE] text-[#E0441F] ring-1 ring-[#F0C0B2]"><Music size={16} aria-hidden /></span>
                        )}
                        <div className="min-w-0 flex-1">
                          <p className="truncate font-medium">{t.title}</p>
                          <p className="truncate text-xs text-black/55">{t.artist || 'tanpa artis'}</p>
                        </div>
                        <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(t.played_seconds)}</span>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada musik tercatat pada hari ini.</p>
                )}
              </div>
            )}

            {selectedDetail === 'proyek' && (
              <div className="flex flex-col gap-5">
                <div className="flex flex-col gap-3">
                  <h3 className="font-display font-bold">Minimal 10 menit</h3>
                  {projectsTenMin.length > 0 ? (
                    <ul className="flex flex-col">
                      {projectsTenMin.slice(0, 20).map((p) => (
                        <li key={`${p.folder}-${p.app_id}`} className="flex items-center gap-2.5 border-b border-black/10 py-2 last:border-b-0">
                          <AppIcon icon={p.icon} boxClass="bg-black/10 text-[#171614]" />
                          <div className="min-w-0 flex-1">
                            <p className="truncate font-display font-bold">{p.folder}</p>
                            <p className="truncate font-mono text-xs text-black/55">{p.app_id}</p>
                          </div>
                          <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(p.seconds)}</span>
                        </li>
                      ))}
                    </ul>
                  ) : (
                    <p className="text-sm text-black/55">Belum ada proyek yang mencapai 10 menit hari ini.</p>
                  )}
                </div>
                <div className="flex flex-col gap-3">
                  <h3 className="font-display font-bold">Semua proyek hari ini</h3>
                  {day && day.projects && day.projects.length > 0 ? (
                    <ul className="flex flex-col">
                      {day.projects.slice(0, 20).map((p) => (
                        <li key={`${p.folder}-${p.app_id}`} className="flex items-center gap-2.5 border-b border-black/10 py-2 last:border-b-0">
                          <AppIcon icon={p.icon} boxClass="bg-black/10 text-[#171614]" />
                          <div className="min-w-0 flex-1">
                            <p className="truncate font-medium">{p.folder}</p>
                            <p className="truncate font-mono text-xs text-black/55">{p.app_id}</p>
                          </div>
                          <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(p.seconds)}</span>
                        </li>
                      ))}
                    </ul>
                  ) : (
                    <p className="text-sm text-black/55">Belum ada proyek tercatat hari ini.</p>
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
                  <p className="truncate"><span className="font-semibold text-black/60">Aplikasi bulan ini: </span><span className="font-mono font-semibold">{month?.top_apps[0]?.app_id ?? month?.opened_apps?.[0]?.app_id ?? 'belum ada'}</span></p>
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

            {selectedDetail === 'terbuka' && (
              <div className="flex flex-col gap-4">
                {status && status.open_apps && status.open_apps.length > 0 ? (
                  <ul className="flex flex-col">
                    {status.open_apps.map((app) => (
                      <li key={app.app_id} className="flex items-center gap-2.5 border-b border-black/10 py-2 last:border-b-0">
                        <AppIcon icon={app.icon} boxClass="bg-black/10 text-[#171614]" />
                        <span className="min-w-0 flex-1 truncate font-display font-bold">{app.app_id}</span>
                        <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(app.seconds)}</span>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-black/60">Belum ada aplikasi yang sedang terbuka.</p>
                )}
              </div>
            )}

            {selectedDetail === 'timeline' && (
              <div className="flex flex-col">
                {MONTH_LONG_ID.map((name, mi) => {
                  const key = `${timelineYear}-${String(mi + 1).padStart(2, '0')}`;
                  const days = (timelineSummary?.days ?? []).filter((d) => d.day.startsWith(key));
                  const secs = days.reduce((a, x) => a + x.seconds, 0);
                  return (
                    <div key={key} className="flex items-baseline justify-between gap-3 border-b border-black/10 py-2 last:border-b-0">
                      <span className="font-medium">{name}</span>
                      <span className="font-mono text-sm tabular-nums">{days.length} hari aktif · {formatDuration(secs)}</span>
                    </div>
                  );
                })}
              </div>
            )}

            {selectedDetail === 'progres' && (
              <div className="flex flex-col gap-3">
                {month && month.opened_apps && month.opened_apps.length > 0 ? (
                  <ul className="flex flex-col">
                    {month.opened_apps.slice(0, 20).map((app) => (
                      <li key={app.app_id} className="flex items-center gap-3 border-b border-black/10 py-2.5 last:border-b-0">
                        <span className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-[#F4EFE6] ring-1 ring-black/5">
                          {app.icon ? <img src={app.icon} alt="" className="h-6 w-6 object-contain" /> : <AppWindow size={17} aria-hidden />}
                        </span>
                        <div className="min-w-0 flex-1">
                          <p className="truncate font-display font-bold">{app.app_id}</p>
                          <p className="truncate text-xs text-black/55">{formatDuration(app.seconds)} bulan ini</p>
                        </div>
                        <span className="shrink-0 font-mono font-bold tabular-nums">{totalOpenedMonth > 0 ? Math.round((app.seconds / totalOpenedMonth) * 100) : 0}%</span>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada aplikasi terbuka bulan ini.</p>
                )}
              </div>
            )}

            {selectedDetail === 'breakdown' && (
              <div className="flex flex-col gap-3">
                {month && month.opened_apps && month.opened_apps.length > 0 ? (
                  <ul className="flex flex-col">
                    {month.opened_apps.slice(0, 20).map((app) => (
                      <li key={app.app_id} className="flex items-baseline justify-between gap-3 border-b border-black/10 py-2 last:border-b-0">
                        <span className="min-w-0 truncate font-medium">{app.app_id}</span>
                        <span className="shrink-0 font-mono font-bold tabular-nums">{formatDuration(app.seconds)} · {totalOpenedMonth > 0 ? Math.round((app.seconds / totalOpenedMonth) * 100) : 0}%</span>
                      </li>
                    ))}
                  </ul>
                ) : (
                  <p className="text-sm text-black/55">Belum ada data aplikasi bulan ini.</p>
                )}
              </div>
            )}
          </div>
        </div>
      ) : null}

      <footer className="mt-5 flex flex-wrap justify-between gap-2 text-xs text-black/50">
        <span>
          Terakhir diperbarui{' '}
          <span className="font-mono tabular-nums">
            {refreshedAt ? refreshedAt.toLocaleTimeString('id-ID', {hour: '2-digit', minute: '2-digit'}) : '--:--'}
          </span>
        </span>
      </footer>
    </main>
  );
}
