```sh
num = hex_decode str
text = hex_decode --string str
```

Decode a hexadecimal string.<br>
By default it is decoded to the corresponding integer number, with no support for negative numbers.<br>
With the --string flag, the hex bytes are decoded to a UTF-8 string.

### Parameters

* Optional --string flag to decode to a string instead of a number.
* A hexadecimal string.

### Return Value

The corresponding integer number, or with --string the decoded string.

### Examples

```sh
hex_num = set 0xff
num = hex_decode ${hex_num}
res = calc ${num} + 1
assert_eq ${res} 256

text = hex_decode --string 6869
assert_eq ${text} hi
```
