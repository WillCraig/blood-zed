; Functions
(fn_item) @function.around
(fn_item
  body: (block
    "{" (_)* @function.inside
    "}"))

; Types, traits, services, and impls
[
  (struct_item)
  (enum_item)
  (trait_item)
  (impl_item)
  (service_item)
  (layer_item)
  (bundle_item)
] @class.around

(struct_item
  (field) @class.inside)
(enum_item
  (variant) @class.inside)
(trait_item
  (fn_item) @class.inside)
(impl_item
  (fn_item) @class.inside)
(service_item
  (_) @class.inside)

; Comments
((line_comment)+ @comment.around)
((doc_comment)+ @comment.around)
