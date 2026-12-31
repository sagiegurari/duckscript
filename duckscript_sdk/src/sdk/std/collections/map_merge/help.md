```sh
var = map_merge target_handle source_handle [source_handle]*
```

Merges all source maps into the target map in place. When the same key
exists in multiple maps, the value from the later source map wins. The
source maps are not modified.

### Parameters

* The target map handle.
* One or more source map handles.

### Return Value

True if the maps were merged.

### Examples

```sh
target = map
map_put ${target} key1 value1

source = map
map_put ${source} key1 overridden
map_put ${source} key2 value2

result = map_merge ${target} ${source}
assert_eq ${result} true

value = map_get ${target} key1
assert_eq ${value} overridden
```
