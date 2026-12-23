export const titulo = "Pomodoro";

export function montar(onde: HTMLElement): () => void {
  onde.textContent = "Em construção.";
  return () => {};
}
