import "../styles.css";
import "../visual-treatment.css";
import "../navigation-treatment.css";
import { mountFruitboard } from "../mount";
import {
  createTauriBoardAdapter,
  createTauriExportAssociationsAdapter,
  createTauriLibraryScanAdapter,
  createTauriPlatform,
} from "../platform/tauri";

const container = document.querySelector<HTMLElement>("#root");

if (!container) {
  throw new Error("The Fruitboard root element is missing.");
}

mountFruitboard(
  container,
  createTauriPlatform(),
  createTauriLibraryScanAdapter(),
  createTauriBoardAdapter(),
  {
    libraryRenderContext: "native",
    mediaAssociationsAdapter: createTauriExportAssociationsAdapter(),
  },
);
