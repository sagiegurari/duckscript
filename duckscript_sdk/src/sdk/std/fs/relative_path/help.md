```sh
var = relative_path path base
```

This command will return the path relative to the provided base path.<br>
The calculation is lexical only, the paths do not need to exist and the file system is not accessed.<br>
`.` and `..` components are resolved lexically where possible, and the result uses `/` as the separator.<br>
If both paths are equal, `.` is returned.<br>
An error is returned if one path is absolute and the other is relative, or if the base path has more leading `..` components than the path, as the result cannot be determined lexically in those cases.

### Parameters

* The path to convert to a relative path.
* The base path to calculate the relative path from.

### Return Value

The relative path, or `.` if both paths are equal.

### Examples

```sh
result = relative_path /a/b/c/file.txt /a/b
assert_eq ${result} c/file.txt

result = relative_path /a/d/file.txt /a/b/c
assert_eq ${result} ../../d/file.txt

result = relative_path a/b a/b
assert_eq ${result} .
```
