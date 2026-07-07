(function () {
  if (window.__DOCBUILDER_RECORDER__) return;
  window.__DOCBUILDER_RECORDER__ = true;

  const WINDOW_ID = "__WINDOW_ID__";
  const PARENT_WINDOW_ID = "__PARENT_WINDOW_ID__";

  async function invoke(cmd, args) {
    const internals = window.__TAURI_INTERNALS__;
    if (internals?.invoke) {
      return internals.invoke(cmd, args);
    }
    const tauri = window.__TAURI__;
    const fn = tauri?.core?.invoke || tauri?.invoke;
    if (fn) {
      return fn(cmd, args);
    }
  }

  function getSelector(el) {
    if (!el || el === document || el === document.documentElement) return "";
    if (el.dataset?.testid) {
      return `[data-testid="${el.dataset.testid}"]`;
    }
    if (el.id) {
      return `#${CSS.escape(el.id)}`;
    }
    const ariaLabel = el.getAttribute?.("aria-label");
    if (ariaLabel) {
      return `[aria-label="${ariaLabel}"]`;
    }
    const path = [];
    let current = el;
    while (current && current !== document.body && path.length < 4) {
      let selector = current.tagName.toLowerCase();
      if (current.className && typeof current.className === "string") {
        const cls = current.className.trim().split(/\s+/)[0];
        if (cls) selector += "." + CSS.escape(cls);
      }
      path.unshift(selector);
      current = current.parentElement;
    }
    return path.join(" > ");
  }

  function resolveClickTarget(el) {
    if (!el || el === document) return el;
    return (
      el.closest?.(
        'button, a, [role="button"], input[type="button"], input[type="submit"], label, summary',
      ) || el
    );
  }

  function getElementLabel(el) {
    if (!el) return "";

    const candidates = [
      el.innerText,
      el.textContent,
      el.value,
      el.getAttribute?.("aria-label"),
      el.getAttribute?.("title"),
      el.getAttribute?.("alt"),
      el.getAttribute?.("placeholder"),
      el.getAttribute?.("name"),
    ];

    for (const candidate of candidates) {
      const text = String(candidate ?? "").replace(/\s+/g, " ").trim();
      if (text) return text.slice(0, 100);
    }

    return "";
  }

  function buildStep(action, target, value) {
    const resolvedTarget =
      action === "click" ? resolveClickTarget(target) : target;

    return {
      windowId: WINDOW_ID,
      parentWindowId: PARENT_WINDOW_ID || null,
      action,
      url: location.href,
      title: document.title,
      target: resolvedTarget
        ? {
            selector: getSelector(resolvedTarget),
            tag_name: resolvedTarget.tagName?.toLowerCase(),
            text: getElementLabel(resolvedTarget),
            role: resolvedTarget.getAttribute?.("role"),
            aria_label: resolvedTarget.getAttribute?.("aria-label"),
          }
        : null,
      value: value ?? null,
    };
  }

  function record(action, target, value) {
    invoke("record_step", { step: buildStep(action, target, value) }).catch((err) => {
      console.warn("[DocBuilder] record_step failed:", err);
    });
  }

  document.addEventListener(
    "click",
    (e) => {
      const link = e.target.closest?.("a");
      if (
        link &&
        (link.target === "_blank" || link.getAttribute("target") === "_blank")
      ) {
        e.preventDefault();
        invoke("open_popup_window", {
          url: link.href,
          parentWindowId: WINDOW_ID,
          windowName: link.target || "_blank",
        }).catch(() => {});
        record("click", link);
        return;
      }
      record("click", e.target);
    },
    true,
  );

  document.addEventListener(
    "input",
    (e) => {
      const el = e.target;
      if (el.tagName === "INPUT" || el.tagName === "TEXTAREA") {
        const isPassword = el.type === "password";
        record("input", el, isPassword ? "***" : el.value);
      }
    },
    true,
  );

  document.addEventListener(
    "change",
    (e) => {
      const el = e.target;
      if (el.tagName === "SELECT") {
        record("select", el, el.value);
      }
    },
    true,
  );

  document.addEventListener(
    "submit",
    (e) => {
      record("submit", e.target);
    },
    true,
  );

  let scrollTimer;
  window.addEventListener(
    "scroll",
    () => {
      clearTimeout(scrollTimer);
      scrollTimer = setTimeout(() => {
        record("scroll", document.documentElement, String(window.scrollY));
      }, 500);
    },
    true,
  );

  record("navigate", null);

  const originalPushState = history.pushState;
  history.pushState = function (...args) {
    originalPushState.apply(this, args);
    record("navigate", null);
  };
  const originalReplaceState = history.replaceState;
  history.replaceState = function (...args) {
    originalReplaceState.apply(this, args);
    record("navigate", null);
  };
  window.addEventListener("popstate", () => record("navigate", null));

  const originalOpen = window.open;
  window.open = function (url, name, features) {
    invoke("open_popup_window", {
      url: url?.toString() || "",
      parentWindowId: WINDOW_ID,
      windowName: name || "",
      features: features || "",
    }).catch(() => {});
    record("popup_open", null, url?.toString());
    return null;
  };

  invoke("recorder_ready", { windowId: WINDOW_ID }).catch(() => {});
})();
