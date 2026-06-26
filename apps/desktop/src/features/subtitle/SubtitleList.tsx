import { createMemo, Show } from "solid-js";
import { createVirtualizer } from "@tanstack/solid-virtual";

import { reviewActions, reviewState } from "../../app/state/reviewStore";
import { bridge } from "../../services/tauri/bridge";

export function SubtitleList() {
  let scrollElement: HTMLDivElement | undefined;
  const entries = createMemo(() => reviewState.project?.entries ?? []);
  const rowVirtualizer = createVirtualizer({
    get count() {
      return entries().length;
    },
    getScrollElement: () => scrollElement ?? null,
    estimateSize: () => 34,
    overscan: 12,
  });

  async function selectRow(index: number) {
    try {
      reviewActions.setProject(await bridge.setCurrentIndex(index));
    } catch (error) {
      reviewActions.setError(error instanceof Error ? error.message : String(error));
    }
  }

  return (
    <section class="min-h-0 overflow-hidden">
      <div class="panel-heading">Subtitle Index</div>
      <div ref={scrollElement} class="h-full overflow-auto pb-8">
        <Show
          when={reviewState.project}
          fallback={<div class="empty-state">No subtitle loaded</div>}
        >
          <div class="relative w-full" style={{ height: `${rowVirtualizer.getTotalSize()}px` }}>
            {/* eslint-disable-next-line solid/prefer-for */}
            {rowVirtualizer.getVirtualItems().map((virtualRow) => {
              const entry = entries()[virtualRow.index];
              return (
                <button
                  type="button"
                  class="subtitle-row absolute left-0 top-0"
                  classList={{
                    "subtitle-row-active": reviewState.project?.current_index === virtualRow.index,
                    "subtitle-row-dirty": entry.dirty,
                  }}
                  style={{ transform: `translateY(${virtualRow.start}px)` }}
                  onClick={() => selectRow(virtualRow.index)}
                >
                  <span class="w-10 text-right tabular-nums text-zinc-500">{entry.index}</span>
                  <span class="min-w-0 flex-1 truncate">{entry.text_current}</span>
                  <Show when={entry.reviewed}>
                    <span class="rounded border border-emerald-700 px-1 text-[10px] text-emerald-300">
                      OK
                    </span>
                  </Show>
                </button>
              );
            })}
          </div>
        </Show>
      </div>
    </section>
  );
}
