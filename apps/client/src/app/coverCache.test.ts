import { describe, it, expect } from "vitest";
import { checkImageSize } from "./coverCache";

describe("artwork header limits", () => {
  it("allows square or rectangular drafts and blocks decompression-sized images before decode", () => {
    const buffer = new ArrayBuffer(24);
    const png = new DataView(buffer);
    png.setUint32(0, 0x89504e47);
    png.setUint32(4, 0x0d0a1a0a);
    png.setUint32(12, 0x49484452);
    png.setUint32(16, 3000);
    png.setUint32(20, 1600);
    expect(() => checkImageSize(buffer, "image/png")).not.toThrow();
    expect(() => checkImageSize(buffer, "image/jpeg")).toThrow();
    png.setUint32(16, 7000);
    png.setUint32(20, 7000);
    expect(() => checkImageSize(buffer, "image/png")).toThrow();
    png.setUint32(20, 0);
    expect(() => checkImageSize(buffer, "image/png")).toThrow();
  });
  it("does not trust a claimed file type", () => {
    for (const type of ["image/webp", "image/jpeg", "image/png"]) {
      expect(() => checkImageSize(new ArrayBuffer(100), type)).toThrow();
    }
  });
});
