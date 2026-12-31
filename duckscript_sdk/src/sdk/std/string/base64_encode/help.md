```sh
text = base64_encode handle
text = base64_encode "hello world"
```

Encodes using base64 the provided value and returns the encoded text value.<br>
The value can be a handle to binary data or a plain string (encoded as UTF-8).

### Parameters

The handle to the binary data to encode, or a plain string value.

### Return Value

The encoded textual value.

### Examples

```sh
text = base64_encode "hello world"
assert_eq ${text} aGVsbG8gd29ybGQ=

handle = string_to_bytes "hello world"
text = base64_encode ${handle}
release ${handle}
assert_eq ${text} aGVsbG8gd29ybGQ=
```
