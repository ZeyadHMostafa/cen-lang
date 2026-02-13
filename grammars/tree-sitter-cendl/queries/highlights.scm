; Keywords/Tags
"[" @punctuation.bracket
"]" @punctuation.bracket
"[!" @punctuation.bracket
"!]" @punctuation.bracket
"(" @punctuation.bracket
")" @punctuation.bracket
":" @punctuation.delimiter
"," @punctuation.delimiter

; Elements
(name) @variable
(number) @number
(string) @string

; Keys
(entry (name) @tag.attribute)

; Tag Identifier
(simple_tag (name) @tag)
(short_tag (name) @tag)

; data
(data) @string.special
(data_content) @string.special
(data ("\"") @string.special)
(data_tag) @tag

; Comments
(line_comment) @comment
(long_comment) @comment