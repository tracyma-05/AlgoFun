/** Where to go after the sign-in. Only a path inside the page counts: the value comes back through the browser. */
export function returnPath(state: unknown): string {
  const path = (state as { path?: unknown } | null | undefined)?.path;
  return typeof path === 'string' && /^\/(?![/\\])/.test(path) ? path : '/';
}
