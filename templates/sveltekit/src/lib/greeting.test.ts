import { describe, expect, it } from "vitest";
import { greeting } from "./greeting";

describe("greeting", () => {
  it("names the visitor", () => {
    expect(greeting("Ada")).toContain("Ada");
  });
});
