import React from "react";
import ReactDOM from "react-dom/client";
import "@/src/styles/app.css";
import { installTauriFetchBridge } from "@/src/lib/tauri-bridge";
import { App } from "@/src/App";

installTauriFetchBridge();

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
