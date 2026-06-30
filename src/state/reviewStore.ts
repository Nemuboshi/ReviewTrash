import { createStore } from "solid-js/store";

import type { ImageMatchView, ProjectView } from "../../contracts/bindings";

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
  setImageCache(imageCache: Record<number, string>) {
    setState("imageCache", imageCache);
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
