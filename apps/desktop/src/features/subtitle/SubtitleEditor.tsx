import { createEffect, createMemo, createSignal, Show } from "solid-js";

import { reviewActions, reviewState } from "../../app/state/reviewStore";
import { bridge } from "../../services/tauri/bridge";
import { makeDiffHtml } from "./diff";

export function SubtitleEditor() {
  const current = createMemo(() => {
    const project = reviewState.project;
    return project?.entries[project.current_index] ?? null;
  });
  const [draft, setDraft] = createSignal("");
  const diffHtml = createMemo(() => {
    const entry = current();
    return entry ? makeDiffHtml(entry.text_original, draft()) : "";
  });

  createEffect(() => {
    setDraft(current()?.text_current ?? "");
  });

  async function commit() {
    const entry = current();
    if (!entry || draft() === entry.text_current) {
      return;
    }
    try {
      reviewActions.setProject(
        await bridge.updateEntry({ index: reviewState.project!.current_index, text: draft() })
      );
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <section class="grid min-h-0 grid-cols-2 gap-3 p-3">
      <Show when={current()} fallback={<div class="empty-state col-span-2">No entry selected</div>}>
        {(entry) => {
          return (
            <>
              <div class="flex min-h-0 flex-col">
                <div class="panel-heading px-0">Subtitle Text</div>
                <textarea
                  class="editor-textarea"
                  value={draft()}
                  onInput={(event) => setDraft(event.currentTarget.value)}
                  onBlur={commit}
                />
              </div>
              <div class="grid min-h-0 grid-rows-2 gap-3">
                <div class="min-h-0">
                  <div class="panel-heading px-0">Original</div>
                  <pre class="readonly-box">{entry().text_original}</pre>
                </div>
                <div class="min-h-0">
                  <div class="panel-heading px-0">Diff Highlight</div>
                  {/* makeDiffHtml escapes all user text before adding diff markup. */}
                  {/* eslint-disable-next-line solid/no-innerhtml */}
                  <pre class="readonly-box diff-box" innerHTML={diffHtml()} />
                </div>
              </div>
            </>
          );
        }}
      </Show>
    </section>
  );
}
