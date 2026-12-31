```sh
handle = regex_captures text pattern
```

Searches the text for the first match of the regular expression pattern and
returns a handle to an array with the capture groups of that match.
The first array value is the full match (group 0), followed by each capture
group in order. A group that did not participate in the match (for example an
unmatched optional group) is returned as an empty string.
If the pattern does not match, an empty array is returned.

Note that a backslash in a script must be escaped, for example write `\\d`
in the script to pass `\d` in the pattern.

### Parameters

* The text to search in
* The regular expression pattern

### Return Value

A handle to the capture groups array. An invalid pattern returns an error.

### Examples

```sh
handle = regex_captures "2026-12-31" "(\\d+)-(\\d+)-(\\d+)"

len = array_length ${handle}
assert_eq ${len} 4

value = array_pop ${handle}
assert_eq ${value} 31

release ${handle}
```
