import { createStore } from "solid-js/store";

import type { ImageMatchView, ProjectView } from "@review-trash/contracts";

export interface ReviewState {
  project: ProjectView | null;
  currentImage: ImageMatchView | null;
  imageCache: Record<number, string>;
  status: string;
  error: string | null;
  loading: boolean;
  hasAutosaveSnapshot: boolean;
}

const [reviewState, setState] = createStore<ReviewState>({
  project: null,
  currentImage: null,
  imageCache: {},
  status: "Create a project or open an existing project file.",
  error: null,
  loading: false,
  hasAutosaveSnapshot: false,
});

export { reviewState };

export const reviewActions = {
  startLoading() {
    setState("loading", true);
    setState("error", null);
  },
  finishLoading() {
    setState("loading", false);
  },
  setProject(project: ProjectView) {
    setState("project", project);
  },
  setImage(image: ImageMatchView | null) {
    setState("currentImage", image);
  },
  cacheImage(index: number, url: string) {
    setState("imageCache", index, url);
  },
  setStatus(status: string) {
    setState("status", status);
  },
  setError(error: string | null) {
    setState("error", error);
  },
  setHasAutosaveSnapshot(value: boolean) {
    setState("hasAutosaveSnapshot", value);
  },
};
