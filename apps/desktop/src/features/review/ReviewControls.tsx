import { reviewActions, reviewState } from "../../app/state/reviewStore";
import { bridge } from "../../services/tauri/bridge";

export function ReviewControls() {
  async function run(action: () => Promise<void>) {
    try {
      await action();
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <div class="flex items-center gap-2 border-b border-zinc-800 px-3 py-2">
      <button
        class="toolbar-button"
        type="button"
        onClick={() =>
          run(() => bridge.toggleReviewed().then((project) => reviewActions.setProject(project)))
        }
      >
        Toggle Reviewed
      </button>
      <button
        class="toolbar-button"
        type="button"
        onClick={() =>
          run(() => bridge.nextUnreviewed().then((project) => reviewActions.setProject(project)))
        }
      >
        Next Unreviewed
      </button>
      <button
        class="toolbar-button"
        type="button"
        onClick={() =>
          run(() => bridge.nextModified().then((project) => reviewActions.setProject(project)))
        }
      >
        Next Modified
      </button>
      <span class="ml-auto text-xs text-zinc-400">
        {reviewState.project
          ? `Current ${reviewState.project.current_index + 1}/${reviewState.project.entries.length} | Reviewed ${reviewState.project.reviewed_indexes.length} | Missing ${reviewState.project.missing_count} | Unsaved ${reviewState.project.dirty_count}`
          : "Progress 0/0"}
      </span>
    </div>
  );
}
