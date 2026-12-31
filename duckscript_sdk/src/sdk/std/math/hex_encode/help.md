```sh
str = hex_encode num
str = hex_encode "hi"
str = hex_encode --string 123
```

Converts a value to the corresponding hexadecimal string.<br>
An integer number is converted as before (for example 255 to 0xff), with no support for negative numbers.<br>
A plain string is encoded as its UTF-8 bytes (for example "hi" to 6869), and a handle to binary data is encoded as its bytes.<br>
Use --string to force string encoding for numeric looking values.

### Parameters

* Optional --string flag to force string encoding.
* An integer number, a plain string value, or a handle to binary data.

### Return Value

The corresponding hexadecimal string.

### Examples

```sh
str = hex_encode 255
assert_eq ${str} 0xff

str = hex_encode "hi"
assert_eq ${str} 6869
```
