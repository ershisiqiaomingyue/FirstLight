import assert from "node:assert/strict";
import test from "node:test";
import {
  filePreviewForPath,
  isRasterImagePath,
  streamsPreviewByRange,
} from "../src/pages/conversation/file-preview/file-preview-kind.ts";

test("preview kind follows the file extension", () => {
  assert.equal(filePreviewForPath("notes/random_note.md"), null);
  assert.equal(filePreviewForPath("shots/pane.png")?.kind, "image");
  assert.equal(filePreviewForPath("shots/pane.svg")?.kind, "image");
  assert.equal(isRasterImagePath("shots/pane.svg"), false);
  assert.equal(isRasterImagePath("shots/pane.png"), true);
  assert.equal(filePreviewForPath("clip.mp4")?.kind, "video");
  assert.equal(streamsPreviewByRange(filePreviewForPath("clip.mp4")), true);
  assert.equal(filePreviewForPath("spec.pdf")?.kind, "pdf");
});
