```sh
var = titlecase text
```

Converts the provided string into title case. Words are separated by
whitespace; the first letter of each word is converted to uppercase and the
remaining letters to lowercase. Non letter characters are kept as is.

### Parameters

The string to convert.

### Return Value

The converted string.

### Examples

```sh
string = titlecase "hello WORLD"
assert_eq ${string} "Hello World"
```
