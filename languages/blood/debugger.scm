(parameter
  name: (identifier) @debug-variable)

(let_statement
  pattern: (primary
    (path
      .
      (path_segment
        (identifier) @debug-variable)
      .)))

(loop_state
  name: (identifier) @debug-variable)

; First segment of a value path: `total`, or `order` in `order.lines`.
(primary
  (path
    .
    (path_segment
      (identifier) @debug-variable)
    (#not-match? @debug-variable "^[A-Z]")))

(self) @debug-variable

(block) @debug-scope
