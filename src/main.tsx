import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./app/App";
import { WidgetHostRouter } from "./features/widgets/WidgetHostRouter";
import "./styles/tokens.css";
import "./styles/global.css";

function installNativeShellGuards() {
  window.addEventListener("contextmenu", (event) => {
    const target = event.target as HTMLElement | null;
    if (target?.closest("input, textarea")) {
      return;
    }
    event.preventDefault();
  });

  window.addEventListener("dragstart", (event) => {
    event.preventDefault();
  });

  window.addEventListener(
    "wheel",
    (event) => {
      if (event.ctrlKey) {
        event.preventDefault();
      }
    },
    { passive: false },
  );

  window.addEventListener("keydown", (event) => {
    const key = event.key.toLowerCase();
    if (event.key === "F5") {
      event.preventDefault();
      return;
    }
    if (event.altKey && (event.key === "ArrowLeft" || event.key === "ArrowRight")) {
      event.preventDefault();
      return;
    }
    if (
      (event.ctrlKey || event.metaKey) &&
      ["r", "p", "s", "f", "g", "u", "+", "-", "=", "0"].includes(key)
    ) {
      event.preventDefault();
    }
  });
}

installNativeShellGuards();

const hash = window.location.hash;
const isWidgetRoute = hash === "#launcher" || hash.startsWith("#widget/");

if (isWidgetRoute) {
  document.documentElement.classList.add("is-desktop-widget");
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {isWidgetRoute ? <WidgetHostRouter hash={hash} /> : <App />}
  </React.StrictMode>,
);
