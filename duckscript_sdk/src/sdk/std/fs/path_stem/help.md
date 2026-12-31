```sh
var = path_stem path
```

This command will return the stem of the last path element, which is the file name without its extension.<br>
If there is no file name, for example for the root path, an empty string is returned.

### Parameters

The path to extract the stem from.

### Return Value

The file name without its extension, or an empty string if there is no file name.

### Examples

```sh
stem = path_stem ./dir/file.txt
assert_eq ${stem} file

stem = path_stem ./dir/archive.tar.gz
assert_eq ${stem} archive.tar
```
