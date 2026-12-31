```sh
var = regex_replace text pattern replacement
```

Returns new value of text after replacing all matches of the regular
expression pattern with the replacement value.

The replacement can reference capture groups with `$1`, `$2`, etc. or with
`$name` for named groups, and `$$` inserts a literal `$`.
Do not use the `${name}` form, as it is expanded as a variable by duckscript
before the command runs.

Note that a backslash in a script must be escaped, for example write `\\d`
in the script to pass `\d` in the pattern.

### Parameters

* The full text
* The regular expression pattern
* The replacement text

### Return Value

The updated text. An invalid pattern returns an error.

### Examples

```sh
updated = regex_replace "abc 123 def 456" "\\d+" "X"
assert_eq ${updated} "abc X def X"

updated = regex_replace "2026-12-31" "(\\d+)-(\\d+)-(\\d+)" "$3/$2/$1"
assert_eq ${updated} "31/12/2026"
```
