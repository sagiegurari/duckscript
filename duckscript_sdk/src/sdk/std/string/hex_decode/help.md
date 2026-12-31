```sh
var = hex_decode text
```

Decodes the provided hexadecimal text back to text, interpreting the decoded
bytes as UTF-8. Both lowercase and uppercase hexadecimal characters are
accepted. The value must not have a `0x` prefix.

### Parameters

The hexadecimal text to decode.

### Return Value

The decoded text. An error is returned for an odd number of characters, a
non hexadecimal character, or decoded bytes which are not valid UTF-8.

### Examples

```sh
decoded = hex_decode "68656c6c6f"
assert_eq ${decoded} "hello"
```
