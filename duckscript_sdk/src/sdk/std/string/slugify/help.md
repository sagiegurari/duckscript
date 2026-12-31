```sh
var = slugify text
```

Converts the provided string into a slug: it is converted to lowercase, every
sequence of non alphanumeric characters is replaced with a single `-`, and
leading or trailing `-` characters are removed.

### Parameters

The string to convert.

### Return Value

The converted string.

### Examples

```sh
string = slugify "Hello, World!"
assert_eq ${string} "hello-world"
```
