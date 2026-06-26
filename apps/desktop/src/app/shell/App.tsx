import { createEffect, onCleanup, Show } from "solid-js";
import { convertFileSrc } from "@tauri-apps/api/core";

import { IssuesPanel } from "../../features/issues/IssuesPanel";
import { ImagePreview } from "../../features/images/ImagePreview";
import { ProjectToolbar } from "../../features/project/ProjectToolbar";
import { ReplacePanel } from "../../features/replace/ReplacePanel";
import { ReviewControls } from "../../features/review/ReviewControls";
import { SubtitleEditor } from "../../features/subtitle/SubtitleEditor";
import { SubtitleList } from "../../features/subtitle/SubtitleList";
import { reviewActions, reviewState } from "../state/reviewStore";
import { bridge } from "../../services/tauri/bridge";

export function App() {
  const handleKeyDown = (event: KeyboardEvent) => {
    const target = event.target as HTMLElement | null;
    const editing = target?.tagName === "TEXTAREA" || target?.tagName === "INPUT";
    if (event.ctrlKey && event.key.toLowerCase() === "s") {
      event.preventDefault();
      void bridge.saveSubtitle().then((response) => {
        reviewActions.setStatus(`Save succeeded, backup created: ${response.backup_path}`);
      });
      return;
    }
    if (event.ctrlKey && event.key.toLowerCase() === "r") {
      event.preventDefault();
      void bridge.toggleReviewed().then((project) => reviewActions.setProject(project));
      return;
    }
    if (editing) {
      return;
    }
    if (event.key === "F8") {
      event.preventDefault();
      void bridge.nextUnreviewed().then((project) => reviewActions.setProject(project));
    }
    if (event.key === "F9") {
      event.preventDefault();
      void bridge.nextModified().then((project) => reviewActions.setProject(project));
    }
  };

  window.addEventListener("keydown", handleKeyDown);
  const autosaveId = window.setInterval(() => {
    if (reviewState.project) {
      void bridge
        .autosaveSnapshot()
        .catch((error) =>
          reviewActions.setError(error instanceof Error ? error.message : String(error))
        );
    }
  }, 45_000);
  onCleanup(() => {
    window.removeEventListener("keydown", handleKeyDown);
    window.clearInterval(autosaveId);
  });

  createEffect(() => {
    const project = reviewState.project;
    if (!project) {
      reviewActions.setImage(null);
      return;
    }
    void bridge
      .matchImage(project.current_index)
      .then((image) => {
        reviewActions.setImage(image);
        if (image.path) {
          reviewActions.cacheImage(project.current_index, convertFileSrc(image.path));
        }
      })
      .catch((error) =>
        reviewActions.setError(error instanceof Error ? error.message : String(error))
      );

    const start = Math.max(0, project.current_index - 3);
    const end = Math.min(project.entries.length - 1, project.current_index + 3);
    for (let index = start; index <= end; index += 1) {
      if (index === project.current_index || reviewState.imageCache[index]) {
        continue;
      }
      void bridge.matchImage(index).then((image) => {
        if (image.path) {
          reviewActions.cacheImage(index, convertFileSrc(image.path));
        }
      });
    }
  });

  return (
    <main class="flex h-screen flex-col bg-zinc-950 text-zinc-100">
      <ProjectToolbar />
      <Show when={reviewState.hasAutosaveSnapshot}>
        <div class="flex items-center gap-3 border-b border-amber-800 bg-amber-950 px-3 py-2 text-sm text-amber-100">
          <span>Unsaved autosave data was found.</span>
          <button
            class="toolbar-button"
            type="button"
            onClick={() => {
              void bridge.restoreAutosaveSnapshot().then((project) => {
                reviewActions.setProject(project);
                reviewActions.setHasAutosaveSnapshot(false);
                reviewActions.setStatus("Autosave content restored.");
              });
            }}
          >
            Restore
          </button>
          <button
            class="toolbar-button"
            type="button"
            onClick={() => reviewActions.setHasAutosaveSnapshot(false)}
          >
            Ignore
          </button>
        </div>
      </Show>
      <section class="grid min-h-0 flex-1 grid-cols-[360px_minmax(0,1fr)] border-t border-zinc-800">
        <aside class="grid min-h-0 grid-rows-[minmax(0,1fr)_220px] border-r border-zinc-800 bg-zinc-925">
          <SubtitleList />
          <IssuesPanel />
        </aside>
        <section class="grid min-h-0 grid-rows-[minmax(240px,0.85fr)_minmax(300px,1fr)]">
          <ImagePreview />
          <div class="grid min-h-0 grid-rows-[auto_auto_minmax(0,1fr)] border-t border-zinc-800">
            <ReviewControls />
            <ReplacePanel />
            <SubtitleEditor />
          </div>
        </section>
      </section>
      <footer class="flex h-8 items-center justify-between border-t border-zinc-800 px-3 text-xs text-zinc-400">
        <span>{reviewState.status}</span>
        <Show when={reviewState.error}>
          <span class="text-red-300">{reviewState.error}</span>
        </Show>
      </footer>
    </main>
  );
}
