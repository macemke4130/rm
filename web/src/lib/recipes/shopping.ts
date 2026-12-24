// The recipe page's "Add to shopping list" panel: a checkbox for each bulleted item
// (usually the ingredients; numbered lists are usually steps), all sent in one request
// so the other person gets a single notification.
import { api } from '../api';
import type { Recipe } from './types';

export function setupShopping(recipe: Recipe, body: HTMLElement) {
  const panel = document.querySelector<HTMLDetailsElement>('#shopping-panel')!;
  const choices = document.querySelector<HTMLDivElement>('#shopping-choices')!;
  const button = document.querySelector<HTMLButtonElement>('#shopping-add')!;
  const status = document.querySelector<HTMLParagraphElement>('#shopping-status')!;
  document.querySelector('#for-title')!.textContent = recipe.title;

  // Bulleted items if there are any, otherwise every list item.
  let items = Array.from(body.querySelectorAll('ul li'));
  if (items.length === 0) items = Array.from(body.querySelectorAll('li'));
  // Only an item's own text, not that of a list inside it; the server allows 128 characters.
  const names = items
    .map((item) => Array.from(item.childNodes).filter((node) => !['UL', 'OL'].includes(node.nodeName)).map((node) => node.textContent).join('').trim().slice(0, 128))
    .filter(Boolean);
  if (names.length === 0) return void (panel.hidden = true);

  choices.replaceChildren(...names.map((name) => {
    const label = document.createElement('label');
    const box = Object.assign(document.createElement('input'), { type: 'checkbox', value: name });
    label.append(box, document.createTextNode(name));
    return label;
  }));

  button.addEventListener('click', async () => {
    const boxes = Array.from(choices.querySelectorAll<HTMLInputElement>('input:checked'));
    if (boxes.length === 0) return void (status.textContent = 'Tick at least one item.');
    button.disabled = true;
    try {
      await api('/api/shopping/bulk', { method: 'POST', body: { items: boxes.map((box) => box.value), notes: `For ${recipe.title}` } });
      status.textContent = `Added ${boxes.length} to the shopping list.`;
      boxes.forEach((box) => (box.checked = false));
    } catch (e) {
      status.textContent = (e as Error).message;
    } finally {
      button.disabled = false;
    }
  });
}
