// The recipe page's A− / A+ buttons: steps the instructions' text size, and remembers
// the choice on this device (a laptop and a phone across the kitchen want different sizes).
const SIZES = [0.95, 1.05, 1.2, 1.4, 1.65, 1.95]; // rem
const DEFAULT = 1;
const KEY = 'recipeTextSize';

export function setupTextSize(body: HTMLElement) {
  const smaller = document.querySelector<HTMLButtonElement>('#text-smaller')!;
  const bigger = document.querySelector<HTMLButtonElement>('#text-bigger')!;
  const saved = localStorage.getItem(KEY);
  let step = saved !== null && SIZES[Number(saved)] ? Number(saved) : DEFAULT;

  function apply() {
    body.style.fontSize = `${SIZES[step]}rem`;
    smaller.disabled = step === 0;
    bigger.disabled = step === SIZES.length - 1;
    localStorage.setItem(KEY, String(step));
  }

  smaller.addEventListener('click', () => (step = Math.max(0, step - 1), apply()));
  bigger.addEventListener('click', () => (step = Math.min(SIZES.length - 1, step + 1), apply()));
  apply();
}
