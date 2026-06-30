import { createEffect, onCleanup, Show } from "solid-js";

import type { ImageMatchView, ProjectView } from "../contracts/bindings";
import { IssuesPanel } from "./features/issues/IssuesPanel";
import { ImagePreview } from "./features/images/ImagePreview";
import { ProjectToolbar } from "./features/project/ProjectToolbar";
import { ReplacePanel } from "./features/replace/ReplacePanel";
import { ReviewControls } from "./features/review/ReviewControls";
import { SubtitleEditor } from "./features/subtitle/SubtitleEditor";
import { SubtitleList } from "./features/subtitle/SubtitleList";
import { reviewActions, reviewState } from "./state/reviewStore";
import { bridge } from "./services/bridge";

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

  let imageRequestId = 0;
  let imageCacheProjectKey: string | null = null;
  const preloadedImages = new Map<number, HTMLImageElement>();

  createEffect(() => {
    const project = reviewState.project;
    if (!project) {
      imageRequestId += 1;
      imageCacheProjectKey = null;
      preloadedImages.clear();
      reviewActions.setImage(null);
      reviewActions.setImageCache({});
      return;
    }

    const projectKey = getProjectKey(project);
    if (projectKey !== imageCacheProjectKey) {
      imageRequestId += 1;
      imageCacheProjectKey = projectKey;
      preloadedImages.clear();
      reviewActions.setImageCache({});
    }

    const requestId = ++imageRequestId;
    const currentIndex = project.current_index;
    const indexes = imageWindowIndexes(currentIndex, project.entries.length);

    void Promise.all(
      indexes.map((index) =>
        bridge
          .matchImage(index)
          .then((image) => ({ image, index }))
          .catch((error) => ({ error, index }))
      )
    ).then((results) => {
      if (requestId !== imageRequestId) {
        return;
      }

      const nextCache: Record<number, string> = {};
      const nextIndexes = new Set(indexes);
      let currentImage: ImageMatchView | null = null;

      for (const result of results) {
        if ("error" in result) {
          if (result.index === currentIndex) {
            reviewActions.setError(
              result.error instanceof Error ? result.error.message : String(result.error)
            );
          }
          continue;
        }

        if (result.index === currentIndex) {
          currentImage = result.image;
        }
        if (result.image.url) {
          nextCache[result.index] = result.image.url;
          preloadImage(preloadedImages, result.index, result.image.url);
        }
      }

      for (const index of preloadedImages.keys()) {
        if (!nextIndexes.has(index)) {
          preloadedImages.delete(index);
        }
      }

      reviewActions.setImage(currentImage);
      reviewActions.setImageCache(nextCache);
    });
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

const IMAGE_PRELOAD_RADIUS = 3;

function getProjectKey(project: ProjectView): string {
  return `${project.project_path ?? ""}|${project.ass_path}|${project.image_dir}`;
}

function imageWindowIndexes(currentIndex: number, total: number): number[] {
  const start = Math.max(0, currentIndex - IMAGE_PRELOAD_RADIUS);
  const end = Math.min(total - 1, currentIndex + IMAGE_PRELOAD_RADIUS);
  const indexes: number[] = [];
  for (let index = start; index <= end; index += 1) {
    indexes.push(index);
  }
  return indexes;
}

function preloadImage(cache: Map<number, HTMLImageElement>, index: number, url: string) {
  const cached = cache.get(index);
  if (cached?.src === url) {
    return;
  }

  const image = new Image();
  image.decoding = "async";
  image.src = url;
  cache.set(index, image);
}
