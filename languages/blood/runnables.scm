; Inline "run" indicators for Blood tests (`test "name" { ... }`).
((test_item
  name: (string
    (string_content) @run @test_name))
  (#set! tag blood-test))

; Inline "run" indicator for `fn main` (but not `fn Type.main`).
((fn_item
  "fn"
  .
  name: (identifier) @run
  .
  (parameters))
  (#eq? @run "main")
  (#set! tag blood-main))
