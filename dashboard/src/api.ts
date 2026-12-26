import {invoke} from '@tauri-apps/api/core';
import type {ControlResponse, DaySummary, HarikuStatus, MonthSummary} from './types';

// Semua akses data lewat command Tauri di src-tauri/src/main.rs.
export function getDaySummary(day: string): Promise<DaySummary> {
  return invoke<DaySummary>('get_day_summary', {day});
}

export function getMonthSummary(month: string): Promise<MonthSummary> {
  return invoke<MonthSummary>('get_month_summary', {month});
}

export function getStatus(): Promise<HarikuStatus> {
  return invoke<HarikuStatus>('get_status');
}

export function sendControl(command: Record<string, unknown>): Promise<ControlResponse> {
  return invoke<ControlResponse>('control', {command});
}
