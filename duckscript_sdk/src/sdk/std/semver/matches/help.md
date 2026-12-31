```sh
output = semver_matches version requirement
```

Returns true if the semver value matches the provided version requirement.<br>
The requirement uses the standard semver requirement syntax, for example `^1.2.3`, `~1.2`, `>=1.2.3`, `=1.2.3` or `*`.<br>
Multiple comparators can be combined with commas, and quoting is not required as all arguments after the version are joined into a single requirement.

### Parameters

* The semver value to check
* The version requirement to match against

### Return Value

True if the semver value matches the requirement, else false.

### Examples

```sh
result = semver_matches 1.2.3 ^1.2.0
assert ${result}

result = semver_matches 2.0.0 ^1.2.0
assert_false ${result}

result = semver_matches 1.5.0 >=1.2.0, <2.0.0
assert ${result}
```
