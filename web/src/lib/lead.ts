// "You took the lead!": when finishing a chore puts you ahead of the other person in chore
// points, the server says so (`took_lead` in the reply) and holds their "You just lost the
// lead by N points" alert for 5 minutes. This shows a reward animation and asks for an
// optional message to add to it (POST /api/lead-alerts/{id}). Skip, or leaving the page,
// sends the fixed text alone (straight away, or when the 5 minutes run out).
import { api } from './api';
import './lead.css';

/** Mirrors TookLead in server/src/lead/mod.rs. */
export interface TookLead {
  event_id: number;
  from: string; // the person passed
  gap: number;
  last_message: string | null; // offered again
}

let open: HTMLElement | null = null;

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, className = '', text = '') =>
  Object.assign(document.createElement(tag), { className, textContent: text });

const points = (n: number) => `${n} point${n === 1 ? '' : 's'}`;

/** Closes the overlay without sending (Undo, which cancels the alert anyway). */
export function closeCelebration() {
  open?.remove();
  open = null;
}

/** `undo`: for a frequent chore tap, an Undo button (which also cancels the alert). */
export function celebrate(lead: TookLead, undo?: () => void) {
  closeCelebration();
  const overlay = el('div', 'lead-overlay');
  const card = el('div', 'lead-card');
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-label', 'You took the lead');
  // Confetti: a few emoji that burst out from the trophy (still with "reduce motion").
  const burst = el('div', 'lead-burst');
  burst.setAttribute('aria-hidden', 'true');
  ['🎉', '⭐', '✨', '🎊', '⭐', '✨', '🎉', '🎊'].forEach((emoji, index) => {
    const piece = el('span', '', emoji);
    piece.style.setProperty('--angle', `${index * 45}deg`);
    burst.append(piece);
  });
  const trophy = el('div', 'lead-trophy', '🏆');
  trophy.setAttribute('aria-hidden', 'true');
  const fixed = `You just lost the lead by ${points(lead.gap)}.`;
  const label = el('label', 'lead-label');
  label.append(el('span', 'muted', `${lead.from} gets: “${fixed}” Add a message:`));
  const message = el('textarea');
  message.maxLength = 200;
  message.rows = 2;
  message.value = lead.last_message ?? '';
  label.append(message);
  const error = el('p', 'error');
  const send = el('button', '', 'Send');
  const skip = el('button', 'quiet', 'Skip');
  send.type = skip.type = 'button';
  const finish = async (text: string | null) => {
    send.disabled = skip.disabled = true;
    try {
      await api(`/api/lead-alerts/${lead.event_id}`, { method: 'POST', body: { message: text } });
      closeCelebration();
    } catch (e) {
      error.textContent = (e as Error).message;
      skip.disabled = false;
      skip.textContent = 'Close';
      skip.onclick = closeCelebration;
    }
  };
  send.addEventListener('click', () => finish(message.value.trim() || null));
  skip.addEventListener('click', () => finish(null));
  const buttons = el('div', 'lead-buttons');
  if (undo) {
    const back = el('button', 'quiet lead-undo', 'Undo');
    back.type = 'button';
    back.addEventListener('click', undo);
    buttons.append(back);
  }
  buttons.append(skip, send);
  card.append(burst, trophy, el('h2', '', 'You took the lead!'), el('p', '', `Ahead of ${lead.from} by ${points(lead.gap)}.`), label, error, buttons);
  overlay.append(card);
  document.body.append(overlay);
  open = overlay;
}
