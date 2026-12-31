```sh
var = hex_encode text
```

Encodes the provided text as lowercase hexadecimal, using its UTF-8 bytes.

### Parameters

The text to encode.

### Return Value

The hexadecimal encoded text.

### Examples

```sh
encoded = hex_encode "hello"
assert_eq ${encoded} "68656c6c6f"
```
