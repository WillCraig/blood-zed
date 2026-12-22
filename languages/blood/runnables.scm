; Inline "run" indicators for Blood tests (`test "name" { ... }`).
((test_item
  name: (string
    (string_content) @run @test_name))
  (#set! tag blood-test))
