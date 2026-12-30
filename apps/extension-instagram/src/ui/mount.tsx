import "./styles.css";

import { type ReactNode, StrictMode } from "react";
import { createRoot } from "react-dom/client";

export function mount(content: ReactNode): void {
  const container = document.getElementById("root");
  if (!container) {
    throw new Error("root element missing");
  }
  createRoot(container).render(<StrictMode>{content}</StrictMode>);
}
