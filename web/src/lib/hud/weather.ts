// The heads up display's weather tile: loads GET /api/hud/weather (Open-Meteo, cached by
// our server for 10 minutes) and draws it: now, then hour by hour for the next 8 hours.
// Weather codes are WMO codes (https://open-meteo.com/en/docs, "WMO Weather interpretation codes").
import { api } from '../api';
import './weather.css';

type Current = { temp: number; feels_like: number; code: number; is_day: boolean; wind_mph: number };
type Hour = { time: string; temp: number; code: number; rain_chance: number | null };
type Day = { date: string; high: number; low: number; code: number; rain_chance: number | null };
export type Weather = { current: Current; hours: Hour[]; days: Day[]; stale: boolean } | { problem: string };

export const loadWeather = () => api<Weather>('/api/hud/weather');

/** [words, day emoji, night emoji] for each WMO code. */
const CODES: Record<number, [string, string, string?]> = {
  0: ['Clear', '☀️', '🌙'], 1: ['Mostly clear', '🌤️', '🌙'], 2: ['Partly cloudy', '⛅', '☁️'], 3: ['Cloudy', '☁️'],
  45: ['Fog', '🌫️'], 48: ['Freezing fog', '🌫️'],
  51: ['Light drizzle', '🌦️', '🌧️'], 53: ['Drizzle', '🌦️', '🌧️'], 55: ['Heavy drizzle', '🌧️'],
  56: ['Freezing drizzle', '🌧️'], 57: ['Freezing drizzle', '🌧️'],
  61: ['Light rain', '🌦️', '🌧️'], 63: ['Rain', '🌧️'], 65: ['Heavy rain', '🌧️'], 66: ['Freezing rain', '🌧️'], 67: ['Freezing rain', '🌧️'],
  71: ['Light snow', '🌨️'], 73: ['Snow', '🌨️'], 75: ['Heavy snow', '❄️'], 77: ['Snow grains', '🌨️'],
  80: ['Light showers', '🌦️', '🌧️'], 81: ['Showers', '🌧️'], 82: ['Heavy showers', '🌧️'],
  85: ['Snow showers', '🌨️'], 86: ['Heavy snow showers', '❄️'],
  95: ['Thunderstorm', '⛈️'], 96: ['Thunderstorm, hail', '⛈️'], 99: ['Thunderstorm, hail', '⛈️'],
};
const words = (code: number) => CODES[code]?.[0] ?? 'Unknown';
const emoji = (code: number, day = true) => { const c = CODES[code]; return !c ? '🌡️' : day ? c[1] : c[2] ?? c[1]; };
const deg = (f: number) => `${Math.round(f)}°`;
const el = (tag: string, className: string, text = '') => Object.assign(document.createElement(tag), { className, textContent: text });
const rain = (chance: number | null) => (chance && chance >= 20 ? el('span', 'rain', `💧${chance}%`) : el('span', 'rain'));
// Times from the server are home time without a zone ("2026-12-25T18:00"): read them as local.
const hourLabel = new Intl.DateTimeFormat(undefined, { hour: 'numeric' });

export function drawWeather(box: HTMLElement, weather: Weather) {
  if ('problem' in weather) return box.replaceChildren(el('p', 'muted', weather.problem));
  const { current: now, hours, days } = weather;
  const today = days[0];
  const head = el('div', 'now');
  head.append(el('span', 'icon', emoji(now.code, now.is_day)), el('span', 'temp', deg(now.temp)));
  const facts = el('div', 'facts');
  facts.append(el('div', 'what', words(now.code)), el('div', 'muted', `Feels ${deg(now.feels_like)} · Wind ${Math.round(now.wind_mph)} mph`));
  if (today) facts.append(el('div', 'muted', `High ${deg(today.high)} · Low ${deg(today.low)}`));
  head.append(facts);
  // The first hour is the current one, already shown above.
  const strip = el('div', 'strip');
  hours.slice(1, 9).forEach((hour) => {
    const cell = el('div', 'cell');
    cell.append(el('span', 'muted', hourLabel.format(new Date(hour.time))), el('span', 'icon', emoji(hour.code)), el('span', '', deg(hour.temp)), rain(hour.rain_chance));
    strip.append(cell);
  });
  box.replaceChildren(head, strip);
  if (weather.stale) box.append(el('p', 'muted stale', 'Weather service unreachable: showing an older forecast'));
}
