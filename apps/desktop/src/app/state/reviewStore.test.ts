import { describe, expect, it } from "vitest";

import { reviewActions, reviewState } from "./reviewStore";

describe("reviewStore", () => {
  it("tracks status and errors", () => {
    reviewActions.setStatus("Ready");
    reviewActions.setError("No subtitle loaded");

    expect(reviewState.status).toBe("Ready");
    expect(reviewState.error).toBe("No subtitle loaded");
  });
});
