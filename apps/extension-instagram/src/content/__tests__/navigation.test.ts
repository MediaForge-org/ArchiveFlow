import { describe, expect, it, vi } from "vitest";

import { watchPath } from "../navigation";

describe("watchPath", () => {
  it("reports the first path and every change once", () => {
    const navigation = new EventTarget();
    const onChange = vi.fn();
    let path = "/";
    const navigate = (next: string) => {
      path = next;
      navigation.dispatchEvent(new Event("currententrychange"));
    };

    const stop = watchPath(navigation, () => path, onChange);
    navigate("/someone/");
    navigate("/someone/");
    navigate("/p/abc/");
    stop();
    navigate("/ignored/");

    expect(onChange.mock.calls).toEqual([["/"], ["/someone/"], ["/p/abc/"]]);
  });
});
