import { invoke } from "@tauri-apps/api/core";

import type {
  AppError,
  AutosaveSnapshotView,
  ImageMatchView,
  NewProjectRequest,
  OpenProjectRequest,
  ProjectView,
  ReplaceRequest,
  ReplaceResponse,
  SaveSubtitleResponse,
  UpdateEntryRequest,
} from "../../contracts/bindings";

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    const appError = error as Partial<AppError>;
    throw new Error(appError.message ?? String(error));
  }
}

export const bridge = {
  currentProject: () => call<ProjectView>("current_project"),
  newProject: (request: NewProjectRequest) => call<ProjectView>("new_project", { request }),
  openProject: (request: OpenProjectRequest) => call<ProjectView>("open_project", { request }),
  autosaveSnapshot: () => call<void>("autosave_snapshot"),
  checkAutosaveSnapshot: () => call<AutosaveSnapshotView | null>("check_autosave_snapshot"),
  restoreAutosaveSnapshot: () => call<ProjectView>("restore_autosave_snapshot"),
  updateEntry: (request: UpdateEntryRequest) => call<ProjectView>("update_entry", { request }),
  saveSubtitle: () => call<SaveSubtitleResponse>("save_subtitle"),
  setCurrentIndex: (index: number) => call<ProjectView>("set_current_index", { index }),
  toggleReviewed: () => call<ProjectView>("toggle_reviewed"),
  nextUnreviewed: () => call<ProjectView>("next_unreviewed"),
  nextModified: () => call<ProjectView>("next_modified"),
  replaceCurrent: (request: ReplaceRequest) =>
    call<ReplaceResponse>("replace_current", { request }),
  replaceAll: (request: ReplaceRequest) => call<ReplaceResponse>("replace_all", { request }),
  replaceCurrentView: (request: ReplaceRequest) =>
    call<ProjectView>("replace_current_view", { request }),
  replaceAllView: (request: ReplaceRequest) => call<ProjectView>("replace_all_view", { request }),
  matchImage: (index: number) => call<ImageMatchView>("match_image", { index }),
};
