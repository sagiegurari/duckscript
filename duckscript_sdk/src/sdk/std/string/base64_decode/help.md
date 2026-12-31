```sh
handle = base64_decode text
text = base64_decode --string text
```

Decodes the provided base64 textual value.<br>
By default a handle to the binary data is returned.<br>
With the --string flag, the decoded UTF-8 string is returned directly.

### Parameters

* Optional --string flag to return the decoded string instead of a handle.
* The base64 textual value to decode.

### Return Value

A handle to the binary data, or with --string the decoded string.

### Examples

```sh
text = base64_decode --string aGVsbG8gd29ybGQ=
assert_eq ${text} "hello world"

handle = base64_decode aGVsbG8gd29ybGQ=
text = bytes_to_string ${handle}
release ${handle}
assert_eq ${text} "hello world"
```
