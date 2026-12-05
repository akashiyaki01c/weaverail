import ReactDOM from "react-dom/client";
import App from "./App";
import { createTheme, MantineProvider } from "@mantine/core";
import { ExtensionProvider } from "./ExtensionContext";
import { SelectionProvider } from "./SelectionContext";
import { setupNativeMenu } from "./nativeMenu";
import "@mantine/core/styles.css";

const theme = createTheme({
  fontFamily: "Roboto, Source Han Sans, sans-serif",
});

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <MantineProvider theme={theme}>
    <ExtensionProvider>
      <SelectionProvider>
        <App />
      </SelectionProvider>
    </ExtensionProvider>
  </MantineProvider>,
);

// Initialize native menu after the app is mounted
// Using setTimeout to ensure Tauri is fully initialized
setTimeout(() => {
  setupNativeMenu().catch((err) => {
    console.error('Failed to setup native menu:', err);
  });
}, 0);
