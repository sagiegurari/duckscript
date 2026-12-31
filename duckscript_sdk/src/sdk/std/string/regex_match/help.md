```sh
var = regex_match text pattern
```

Returns true if the provided text matches the provided regular expression
pattern (anywhere in the text, the pattern is not anchored automatically).

Note that a backslash in a script must be escaped, for example write `\\d`
in the script to pass `\d` in the pattern.

### Parameters

* The text to search in
* The regular expression pattern

### Return Value

**true** if the text matches the pattern, **false** otherwise.
An invalid pattern returns an error.

### Examples

```sh
result = regex_match abc123 "\\d+"
assert_eq ${result} true

result = regex_match abc "\\d+"
assert_eq ${result} false
```
