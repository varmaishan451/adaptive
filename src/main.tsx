import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./app/App";
import { WidgetHostRouter } from "./features/widgets/WidgetHostRouter";
import "./styles/tokens.css";
import "./styles/global.css";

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
