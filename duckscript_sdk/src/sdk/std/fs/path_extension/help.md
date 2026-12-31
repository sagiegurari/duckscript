```sh
var = path_extension path
```

This command will return the extension of the last path element, without the leading dot.<br>
If there is no extension, an empty string is returned.

### Parameters

The path to extract the extension from.

### Return Value

The extension without the leading dot, or an empty string if there is none.

### Examples

```sh
extension = path_extension ./dir/file.txt
assert_eq ${extension} txt

extension = path_extension ./dir/archive.tar.gz
assert_eq ${extension} gz
```
