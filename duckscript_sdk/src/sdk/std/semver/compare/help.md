```sh
output = semver_compare value1 value2
```

Compares two semver values by precedence, ignoring any build metadata.

### Parameters

Two semver values to compare.

### Return Value

* `-1` if the first value is older than the second value
* `0` if both values have equal precedence
* `1` if the first value is newer than the second value

### Examples

```sh
result = semver_compare 1.2.3 2.2.3
assert_eq ${result} -1

result = semver_compare 1.2.3 1.2.3
assert_eq ${result} 0

result = semver_compare 2.2.3 1.2.3
assert_eq ${result} 1
```
