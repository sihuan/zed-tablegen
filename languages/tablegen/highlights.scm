; Preprocessor / includes
(preprocessor_directive) @keyword
"include" @keyword

; Keywords
[
  "assert"
  "class"
  "multiclass"
  "field"
  "let"
  "def"
  "defm"
  "defset"
  "defvar"
  "in"
] @keyword

[
  "if"
  "else"
  "then"
  "foreach"
] @keyword

; Variables
(identifier) @variable
(var) @variable.special

; Template parameters
(template_arg (identifier) @variable.parameter)

; Types
(type) @type

[
  "bit"
  "int"
  "string"
  "dag"
  "bits"
  "list"
  "code"
] @type.builtin

(class name: (identifier) @type)
(multiclass name: (identifier) @type)
(def name: (value (_) @type))
(defm name: (value (_) @type))
(defset name: (identifier) @type)
(parent_class_list (identifier) @type (value (_) @type)?)
(anonymous_record (identifier) @type)
(anonymous_record (value (_) @type))

((identifier) @type
  (#match? @type "^_*[A-Z][A-Z0-9_]+$"))

; Record fields
(instruction (identifier) @property)
(let_instruction (identifier) @property)

; Bang / cond operators
[
  (bang_operator)
  (cond_operator)
] @function

; Operators
[
  "="
  "#"
  "-"
  ":"
  "..."
] @operator

; Literals
(string) @string
(code) @string.special
(integer) @number
(boolean) @boolean
(uninitialized_value) @constant

; Punctuation
[
  "{"
  "}"
  "["
  "]"
  "("
  ")"
  "<"
  ">"
] @punctuation.bracket

[
  "."
  ","
  ";"
] @punctuation.delimiter

[
  "!"
] @punctuation.special

; Comments
[
  (comment)
  (multiline_comment)
] @comment
