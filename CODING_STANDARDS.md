# Coding standards

For reviewers. `mise run check` covers everything a tool can check.

- **Process-wide state belongs to the caller.** A public function leaves the
  global rayon pool, the current directory and the environment as it found them.
  Rayon starts its global pool as soon as a parallel iterator runs outside a pool,
  even for one item: check every `par_iter` that a public function can reach.
- **Errors keep their type.** Every error from a public function that returns
  `anyhow::Result` downcasts to `e57_to_las::Error`.
