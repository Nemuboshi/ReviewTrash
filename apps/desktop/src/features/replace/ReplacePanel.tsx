import { createSignal } from "solid-js";

import { reviewActions } from "../../app/state/reviewStore";
import { bridge } from "../../services/tauri/bridge";

export function ReplacePanel() {
  const [findText, setFindText] = createSignal("");
  const [replaceText, setReplaceText] = createSignal("");

  async function replaceCurrent() {
    const project = await bridge.replaceCurrentView({
      find_text: findText(),
      replace_text: replaceText(),
    });
    reviewActions.setProject(project);
    reviewActions.setStatus("Replace current completed.");
  }

  async function replaceAll() {
    const project = await bridge.replaceAllView({
      find_text: findText(),
      replace_text: replaceText(),
    });
    reviewActions.setProject(project);
    reviewActions.setStatus("Replace all completed.");
  }

  async function run(action: () => Promise<void>) {
    if (!findText()) {
      reviewActions.setError("Enter text to find first.");
      return;
    }
    try {
      await action();
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <div class="grid grid-cols-[1fr_1fr_auto_auto] gap-2 border-b border-zinc-800 px-3 py-2">
      <input
        class="input"
        placeholder="Find"
        value={findText()}
        onInput={(event) => setFindText(event.currentTarget.value)}
      />
      <input
        class="input"
        placeholder="Replace with"
        value={replaceText()}
        onInput={(event) => setReplaceText(event.currentTarget.value)}
      />
      <button class="toolbar-button" type="button" onClick={() => run(replaceCurrent)}>
        Replace Current
      </button>
      <button class="toolbar-button" type="button" onClick={() => run(replaceAll)}>
        Replace All
      </button>
    </div>
  );
}
