import { For, Show } from "solid-js";

import { reviewActions, reviewState } from "../../app/state/reviewStore";
import { bridge } from "../../services/tauri/bridge";

export function IssuesPanel() {
  async function jumpToIssue(row: number | null) {
    if (row === null) {
      return;
    }
    try {
      reviewActions.setProject(await bridge.setCurrentIndex(row));
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <section class="min-h-0 border-t border-zinc-800">
      <div class="panel-heading">Issues</div>
      <div class="h-full overflow-auto pb-8">
        <Show
          when={(reviewState.project?.issues.length ?? 0) > 0}
          fallback={<div class="empty-state">No issues</div>}
        >
          <For each={reviewState.project?.issues ?? []}>
            {(issue) => (
              <button
                class="block w-full border-b border-zinc-800 px-3 py-2 text-left text-xs text-amber-200 hover:bg-zinc-900"
                type="button"
                onClick={() => jumpToIssue(issue.row)}
              >
                [{issue.kind}] {issue.message}
              </button>
            )}
          </For>
        </Show>
      </div>
    </section>
  );
}
