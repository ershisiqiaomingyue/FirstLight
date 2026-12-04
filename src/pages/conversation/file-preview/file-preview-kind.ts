import { IMAGE_FILE_MIME_TYPES } from "./image-mime-types.ts";
import { MEDIA_FILE_MIME_TYPES } from "./media-mime-types.ts";

export type FilePreviewKind = "image" | "pdf" | "audio" | "video";
export type FilePreview = { kind: FilePreviewKind; mimeType: string };

/** Images and PDFs, which local reads send whole. From Orca `shared/file-preview/file-preview-kind.ts`. */
export const IMAGE_AND_PDF_PREVIEW_MIME_TYPES: Readonly<Record<string, string>> = Object.freeze({
  ...IMAGE_FILE_MIME_TYPES,
  ".avif": "image/avif",
  ".pdf": "application/pdf",
});

const RASTER_IMAGE_MIME_TYPES = new Set([
  "image/apng",
  "image/bmp",
  "image/gif",
  "image/ico",
  "image/jpeg",
  "image/jpg",
  "image/pjpeg",
  "image/png",
  "image/vnd.microsoft.icon",
  "image/webp",
  "image/x-bmp",
  "image/x-icon",
  "image/x-ms-bmp",
]);

/** The extension as `.ext`, lower-cased; a bare dotfile such as `.mp4` has none. */
export function filePreviewExtension(filePath: string): string {
  const name = filePath.slice(Math.max(filePath.lastIndexOf("/"), filePath.lastIndexOf("\\")) + 1);
  const dot = name.lastIndexOf(".");
  return dot <= 0 ? "" : name.slice(dot).toLowerCase();
}

/** Which viewer opens a file; null means it has no preview and opens as text or as binary. */
export function filePreviewForPath(filePath: string): FilePreview | null {
  const extension = filePreviewExtension(filePath);
  const document = IMAGE_AND_PDF_PREVIEW_MIME_TYPES[extension];
  if (document) {
    return { kind: document === "application/pdf" ? "pdf" : "image", mimeType: document };
  }
  const media = MEDIA_FILE_MIME_TYPES[extension];
  if (media) {
    return { kind: media.startsWith("audio/") ? "audio" : "video", mimeType: media };
  }
  return null;
}

function isKnownRasterImageMimeType(mimeType: string | undefined): boolean {
  const normalized = mimeType?.split(";", 1)[0]?.trim().toLowerCase();
  return Boolean(normalized && RASTER_IMAGE_MIME_TYPES.has(normalized));
}

/** Images an image element without an SVG engine can draw. */
export function isRasterImagePath(filePath: string): boolean {
  const preview = filePreviewForPath(filePath);
  return preview?.kind === "image" && isKnownRasterImageMimeType(preview.mimeType);
}

/** Audio and video always stream by range; their players can't take base64. */
export function streamsPreviewByRange(preview: FilePreview | null): boolean {
  return preview?.kind === "audio" || preview?.kind === "video";
}

/** Images and PDFs read a URL when their viewer asks, and base64 elsewhere. */
export function isDocumentPreview(preview: FilePreview | null): boolean {
  return preview?.kind === "image" || preview?.kind === "pdf";
}
