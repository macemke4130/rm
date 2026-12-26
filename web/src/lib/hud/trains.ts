// The train board, on the heads up display and the Transit page: departures each way
// from 38th Street Station
// (GET /api/hud/trains, which our server caches for 30 seconds). Countdowns are worked
// out here from each departure's time, so they tick between fetches.
// With a 12-minute walk (8 minutes running), each departure gets a cue:
//   14+ min: "Leave by 8:30"   12–14: "Leave now"   8–12: "Run!"   under 8: "Too late"
// Each direction shows the next 3 you can still make, after at most one you can't; the
// heads up display passes { count: 3, missed: false } for just the next three you can make.
import { api } from '../api';
import './trains.css';

export interface Departure {
  time: number; // seconds since 1970
  live: boolean; // tracked live (false: timetable time)
  destination: string;
  route: string;
  problem: string | null; // e.g. "Skipped"
}

export interface Board {
  directions: { label: string; departures: Departure[] }[];
  alerts: { text: string; stop_closed: boolean }[];
  stale: boolean;
  problem: string | null;
}

const WALK = 12;
const RUN = 8;
const clock = new Intl.DateTimeFormat(undefined, { hour: 'numeric', minute: '2-digit' });

export const loadBoard = () => api<Board>('/api/hud/trains');

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = '') =>
  Object.assign(document.createElement(tag), { className, textContent: text });

/** [cue text, class] for a departure `minutes` away. */
function cue(minutes: number, time: number): [string, string] {
  if (minutes < RUN) return ['Too late', 'late'];
  if (minutes < WALK) return ['Run!', 'run'];
  if (minutes < WALK + 2) return ['Leave now', 'go'];
  return [`Leave by ${clock.format(new Date((time - WALK * 60) * 1000))}`, 'later'];
}

function row(departure: Departure, now: number) {
  const minutes = Math.floor((departure.time - now) / 60);
  const [text, kind] = cue(minutes, departure.time);
  const item = el('li', `departure ${kind}`);
  const when = el('div', 'when');
  when.append(el('span', 'minutes', minutes < 1 ? 'Now' : `${minutes} min`), el('span', 'time', clock.format(new Date(departure.time * 1000))));
  const about = el('div', 'about');
  about.append(el('span', 'cue', text));
  const details = [departure.route && `${departure.route} Line`, departure.destination, departure.live ? '' : 'scheduled'];
  about.append(el('span', 'detail', details.filter(Boolean).join(' · ')));
  if (departure.problem) about.append(el('span', 'trouble', departure.problem));
  item.append(when, about);
  return item;
}

/** Draws the service alerts into `box` (the Transit page; the display leaves them out).
 *  Returns how many there are. */
export function drawAlerts(box: HTMLElement, board: Board) {
  box.replaceChildren(...board.alerts.map((alert) =>
    el('li', alert.stop_closed ? 'closed' : '', alert.stop_closed ? `Stop closed: ${alert.text}` : alert.text)));
  return board.alerts.length;
}

/** Draws the departures into `box`, as of now. */
export function drawBoard(box: HTMLElement, board: Board, { count = 3, missed: showMissed = true } = {}) {
  const now = Date.now() / 1000;
  const columns = board.directions.map((direction) => {
    const column = el('section', 'direction');
    column.append(el('h3', '', direction.label));
    const upcoming = direction.departures.filter((departure) => departure.time > now);
    const missed = upcoming.filter((departure) => departure.time - now < RUN * 60).slice(-1).filter(() => showMissed);
    const catchable = upcoming.filter((departure) => departure.time - now >= RUN * 60).slice(0, count);
    const list = el('ol');
    list.append(...[...missed, ...catchable].map((departure) => row(departure, now)));
    column.append(list.childElementCount ? list : el('p', 'muted', board.problem ?? 'No departures listed'));
    return column;
  });
  const parts: HTMLElement[] = [el('div', 'directions')];
  parts[0].append(...columns);
  if (board.stale) parts.push(el('p', 'muted small', "Couldn't reach Metro Transit just now; showing the last update."));
  box.replaceChildren(...parts);
}
