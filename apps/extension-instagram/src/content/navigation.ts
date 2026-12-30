/** The part of the Navigation API used here. TypeScript has no types for it. */
export type NavigationEvents = Pick<EventTarget, "addEventListener" | "removeEventListener">;

/**
 * Calls `onChange` with the current path and again whenever it changes.
 *
 * Instagram is a single page app and changes pages without a reload. Content
 * scripts run in an isolated world and cannot intercept the page's calls to
 * `history.pushState`, but Navigation API events reach every world.
 */
export function watchPath(
  navigation: NavigationEvents,
  readPath: () => string,
  onChange: (path: string) => void,
): () => void {
  let current: string | null = null;
  const report = () => {
    const path = readPath();
    if (path !== current) {
      current = path;
      onChange(path);
    }
  };
  navigation.addEventListener("currententrychange", report);
  report();
  return () => navigation.removeEventListener("currententrychange", report);
}
