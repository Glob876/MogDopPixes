import init, { start_editor, type EditorHandle } from "./wasm-app/mogdoppixes_app";

export interface MountOptions {
  theme?: "light" | "dark";
}

export interface PixesInstance {
  destroy(): void;
  hasPanicked(): boolean;
}

let wasmReady: Promise<unknown> | undefined;

async function ensureWasm(): Promise<void> {
  if (!wasmReady) {
    wasmReady = init();
  }
  await wasmReady;
}

/**
 * Mount the MogDopPixes egui editor into a canvas or container element on any web page.
 */
export async function mountPixes(
  target: string | HTMLElement,
  options: MountOptions = {},
): Promise<PixesInstance> {
  const element =
    typeof target === "string"
      ? document.querySelector<HTMLElement>(target)
      : target;
  if (!element) {
    throw new Error("MogDopPixes: целевой элемент не найден.");
  }

  let canvas: HTMLCanvasElement;
  let createdCanvas = false;
  if (element instanceof HTMLCanvasElement) {
    canvas = element;
  } else {
    canvas = document.createElement("canvas");
    canvas.style.width = "100%";
    canvas.style.height = "100%";
    canvas.style.display = "block";
    canvas.tabIndex = 0;
    element.append(canvas);
    createdCanvas = true;
  }

  await ensureWasm();
  const handle: EditorHandle = await start_editor(canvas, options.theme);

  const onBeforeUnload = (event: BeforeUnloadEvent): string | undefined => {
    if ((window as unknown as { __pixes_dirty__?: boolean }).__pixes_dirty__) {
      event.preventDefault();
      event.returnValue = "";
      return "";
    }
    return undefined;
  };
  window.addEventListener("beforeunload", onBeforeUnload);

  return {
    destroy() {
      window.removeEventListener("beforeunload", onBeforeUnload);
      handle.destroy();
      if (createdCanvas && canvas.parentElement === element) {
        canvas.remove();
      }
    },
    hasPanicked() {
      return handle.has_panicked();
    },
  };
}

declare global {
  interface Window {
    MogDopPixes?: {
      mount: typeof mountPixes;
    };
  }
}

if (typeof window !== "undefined") {
  window.MogDopPixes = { mount: mountPixes };
}
