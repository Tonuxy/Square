import { invoke } from "@tauri-apps/api/core";
export const api = (op, args = {}) => invoke("api", { op, args });
export function edges(node) {
  function sync() {
    node.classList.toggle("above", node.scrollTop > 1);
    node.classList.toggle(
      "below",
      node.scrollTop + node.clientHeight < node.scrollHeight - 1,
    );
  }
  const r = new ResizeObserver(sync),
    m = new MutationObserver(sync);
  r.observe(node);
  m.observe(node, { childList: true, subtree: true });
  node.addEventListener("scroll", sync);
  return {
    destroy() {
      r.disconnect();
      m.disconnect();
      node.removeEventListener("scroll", sync);
    },
  };
}
export function press(node, callback) {
  let t,
    held = false;
  function cancelClick(e) {
    if (held) {
      e.stopImmediatePropagation();
      e.preventDefault();
      held = false;
    }
  }
  function start(e) {
    held = false;
    if (e.pointerType === "touch") {
      clearTimeout(t);
      t = setTimeout(() => {
        held = true;
        callback(e);
      }, 480);
    }
  }
  function stop() {
    clearTimeout(t);
  }
  node.addEventListener("click", cancelClick, true);
  node.addEventListener("pointerdown", start);
  node.addEventListener("pointerup", stop);
  node.addEventListener("pointercancel", stop);
  return {
    update(cb) {
      callback = cb;
    },
    destroy() {
      stop();
      node.removeEventListener("click", cancelClick, true);
      node.removeEventListener("pointerdown", start);
      node.removeEventListener("pointerup", stop);
      node.removeEventListener("pointercancel", stop);
    },
  };
}
