(class
  "class" @context
  name: (identifier) @name) @item

(multiclass
  "multiclass" @context
  name: (identifier) @name) @item

(def
  "def" @context
  name: (value) @name) @item

(defm
  "defm" @context
  name: (value) @name) @item

(defset
  "defset" @context
  name: (identifier) @name) @item

(defvar
  "defvar" @context
  (identifier) @name) @item
