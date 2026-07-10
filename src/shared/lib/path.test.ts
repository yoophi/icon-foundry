import { describe, expect, it } from "vitest";
import { deriveOutputName, fileNameFromPath, isSupportedImagePath } from "./path";

describe("path helpers", () => {
  it("derives output names from Unix and Windows paths", () => {
    expect(deriveOutputName("/Users/me/Dog Photo.jpeg")).toBe("Dog Photo");
    expect(deriveOutputName("C:\\images\\mark.PNG")).toBe("mark");
  });

  it("recognizes supported source images", () => {
    expect(isSupportedImagePath("icon.WEBP")).toBe(true);
    expect(isSupportedImagePath("icon.svg")).toBe(false);
  });

  it("extracts a file name", () => {
    expect(fileNameFromPath("/tmp/source.png")).toBe("source.png");
  });
});
