import { mountPixes } from "./embed";

export { mountPixes, type MountOptions, type PixesInstance } from "./embed";

const root = document.querySelector<HTMLElement>("#pixes-root");
if (root) {
  mountPixes(root).catch((error) => {
    console.error("MogDopPixes: ошибка запуска egui/WASM:", error);
    root.textContent = "Не удалось загрузить редактор MogDopPixes (WebGL/WASM).";
  });
}
