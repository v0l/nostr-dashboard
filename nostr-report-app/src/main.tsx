import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import App from "./App.tsx";
import { SnortContext } from "@snort/system-react";
import { NostrSystem } from "@snort/system";

const system = new NostrSystem({});

[
  "wss://relay.primal.net",
  "wss://relay.snort.social",
  "wss://relay.damus.io",
].forEach((r) =>
  system.ConnectToRelay(r, {
    read: true,
    write: true,
  }),
);

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <SnortContext value={system}>
      <App />
    </SnortContext>
  </StrictMode>,
);
