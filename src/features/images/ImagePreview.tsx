import { createMemo } from "solid-js";
import { Show } from "solid-js";

import { reviewState } from "../../state/reviewStore";

export function ImagePreview() {
  const imageUrl = createMemo(() => {
    const index = reviewState.project?.current_index;
    return (
      reviewState.currentImage?.url ?? (index === undefined ? null : reviewState.imageCache[index])
    );
  });

  return (
    <section class="min-h-0 bg-zinc-900">
      <div class="panel-heading">Image Preview</div>
      <div class="flex h-[calc(100%-36px)] items-center justify-center overflow-hidden p-3">
        <Show when={imageUrl()}>
          <img class="max-h-full max-w-full object-contain" src={imageUrl() ?? ""} alt="" />
        </Show>
        <Show when={!imageUrl()}>
          <div class="max-w-md text-center text-sm text-zinc-500">
            {reviewState.currentImage
              ? `No matching image found. Expected: ${reviewState.currentImage.expected_names.join(", ")}`
              : "No image loaded"}
          </div>
        </Show>
      </div>
    </section>
  );
}
