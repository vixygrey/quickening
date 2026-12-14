/**
 * Marks the page as ready once this module has run, so styles can depend on it.
 * TypeScript checks this file through its JSDoc comments; there is no build step.
 *
 * @param {HTMLElement} root
 */
function markReady(root) {
  root.dataset["ready"] = "true";
}

markReady(document.documentElement);
