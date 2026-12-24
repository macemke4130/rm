// Bike shop types (matching the Rust structs in server/src/bikes/) and small helpers.
import { api } from '../api';
import { dayKey } from '../chores';

export interface Bike {
  id: number;
  owner: string;
  brand: string;
  model: string;
  year: number | null;
  serial_number: string | null;
  nickname: string | null;
  color: string | null;
  retired: boolean;
  strava_bike_id: number | null;
  start_distance_m: number;
  distance_m: number; // starting total + imported rides since
}

/** An imported Strava ride (server/src/rides/mod.rs). */
export interface Ride {
  strava_id: number;
  strava_bike_id: number;
  name: string;
  sport_type: string;
  distance_m: number;
  started_at: string;
}

/** A Strava bike with imported rides that isn't linked to one of our bikes yet. */
export interface UnlinkedBike {
  strava_bike_id: number;
  rides: number;
  distance_m: number;
  last_ride_name: string;
  last_ride_at: string;
  imported_by: string;
}

const METERS_PER_MILE = 1609.344;
/** "1,234 mi" (or "12.3 mi" under 100). */
export function miles(meters: number): string {
  const value = meters / METERS_PER_MILE;
  return `${value.toLocaleString(undefined, { maximumFractionDigits: value < 100 ? 1 : 0 })} mi`;
}
export const milesToMeters = (value: number) => Math.round(value * METERS_PER_MILE);

export interface Labor {
  id: number;
  ticket_id: number;
  name: string;
  note: string | null;
  done_by: string | null;
  done_at: string | null;
}

/** A status's stage, which the server's rules use (only Done finishes a ticket). */
export type Status = 'open' | 'in_progress' | 'done';

/** A named status (server/src/bikes/statuses.rs): the three built-ins plus any added. */
export interface BikeStatus {
  id: number;
  name: string;
  stage: Status;
  builtin_stage: Status | null; // null for added statuses
  used: number; // tickets with this status
}

export const STAGE_LABELS: Record<Status, string> = { open: 'Not started', in_progress: 'In progress', done: 'Finished' };
export const loadStatuses = () => api<BikeStatus[]>('/api/bike-statuses');

export interface Ticket {
  id: number;
  bike_id: number;
  status: Status; // the stage
  status_id: number | null;
  status_name: string | null;
  notes: string | null; // cleaned HTML from the server
  needed_by: string | null; // "2027-01-10", a date at home
  requested_by: string;
  created_at: string;
  done_by: string | null;
  done_at: string | null;
  labor: Labor[];
  parts: import('./parts').TicketPart[];
}

export interface Task {
  id: number;
  name: string;
  category: string | null;
}

export const PEOPLE = ['Mace', 'Risa'];
export const STATUS_LABELS: Record<Status, string> = { open: 'Open', in_progress: 'In progress', done: 'Done' };

export const loadBikes = () => api<Bike[]>('/api/bikes');
export const bikeName = (bike: Bike) => bike.nickname ?? `${bike.brand} ${bike.model}`;
export const bikeLabel = (bike: Bike) => `${bike.owner}'s ${bikeName(bike)}`;

/** "Surly Cross-Check · 2019 · Blue · Serial ABC123" (the make is shown if there's a nickname). */
export function bikeDetails(bike: Bike): string {
  const make = bike.nickname ? `${bike.brand} ${bike.model}` : null;
  const serial = bike.serial_number ? `Serial ${bike.serial_number}` : null;
  return [make, bike.year, bike.color, serial].filter(Boolean).join(' · ');
}

/** "Fri, Jan 10" for a timestamp, or for a "2027-01-10" date (read as a date at home). */
export function shortDate(value: string): string {
  const date = /^\d{4}-\d{2}-\d{2}$/.test(value) ? new Date(`${value}T00:00`) : new Date(value);
  return date.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' });
}

/** "Needed today", "Needed by Fri, Jan 10", "Overdue: needed Mon, Jan 6", or "". */
export function neededText(ticket: Ticket): string {
  if (!ticket.needed_by || ticket.status === 'done') return '';
  const today = dayKey(new Date());
  if (ticket.needed_by < today) return `Overdue: needed ${shortDate(ticket.needed_by)}`;
  if (ticket.needed_by === today) return 'Needed today';
  const days = daysBetween(today, ticket.needed_by);
  return `Needed by ${shortDate(ticket.needed_by)} - ${days} day${days === 1 ? '' : 's'} from now`;
}

/** Whole days from one "YYYY-MM-DD" to another. Both are read as UTC midnight, so
 *  daylight saving changes can't make a day 23 or 25 hours long. */
function daysBetween(from: string, to: string): number {
  const utc = (day: string) => Date.UTC(Number(day.slice(0, 4)), Number(day.slice(5, 7)) - 1, Number(day.slice(8, 10)));
  return Math.round((utc(to) - utc(from)) / 86_400_000);
}
