import { open } from "@tauri-apps/plugin-dialog";
import { Dialog } from "@kobalte/core/dialog";
import { Save } from "lucide-solid";
import { createSignal } from "solid-js";

import { reviewActions } from "../../app/state/reviewStore";
import { bridge } from "../../services/tauri/bridge";

export function ProjectToolbar() {
  const [assPath, setAssPath] = createSignal("");
  const [imageDir, setImageDir] = createSignal("");
  const [projectDir, setProjectDir] = createSignal("");

  async function selectAss() {
    const selected = await open({
      multiple: false,
      filters: [{ name: "ASS Subtitle", extensions: ["ass"] }],
    });
    if (selected && !Array.isArray(selected)) {
      setAssPath(selected);
    }
  }

  async function selectImageDir() {
    const selected = await open({ multiple: false, directory: true });
    if (selected && !Array.isArray(selected)) {
      setImageDir(selected);
    }
  }

  async function selectProjectDir() {
    const selected = await open({ multiple: false, directory: true });
    if (selected && !Array.isArray(selected)) {
      setProjectDir(selected);
    }
  }

  async function createProject() {
    try {
      reviewActions.startLoading();
      const project = await bridge.newProject({
        ass_path: assPath(),
        image_dir: imageDir(),
        project_dir: projectDir(),
      });
      reviewActions.setProject(project);
      reviewActions.setStatus(`Project initialized: ${project.project_path ?? ""}`);
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    } finally {
      reviewActions.finishLoading();
    }
  }

  async function openProject() {
    try {
      reviewActions.startLoading();
      const selected = await open({
        multiple: false,
        filters: [{ name: "Subtitle Project", extensions: ["json"] }],
      });
      if (!selected || Array.isArray(selected)) {
        return;
      }
      const project = await bridge.openProject({ project_path: selected });
      reviewActions.setProject(project);
      reviewActions.setStatus(`Project opened: ${project.project_path ?? selected}`);
      const snapshot = await bridge.checkAutosaveSnapshot();
      reviewActions.setHasAutosaveSnapshot(Boolean(snapshot));
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    } finally {
      reviewActions.finishLoading();
    }
  }

  async function saveSubtitle() {
    try {
      const response = await bridge.saveSubtitle();
      reviewActions.setStatus(`Save succeeded, backup created: ${response.backup_path}`);
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <header class="flex h-12 items-center gap-2 border-b border-zinc-800 bg-zinc-950 px-3">
      <strong class="mr-4 text-sm font-semibold tracking-normal text-zinc-100">ReviewTrash</strong>
      <Dialog>
        <Dialog.Trigger class="toolbar-button">New Project</Dialog.Trigger>
        <Dialog.Portal>
          <Dialog.Overlay class="dialog-overlay" />
          <Dialog.Content class="dialog-content">
            <div class="mb-4">
              <Dialog.Title class="text-base font-semibold text-zinc-100">New Project</Dialog.Title>
              <Dialog.Description class="mt-1 text-sm text-zinc-400">
                Select an ASS subtitle file, PNG image folder, and project config folder.
              </Dialog.Description>
            </div>
            <div class="grid gap-3">
              <PathPicker label="ASS Subtitle" value={assPath()} onBrowse={selectAss} />
              <PathPicker label="Image Folder" value={imageDir()} onBrowse={selectImageDir} />
              <PathPicker label="Project Folder" value={projectDir()} onBrowse={selectProjectDir} />
            </div>
            <div class="mt-5 flex justify-end gap-2">
              <Dialog.CloseButton class="toolbar-button">Cancel</Dialog.CloseButton>
              <Dialog.CloseButton class="toolbar-button" onClick={createProject}>
                Create
              </Dialog.CloseButton>
            </div>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog>
      <button class="toolbar-button" type="button" onClick={openProject}>
        Open Project
      </button>
      <button class="toolbar-button" type="button" onClick={saveSubtitle} title="Save Subtitle">
        <Save size={16} />
        Save
      </button>
    </header>
  );
}

interface PathPickerProps {
  label: string;
  value: string;
  onBrowse: () => void;
}

function PathPicker(props: PathPickerProps) {
  return (
    <label class="grid gap-1 text-xs text-zinc-400">
      {props.label}
      <div class="grid grid-cols-[minmax(0,1fr)_auto] gap-2">
        <input class="input" readonly value={props.value} />
        <button class="toolbar-button" type="button" onClick={() => props.onBrowse()}>
          Browse
        </button>
      </div>
    </label>
  );
}
