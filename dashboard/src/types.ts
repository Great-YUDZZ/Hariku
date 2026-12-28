// Tipe data yang sama persis dengan struct laporan di crate hariku.
export interface AppTotal {
  app_id: string;
  seconds: number;
  segments: number;
  example_title: string | null;
}

export interface OpenedAppTotal {
  app_id: string;
  seconds: number;
  sessions: number;
  icon: string | null;
}

export interface ProjectTotal {
  folder: string;
  app_id: string;
  seconds: number;
  icon: string | null;
}

export interface TrackTotal {
  title: string;
  artist: string;
  played_seconds: number;
  plays: number;
  skips: number;
  completions: number;
  replays: number;
  art_url: string | null;
}

export interface ArtistTotal {
  artist: string;
  played_seconds: number;
  plays: number;
}

export interface NoteRow {
  day: string;
  mood: string | null;
  body: string;
  created_at: number;
}

export interface DaySummary {
  day: string;
  active_seconds: number;
  laptop_on_seconds: number;
  idle_seconds: number;
  first_active_at: number | null;
  last_active_at: number | null;
  top_apps: AppTotal[];
  top_tracks: TrackTotal[];
  opened_apps: OpenedAppTotal[];
  projects: ProjectTotal[];
  notes: NoteRow[];
}

export interface MonthSummary {
  month: string;
  active_days: number;
  focus_seconds: number;
  music_seconds: number;
  laptop_on_seconds: number;
  top_apps: AppTotal[];
  top_tracks: TrackTotal[];
  opened_apps: OpenedAppTotal[];
  top_artists: ArtistTotal[];
  notes: NoteRow[];
}

export interface YearDay {
  day: string;
  seconds: number;
}

export interface BestMonth {
  month: string;
  active_days: number;
  days_in_month: number;
  percent: number;
}

export interface YearSummary {
  year: number;
  total_active_days: number;
  days: YearDay[];
  best_month: BestMonth | null;
  current_streak: number;
  best_streak: number;
  week: boolean[];
}

export interface NowPlaying {
  player: string;
  title: string;
  artist: string;
  art_url?: string | null;
}

export interface HarikuStatus {
  paused: boolean;
  private_apps: string[];
  current_focus: [string, string | null] | null;
  now_playing: NowPlaying | null;
  known_players: string[];
  open_apps?: {app_id: string; seconds: number; icon?: string | null}[];
}

export interface ControlResponse {
  ok: boolean;
  message: string;
  data?: unknown;
}
