// NSH scopes Tab within its root. In the embedded player the documentation
// and editor also have tab stops, so wrap the two edges of an open modal.
export function containModalFocus(stage: HTMLElement) {
  const modalSelector = '[aria-modal="true"]:not([inert])';
  const controls = (modal: HTMLElement) =>
    Array.from(
      modal.querySelectorAll<HTMLElement>(
        "button, input, select, textarea, a[href], [tabindex]",
      ),
    ).filter(
      (el) =>
        el.tabIndex >= 0 &&
        !el.matches(":disabled") &&
        !el.closest("[inert]") &&
        el.getClientRects().length,
    );
  const top = () => Array.from(stage.querySelectorAll<HTMLElement>(modalSelector)).at(-1);
  let current: HTMLElement | undefined;
  new MutationObserver(() => {
    const modal = top();
    if (current !== modal) {
      current = modal;
      if (modal && document.activeElement === document.body) {
        (controls(modal)[0] || modal).focus({ preventScroll: true });
      }
    }
  }).observe(stage, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["aria-modal", "inert"],
  });
  stage.addEventListener("keydown", (event) => {
    if (event.key !== "Tab" || event.defaultPrevented) return;
    const modal = top();
    if (!modal || !(event.target instanceof Node) || !modal.contains(event.target)) return;
    const stops = controls(modal);
    const first = stops[0],
      last = stops.at(-1);
    const boundary = event.shiftKey ? first : last;
    if (!boundary || document.activeElement === boundary) {
      event.preventDefault();
      (event.shiftKey ? last : first)?.focus();
    }
  });
}
