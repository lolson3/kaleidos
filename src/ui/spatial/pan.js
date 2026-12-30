// The native child checks pointer ownership before accepting the first key.
export function panKey(event) {
  if (event.defaultPrevented || event.repeat || event.isComposing ||
      event.ctrlKey || event.altKey || event.metaKey || event.shiftKey ||
      !/^[wasd]$/i.test(event.key) || event.target.isContentEditable ||
      event.target.closest?.("input,textarea,select,[role=textbox],[role=combobox],[role=dialog]")) return null;
  return event.key.toUpperCase();
}
