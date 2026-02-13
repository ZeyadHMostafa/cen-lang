```
data

key:data

(data1 data2)

(keyA:data1 keyB:data2 data3)

[Tag]

[Tag(data)Tag]

[Tag(
	data1
	data2
)Tag]

[Tag(
	key: data1
	data2
	data3
)Tag]

[(
	data1
	data2
)]

[!SingleSideTag(
	data1
	data2
)!]

number:7334

"text in string format"

["
	data block with "quotes"
"]

[bytes"
	0x05
"bytes]

[apple"
only closed when matching identifier
is found (doesn't close with " or "])
"apple]

[?] comment

[?
multiline comment
?]

```

```EBNF
content = [sep],[entry,{sep,entry}],[sep]
entry = [name, ":", [sep]], element;

(* main components *)
element = value|group|tag;
group = "(",content,")";
tag = simple_tag|short_tag;
simple_tag = "[",name,[group,name],"]";
short_tag = "[!",name,group,"!]";

(* unparsed components *)
sep = {space|line_comment|long_comment};
line_comment = "[?]", ?non_ender,"\n";
long_comment = "[?", ?non_ender?, "?]";

(* atomic *)
value = number|name|string;
name = alpha,{"_"|alpha|digit};
number = {digit};

(* strings *)
string = literal|block|data
data = "[",name,"\"", ?non_ender?,"\""name, "]";
block = "[\"",?non_ender?,"\"]";
literal = "\"",{non_ender},"\"";

(* single characters *)
alpha = "a".."z"|"A".."Z";
digit = "0".."9";
space = "\n"|"\r"|"\t"|" "|"\s";

(* 
special character meaning anything that doesn't match ending tokens for the expression
if used like "(",?non_ender?,")"
means anything but closing bracket
 *)
?non_ender?
```