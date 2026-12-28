# Changelog

All notable changes to this project will be documented in this file.

## [0.9.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.8.0..v0.9.0) - 2026-12-28

### 💥 Breaking Changes

- `convert_file` and `convert_pointcloud` return `anyhow::Result`. The error downcasts to `e57_to_las::Error`; the new `convert` returns that type directly
- `convert_pointcloud` takes its paths as `&Path` instead of `&String`
- `Error` is `#[non_exhaustive]` and has new variants
- `convert_point` and `LasVersion` use the types of `las` 0.11 instead of 0.9
- Colored scans are rejected for LAS 1.0 and 1.1, which cannot store color

### ⛰️  Features

- Add convert, which returns a Summary and typed errors - ([4f9ba95](https://github.com/nivalis-studio/e57-to-las/commit/4f9ba9522f7ce8c94e77054842a193f465ac4291))

### 🐛 Bug Fixes

- Fail the clap check when cargo tree fails - ([f6f2659](https://github.com/nivalis-studio/e57-to-las/commit/f6f265957a0f50e50d5263a61400441a31e4853b))
- Keep convert_pointcloud free of side effects for its callers - ([3368a14](https://github.com/nivalis-studio/e57-to-las/commit/3368a14692b0b2f92a17570fd83653872ea02d07))
- Remove partial LAS files when conversion fails - ([aed10c5](https://github.com/nivalis-studio/e57-to-las/commit/aed10c537194253fc2bc3ae56b8ebf872b0a03d5))
- Create the output directory before writing stations.json - ([d4deede](https://github.com/nivalis-studio/e57-to-las/commit/d4deede8052fc3230081b4637fce9c40d69b7095))
- Skip points whose coordinates are NaN or infinite - ([8523021](https://github.com/nivalis-studio/e57-to-las/commit/8523021c508b0db705574735a87999b657ac3b4f))
- Fail fast when the LAS version cannot store point colors (#26) - ([67ebd43](https://github.com/nivalis-studio/e57-to-las/commit/67ebd43e0b2f801aa3059cad8f049cb8e5262fe2))
- Print CLI errors as a readable chain instead of a Debug-wrapped enum (#22) - ([d60043a](https://github.com/nivalis-studio/e57-to-las/commit/d60043a27e020b05b73ff4e9caa12296ac63d747))
- Use a local rayon thread pool so convert_file is reusable (#16) - ([5ff0807](https://github.com/nivalis-studio/e57-to-las/commit/5ff080766c52ddbfd5bf3db44bdebf82e52cb1fe))
- Per-axis LAS offset to stop silent precision loss on georeferenced data (#19) - ([658d54d](https://github.com/nivalis-studio/e57-to-las/commit/658d54d04ba7289e238d88aa349a2719785a6600))
- Surface silent GUID fallback and silently dropped invalid points (#18) - ([04a49a4](https://github.com/nivalis-studio/e57-to-las/commit/04a49a4ca0dc94a4bf948064bb543a7495716c2c))
- Backfill missing point colors to avoid write crash on mixed-color data (#15) - ([389a5b7](https://github.com/nivalis-studio/e57-to-las/commit/389a5b73ece860c11ac5a4704b74155669babc85))
- Use abs for max min cartesian (#14) - ([66ef9c1](https://github.com/nivalis-studio/e57-to-las/commit/66ef9c1bc6f04e4f159b6799938b73731bdd02a7))
- Lint - ([d2c68fa](https://github.com/nivalis-studio/e57-to-las/commit/d2c68fae6d503c419fcefa38d0889a8cb59846a8))
- Invalid ref handling - ([0cb9acf](https://github.com/nivalis-studio/e57-to-las/commit/0cb9acfbf9ca34651fe8f30c6818dfebcacbb373))

### 🚜 Refactor

- Write merged and per-station LAS files through one path - ([e491472](https://github.com/nivalis-studio/e57-to-las/commit/e49147225217458db9bbcde39aa9072dcc1eb40f))
- Share the point-cloud read loop and the writer fit check - ([bd2ead9](https://github.com/nivalis-studio/e57-to-las/commit/bd2ead9df3d12635695ec205a45fb8d9d815aa30))
- Unify conversion paths, make merge mode actually parallel (#21) - ([3357acc](https://github.com/nivalis-studio/e57-to-las/commit/3357acc1dcfd3052b6a3117fc6d6b7de60ff7029))
- Improve code quality based on review feedback - ([e027cbe](https://github.com/nivalis-studio/e57-to-las/commit/e027cbe5f608ea5bbdc7df675748016dc8b49392))
- Replace unwrap() calls with proper error handling - ([3dc5c83](https://github.com/nivalis-studio/e57-to-las/commit/3dc5c83511bbd1c4563570540111c1cee72959c7))
- BTreeMap instead of HashMap - ([3a6c699](https://github.com/nivalis-studio/e57-to-las/commit/3a6c69942855eae253ff65d9c53a3a4c049ae71d))
- Replace indexing with iterators in save_stations - ([baaca24](https://github.com/nivalis-studio/e57-to-las/commit/baaca2495aff83a1c3ae3910acff23d453094245))
- Replace &String with &Path in convert_pointcloud APIs - ([e35ef62](https://github.com/nivalis-studio/e57-to-las/commit/e35ef6294fa8181f8b40ab7875157abec57db5e4))

### 📚 Documentation

- Document streaming, merged point order, LAS color limits and precision - ([6e7b376](https://github.com/nivalis-studio/e57-to-las/commit/6e7b376daec7f470a0550eb381d6e3ab3de45ac2))
- Make README usage match the real CLI and API (#24) - ([d7de252](https://github.com/nivalis-studio/e57-to-las/commit/d7de252ec090d502df3438d1722c51d86120c5df))
- Fix documentation examples in convert_pointcloud - ([a2a1a33](https://github.com/nivalis-studio/e57-to-las/commit/a2a1a3334ad202fe7f67b4321c139360f3e92ef6))

### ⚡ Performance

- Decode clouds in parallel in merged mode (#30) - ([777cb7e](https://github.com/nivalis-studio/e57-to-las/commit/777cb7e1a2becb29eed15808070854e87c616ec9))
- Convert in a single pass, two passes only for extents over 2147 km (#29) - ([5551aed](https://github.com/nivalis-studio/e57-to-las/commit/5551aed5409140de9f7e388ed66673a39101ceb0))
- Stream points to the LAS writer instead of buffering whole clouds (#28) - ([aec0aba](https://github.com/nivalis-studio/e57-to-las/commit/aec0abac7913e098c8a0ce2cece62017e242aeee))
- Optimize scale finding algorithm from O(n) to O(1) - ([d95b1c3](https://github.com/nivalis-studio/e57-to-las/commit/d95b1c3f4f144966d30aa5e3693457936b6382fe))
- Replace Mutex<bool> with AtomicBool for has_color tracking - ([ec04939](https://github.com/nivalis-studio/e57-to-las/commit/ec04939c04ffc8b78a3d80c1680ff3d7b853d06e))

### 🧪 Testing

- Read back LAS output in merged and stations modes (#25) - ([014a880](https://github.com/nivalis-studio/e57-to-las/commit/014a880b15fd260ec1fffd05cef1abbfbae93ee0))
- Stop test outputs from dirtying the repo working tree (#17) - ([d8709d8](https://github.com/nivalis-studio/e57-to-las/commit/d8709d8587b96ef6963cee95df7b7cb45b3c55ec))
- Fail bunny fixture checks with git lfs pull guidance - ([6a3acff](https://github.com/nivalis-studio/e57-to-las/commit/6a3acff85c11d3ee8e7c2f2063dd70708051bd94))

### ⚙️ Miscellaneous Tasks

- Lint the workflows with actionlint and zizmor - ([5408554](https://github.com/nivalis-studio/e57-to-las/commit/54085548ee4349a2e2210d3b09611c57281266ef))
- Ban calls that panic or take over the global rayon pool - ([e2168d0](https://github.com/nivalis-studio/e57-to-las/commit/e2168d0c659dd4d016ec55ef1b0a7df54f1a0435))
- Add a mise task that compares the output with another commit - ([3b1d71d](https://github.com/nivalis-studio/e57-to-las/commit/3b1d71d4a9f78d2a21f65cfd981aaa3745bee741))
- Pin every action by commit SHA - ([3950e6f](https://github.com/nivalis-studio/e57-to-las/commit/3950e6f23e527be2637ce6e8b2be1c6dde17fd7d))
- Add mise tasks for the checks and run them in CI - ([23a587c](https://github.com/nivalis-studio/e57-to-las/commit/23a587c734fcec33d25d52c9c2b16ae2cb1d9704))
- Bump las to 0.11 and e57 to 0.11.13 (#27) - ([cf8563e](https://github.com/nivalis-studio/e57-to-las/commit/cf8563e55196c13ef23c8525a17102a1d0ac87f8))
- Gate on fmt and clippy, cache builds, fetch only the used LFS fixture (#23) - ([1e9f0ac](https://github.com/nivalis-studio/e57-to-las/commit/1e9f0acefeb147fd90f53b0f8be9f5dc699ad3f9))
- Small cleanups — stale extern crate, needless clone, misnamed helper, doc drift (#20) - ([30766a0](https://github.com/nivalis-studio/e57-to-las/commit/30766a08f6e3a80148d0c48d61dcec19ef179096))
- Bump direct Rust deps to latest compatible releases - ([3016573](https://github.com/nivalis-studio/e57-to-las/commit/30165733929b8d0e7439af6ddc0c843ab78c8539))
- Remove bench - ([05b9916](https://github.com/nivalis-studio/e57-to-las/commit/05b99163e3dca8ae6682ee54dd867fc61c289ae4))
- Format - ([d5f5888](https://github.com/nivalis-studio/e57-to-las/commit/d5f5888d69d8ed746122b912ca376cd42a55b0fa))
- Bump deps (#6) - ([af7284d](https://github.com/nivalis-studio/e57-to-las/commit/af7284d7dd5c00630e4ae9a934d02a7956ec7e71))
- Edition 2024 - ([7b578ff](https://github.com/nivalis-studio/e57-to-las/commit/7b578ff86e7ba95cc47aac1b002da38900777124))

## [0.8.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.7.0..v0.8.0) - 2025-05-06

### 🐛 Bug Fixes

- Rayon thread pool initialization - ([98f868a](https://github.com/nivalis-studio/e57-to-las/commit/98f868a4d16577dadc2872d6ea8f68ff6a55b0a8))

### ⚙️ Miscellaneous Tasks

- Bump version - ([433855a](https://github.com/nivalis-studio/e57-to-las/commit/433855ad94d25e27601f07d46fe09b16cce4116d))
- Bump deps - ([7f88bcd](https://github.com/nivalis-studio/e57-to-las/commit/7f88bcd1571f37e5c58e7c940c19368331380d4e))
- Optimize release profile build options - ([581c2ab](https://github.com/nivalis-studio/e57-to-las/commit/581c2ab42d6e6cb9fa623301c4b6abe9b17a8810))

## [0.7.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.6.1..v0.7.0) - 2024-09-02

### ⛰️  Features

- Add custom las Version struct - ([196a581](https://github.com/nivalis-studio/e57-to-las/commit/196a581b2331d71c347012c6be6712eca6ae7cdb))
- Add support for LAS version 1.0 to 1.4 - ([e0eff4e](https://github.com/nivalis-studio/e57-to-las/commit/e0eff4ea51e6a000adcb2cecbe9c06bdc8524b0b))

### 🐛 Bug Fixes

- Support version in cli args parsing - ([4dcdfe5](https://github.com/nivalis-studio/e57-to-las/commit/4dcdfe51f47dc9f97e3f88ab5f23f3c4a8dd8172))
- Prevent unnecessary creation of new global ThreadPoolBuilder - ([025f723](https://github.com/nivalis-studio/e57-to-las/commit/025f7232ca4fb8d8b52fbf21645d3da8971bad01))

### 🚜 Refactor

- Remove unused import - ([ca9233e](https://github.com/nivalis-studio/e57-to-las/commit/ca9233e263028e9fa00fd73be9aedc28ddeea872))

### ⚙️ Miscellaneous Tasks

- Bump version - ([ceef961](https://github.com/nivalis-studio/e57-to-las/commit/ceef9617ff4efc075a4c9cdf5724fb19643b6a4f))
- Update clippy rules - ([af3ee97](https://github.com/nivalis-studio/e57-to-las/commit/af3ee97bf71baf43b02838b0364df92703e9f13e))
- Update README - ([5400678](https://github.com/nivalis-studio/e57-to-las/commit/5400678560b7dbf605c8b5d53934c8caf2eb40fe))
- Rename LasVersion struct and fix doc - ([0c2f05c](https://github.com/nivalis-studio/e57-to-las/commit/0c2f05cac7b01eaf06cbd1f4a14048f0cefd2846))
- Use lfs in ci - ([e16bb12](https://github.com/nivalis-studio/e57-to-las/commit/e16bb1247e4edf42e0b72d2b5bdf57e1fd1c27a3))
- Update README - ([dee1b21](https://github.com/nivalis-studio/e57-to-las/commit/dee1b212247e9cfec2a0441f6a18ced43aec7ac6))

## [0.6.1](https://github.com/nivalis-studio/e57-to-las/compare/v0.6.0..v0.6.1) - 2024-08-28

### ⛰️  Features

- Update crate e57 - ([0915fab](https://github.com/nivalis-studio/e57-to-las/commit/0915fabe831b3d99e698408f96e2bd4700637d33))

### ⚙️ Miscellaneous Tasks

- Update changelog - ([1fd1570](https://github.com/nivalis-studio/e57-to-las/commit/1fd1570b71419402c69643e23dd20e2300999e3c))

## [0.6.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.5.0..v0.6.0) - 2024-08-26

### 🐛 Bug Fixes

- Add support for no-color las writer - ([9f55016](https://github.com/nivalis-studio/e57-to-las/commit/9f5501644b47668f73a6ad9c11e6c882a08982cd))

### ⚙️ Miscellaneous Tasks

- Bump version - ([f358569](https://github.com/nivalis-studio/e57-to-las/commit/f3585694d7b0e4ef314971605b5f4c4cf4495234))
- Add bunny example data - ([9e16a6c](https://github.com/nivalis-studio/e57-to-las/commit/9e16a6cfc0fc5c2faa2eeb797bf64e66443faaf9))
- Exclude examples files from crate - ([ae723cd](https://github.com/nivalis-studio/e57-to-las/commit/ae723cd55b1af24c2e8268c096f287c5422463dd))
- Update changelog - ([2eca699](https://github.com/nivalis-studio/e57-to-las/commit/2eca699263b2ee99d13063833da310d78f71529e))

## [0.5.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.7..v0.5.0) - 2024-08-26

### ⛰️  Features

- Bump e57 - ([aaf9f00](https://github.com/nivalis-studio/e57-to-las/commit/aaf9f00c4a88527a9dc30d090495997c173ee569))
- Bump las to v0.9.1 - ([7280ecd](https://github.com/nivalis-studio/e57-to-las/commit/7280ecdee473c2eb43fc0bec1e7e0c9988e0f90d))

### ⚙️ Miscellaneous Tasks

- Bump version - ([0003b6f](https://github.com/nivalis-studio/e57-to-las/commit/0003b6f69ba668c9f6dd7b52ba70978f26d67577))
- Add example data - ([524e5eb](https://github.com/nivalis-studio/e57-to-las/commit/524e5ebe4e9f32ad887d5ec8429d27b72c5374b9))
- Bump cliff config - ([e8d7975](https://github.com/nivalis-studio/e57-to-las/commit/e8d79756830260d43c8eb033878e4fab538e56b7))
- Bump changelog - ([3288b26](https://github.com/nivalis-studio/e57-to-las/commit/3288b2629a05f92c2208fc05c1608e7f7a14ccaf))

## [0.4.7](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.6..v0.4.7) - 2024-06-13

### ⛰️  Features

- Bump dependencies - ([906f187](https://github.com/nivalis-studio/e57-to-las/commit/906f187eb9d8d05f589c97d67463069db60937a4))

### ⚙️ Miscellaneous Tasks

- Update README - ([5430f44](https://github.com/nivalis-studio/e57-to-las/commit/5430f44df4d5d7d58cf2957e6be44024d5e25d4f))

## [0.4.6](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.5..v0.4.6) - 2024-04-17

### ⛰️  Features

- Bump dependencies - ([c7c13b7](https://github.com/nivalis-studio/e57-to-las/commit/c7c13b71b90995c9b23196eea44472d383b459cd))

### ⚙️ Miscellaneous Tasks

- Update CHANGELOG.md - ([f2874b3](https://github.com/nivalis-studio/e57-to-las/commit/f2874b3cf795d83d7b95eb792c7850912bf46422))
- Bump version number - ([1ecb546](https://github.com/nivalis-studio/e57-to-las/commit/1ecb5461e3bd74e13c73b2c3c472521dd45fa9d5))

### Deps

- Bump e57 crate version - ([9a9843d](https://github.com/nivalis-studio/e57-to-las/commit/9a9843d8774c9b6cdd0b479d01919e4c45b91f42))

## [0.4.5](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.4..v0.4.5) - 2023-10-27

### ⚙️ Miscellaneous Tasks

- Remove stations feature from release workflow - ([6217b09](https://github.com/nivalis-studio/e57-to-las/commit/6217b09e54e8e4242e4a7e692dc5a0cb99f1e6f0))

### Deps

- Bump e57rs - ([24463d3](https://github.com/nivalis-studio/e57-to-las/commit/24463d3f6a81c7e15f4087ad6a2908ae2b2c499c))

## [0.4.4](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.3..v0.4.4) - 2023-09-29

### ⚙️ Miscellaneous Tasks

- Fix i32 to f64 conversion - ([85f1654](https://github.com/nivalis-studio/e57-to-las/commit/85f1654a015ff78c520654bde18bb51ffbdaa34e))
- Update CHANGELOG - ([0e5ea75](https://github.com/nivalis-studio/e57-to-las/commit/0e5ea7585955db7734a333bfcd42271b8308f863))

## [0.4.3](https://github.com/nivalis-studio/e57-to-las/compare/v0.5.2..v0.4.3) - 2023-09-27

### ⛰️  Features

- Convert e57 into one las if stations options is false - ([c142bec](https://github.com/nivalis-studio/e57-to-las/commit/c142becbe0ab2c471cc8b995941396e471bb7044))
- Move stations options from feature to cli arg - ([15d320b](https://github.com/nivalis-studio/e57-to-las/commit/15d320be2b8dc0bfa73d1a7aae125ef5e28b8c26))

### ⚙️ Miscellaneous Tasks

- Fix doc - ([b8ec924](https://github.com/nivalis-studio/e57-to-las/commit/b8ec9241e190a10ba0bd69f1c4e2dfc4f5c678d0))
- Find greatest cartesian point in all pointclouds - ([1ed4f14](https://github.com/nivalis-studio/e57-to-las/commit/1ed4f146abd4e4d59ba15bd07f354b50e4791905))
- Determine the smallest possible scale for las writer - ([10501f3](https://github.com/nivalis-studio/e57-to-las/commit/10501f3ad2434f9105dc47765fc1d411ee79c7fe))
- Wording and typo - ([52ce635](https://github.com/nivalis-studio/e57-to-las/commit/52ce63594402b013ec8f63782196f198766f1154))
- Refactor - ([bc925e4](https://github.com/nivalis-studio/e57-to-las/commit/bc925e4033014d57f4fe0b8e563ee0d856cb1ecf))
- Gitignore temp folder - ([846b895](https://github.com/nivalis-studio/e57-to-las/commit/846b89539697f4bcbd208c411ef7d6195e6695e4))
- Bump version - ([28a5eee](https://github.com/nivalis-studio/e57-to-las/commit/28a5eeeac6e46b8889fe07e83686b528a8cf9314))

### Deps

- Bumps deps - ([c94a66e](https://github.com/nivalis-studio/e57-to-las/commit/c94a66e1e9f3b030ba7704042d06eaf7c8b938a8))

## [0.5.2](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.1..v0.5.2) - 2023-09-13

### ⚙️ Miscellaneous Tasks

- *(github)* Add features on realease gh action - ([1c70641](https://github.com/nivalis-studio/e57-to-las/commit/1c70641a15323d322612dca9ed2c86bad0df9afa))

## [0.4.1](https://github.com/nivalis-studio/e57-to-las/compare/v0.4.0..v0.4.1) - 2023-09-05

### ⛰️  Features

- Bump e57 crate version - ([c5c7ef3](https://github.com/nivalis-studio/e57-to-las/commit/c5c7ef3737437d971af6e5101f7633a6b23ff4e0))

## [0.4.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.3.1..v0.4.0) - 2023-08-25

### ⛰️  Features

- Stations as feature - ([aa620c9](https://github.com/nivalis-studio/e57-to-las/commit/aa620c9fd689491549e72903b6cae3bb5a53c58e))

### ⚙️ Miscellaneous Tasks

- *(release)* Bump to v0.4.0 - ([87569ed](https://github.com/nivalis-studio/e57-to-las/commit/87569ed67d8a81b60299355d2a52d576fc2de4c0))
- Go back to hashmap of stations - ([d0128ae](https://github.com/nivalis-studio/e57-to-las/commit/d0128ae421d66f7ad24fa86ac6401f93abea374e))
- Cleanup - ([f77be3f](https://github.com/nivalis-studio/e57-to-las/commit/f77be3fcd8402adbee0adbcca21ba0cc6dfa7200))
- Move to vec stations and refactor - ([53ad789](https://github.com/nivalis-studio/e57-to-las/commit/53ad78937a722898effe5451588905eef11436bd))

## [0.3.1](https://github.com/nivalis-studio/e57-to-las/compare/v0.3.0..v0.3.1) - 2023-08-23

### ⛰️  Features

- Improve station points calculation - ([aa58476](https://github.com/nivalis-studio/e57-to-las/commit/aa58476380ce8e82734dc7bc81ec7c5e4e8adc7b))

### 📚 Documentation

- Add docs.rs to README - ([9c0fd01](https://github.com/nivalis-studio/e57-to-las/commit/9c0fd0115f31d427d97dd577cc6fc83daba526dc))
- Update README - ([95a892f](https://github.com/nivalis-studio/e57-to-las/commit/95a892ff17ba4619a9a9b835d7d44a094f779e8a))
- Update changelog for v0.3 - ([82347af](https://github.com/nivalis-studio/e57-to-las/commit/82347af9ceac59748f30600411cc583bc87f37a5))

### ⚙️ Miscellaneous Tasks

- *(ci)* Fix bin tag - ([9d15647](https://github.com/nivalis-studio/e57-to-las/commit/9d15647f7f0674f01c10b88c3ee05f7742f1d4ea))
- *(release)* Bump version - ([a985067](https://github.com/nivalis-studio/e57-to-las/commit/a98506787cec503c1a35cbfb4bc607693060fabd))

## [0.3.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.2.0..v0.3.0) - 2023-08-22

### ⛰️  Features

- Extract `get_las_writer` fn - ([2bfe276](https://github.com/nivalis-studio/e57-to-las/commit/2bfe2764c005327a0b58bf846f1943605607fe89))
- Extract `create_station_file` function - ([24378fe](https://github.com/nivalis-studio/e57-to-las/commit/24378fe805a594b4eff0e606c761af67478c51d3))
- Add convert file fn - ([ccf390e](https://github.com/nivalis-studio/e57-to-las/commit/ccf390ef1b717d37135f05e1122f0f77ccf096e6))
- Create lib - ([2da027f](https://github.com/nivalis-studio/e57-to-las/commit/2da027fc977cbc26ac81d73e2f5fea8852096470))
- Improve color and intensity calculations - ([aa6f164](https://github.com/nivalis-studio/e57-to-las/commit/aa6f164739aeece57d4d2a5371786d16b65a5fff))

### 🚜 Refactor

- Clean up lib exports - ([a88686a](https://github.com/nivalis-studio/e57-to-las/commit/a88686acf0589d8cae14f46b6ff4044a835b76c5))
- Replace matches with error propagation - ([711fd2d](https://github.com/nivalis-studio/e57-to-las/commit/711fd2dd7314178b17d64a2e465e2b97e9891469))
- Adopt a more modular approach - ([108ee47](https://github.com/nivalis-studio/e57-to-las/commit/108ee47d4cd95a477d051cbcec56e49d70463b8b))

### 📚 Documentation

- Add rustdoc for the exported functions - ([227ff45](https://github.com/nivalis-studio/e57-to-las/commit/227ff45f8bb6c17ec2a03638414d641fd20e2092))
- Update CHANGELOG - ([32e979e](https://github.com/nivalis-studio/e57-to-las/commit/32e979e265f16f5915cadf0e171bcb42229a19ba))
- Add badges to README - ([242950b](https://github.com/nivalis-studio/e57-to-las/commit/242950bf6216853a00953a4d5913c76ac848ed2a))

### ⚙️ Miscellaneous Tasks

- *(release)* V0.2.1 - ([3df9268](https://github.com/nivalis-studio/e57-to-las/commit/3df9268e0e59a81ddc815c40176ff0925f80bc50))
- Refactor point conversion in separate mod - ([d400f96](https://github.com/nivalis-studio/e57-to-las/commit/d400f96d6366bb90be7d6db17df1d8a3c0bd611e))
- Remove potentially unused functions - ([950c663](https://github.com/nivalis-studio/e57-to-las/commit/950c6631e56764c9f3cfd4333051e80b085cff7a))
- Update point conversion to e57 version and example - ([a8b6a29](https://github.com/nivalis-studio/e57-to-las/commit/a8b6a2951db114fe81eec1ea1d8ad9aa426c2311))
- Remove deprecated pointcloud reader method - ([364aa6b](https://github.com/nivalis-studio/e57-to-las/commit/364aa6be98322196d33ddf31f94729faf17c8a70))
- Update sum_coordinates to check the validity of current coordinates - ([465c958](https://github.com/nivalis-studio/e57-to-las/commit/465c95844b9bb87d48505db40ebe1df5515a5db5))
- Replace eventual invalid guid by random uuid - ([1b6f8f4](https://github.com/nivalis-studio/e57-to-las/commit/1b6f8f428a97da07976e668647e5c4dcf8ac89b0))
- Refactor stations from vec to hashmap - ([101ec94](https://github.com/nivalis-studio/e57-to-las/commit/101ec943438ef3c7b157d32055253c310e8ddb30))
- Move thread pool builder in convert_file mod - ([c1cb0e4](https://github.com/nivalis-studio/e57-to-las/commit/c1cb0e4c2116268e569bafa59a3bcbc87279c5d5))
- Update README - ([55f8200](https://github.com/nivalis-studio/e57-to-las/commit/55f82007a1449befe903d189658e9b27df6880c6))
- Cleanup unusued crates deps - ([9a242f3](https://github.com/nivalis-studio/e57-to-las/commit/9a242f33146f5e4f78438357d00d60f750a2b002))
- Rename get_sum_coordinates - ([8fa134a](https://github.com/nivalis-studio/e57-to-las/commit/8fa134a35b4784765c1efbb42c95243a1269459a))
- Update repo and bin name - ([321a55a](https://github.com/nivalis-studio/e57-to-las/commit/321a55a12543af35a930c7696fc6f03353aa55d4))
- Bump e57 crate to v0.7.0 - ([cb7f9e9](https://github.com/nivalis-studio/e57-to-las/commit/cb7f9e98e51ad8794277c2b0785cc7a2d264a782))

### Deps

- Bump e57 to 0.8.0 - ([c17f576](https://github.com/nivalis-studio/e57-to-las/commit/c17f57685b78d16da964a37ca993e62f9d585eb1))
- Add v4 feature to uuid crate - ([8d6afc9](https://github.com/nivalis-studio/e57-to-las/commit/8d6afc9aa42c8291f475d1b68a6f0de74509d9cc))

## [0.2.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.1.1..v0.2.0) - 2023-08-21

### ⛰️  Features

- Add README.md - ([075c527](https://github.com/nivalis-studio/e57-to-las/commit/075c527b9490e4d3ddd80431b2c93ec487cfa597))
- Add xml header read - ([05a723e](https://github.com/nivalis-studio/e57-to-las/commit/05a723ee626afb9a2c0136a0f2f53198a8850991))
- Add replace for uuid - ([c62a56b](https://github.com/nivalis-studio/e57-to-las/commit/c62a56bbaf581fdbda36c3b8fd9f183562f9bc50))

### 🚜 Refactor

- Improve error logging - ([238ffbf](https://github.com/nivalis-studio/e57-to-las/commit/238ffbfbdfd59d194c87ac41bae4c882686f3572))

### 📚 Documentation

- Add git cliff to generate changelog - ([8d6e59e](https://github.com/nivalis-studio/e57-to-las/commit/8d6e59ef9f8830f0bdf2cf8376816aaa9b2a3227))

### ⚙️ Miscellaneous Tasks

- Add a way to specifiy the number of threads wanted to avoid full cpu usage - ([81ae675](https://github.com/nivalis-studio/e57-to-las/commit/81ae6751dc4423096a787abc391375dce7aac1ee))
- Cleanup xml header testing - ([1e3a8a4](https://github.com/nivalis-studio/e57-to-las/commit/1e3a8a4f2275bb98f1214665d7aeaff4f6f70066))
- Remove uncessary point rotation and translation - ([20dbf80](https://github.com/nivalis-studio/e57-to-las/commit/20dbf800593db827fbb7e02d5bcde75b21d96d96))

## [0.1.1](https://github.com/nivalis-studio/e57-to-las/compare/v0.1.0..v0.1.1) - 2023-08-16

### ⚙️ Miscellaneous Tasks

- Add metadata - ([0160da8](https://github.com/nivalis-studio/e57-to-las/commit/0160da8987e29325d0f99d902e56cad56c726f75))

## [0.1.0](https://github.com/nivalis-studio/e57-to-las/compare/v0.0.6..v0.1.0) - 2023-08-16

### 🚜 Refactor

- Remove unused mutex and pointcloud center slow processing - ([3e1bb64](https://github.com/nivalis-studio/e57-to-las/commit/3e1bb64210094bf019c84e2b4ae5fa41ed8a8951))

### ⚙️ Miscellaneous Tasks

- Add LICENSE - ([a55fa40](https://github.com/nivalis-studio/e57-to-las/commit/a55fa4084d01704fb67c70d24244739d59c5e7a6))
- Update output hierarchy to be uuid/las/*.las - ([a9675c1](https://github.com/nivalis-studio/e57-to-las/commit/a9675c184407813777eb869fe34d98e2dc11e1b9))
- Calculate pointclouds centers and write in json - ([245340b](https://github.com/nivalis-studio/e57-to-las/commit/245340b9539776150262f08a6816335ba84b71a7))

## [0.0.6](https://github.com/nivalis-studio/e57-to-las/compare/v0.0.5..v0.0.6) - 2023-08-16

### ⛰️  Features

- ParallelIterator to process each point cloud - ([7eda28f](https://github.com/nivalis-studio/e57-to-las/commit/7eda28f0bd0077230a15346a8689c067eac81d4b))

### ⚙️ Miscellaneous Tasks

- Skip invalid point and refactor - ([f1a1ad1](https://github.com/nivalis-studio/e57-to-las/commit/f1a1ad1f5de45cfb4113eb29e4f1125b48e51e97))
- Bump to e57 0.6.0 - ([8cff01a](https://github.com/nivalis-studio/e57-to-las/commit/8cff01a3c25a1850a4bdfe4aee0953b51a01f3dd))
- Small refactor - ([1d14a99](https://github.com/nivalis-studio/e57-to-las/commit/1d14a99eb0b085ea36646ec038710b2b0e784a64))
- Inside pointcloud multi-threading - ([48e046a](https://github.com/nivalis-studio/e57-to-las/commit/48e046aac81c2b240b484965ea8a45a2dbf094ce))

## [0.0.5](https://github.com/nivalis-studio/e57-to-las/compare/v0.0.4..v0.0.5) - 2023-08-11

### ⚙️ Miscellaneous Tasks

- Remove duplicate gh workflows - ([dd1a88f](https://github.com/nivalis-studio/e57-to-las/commit/dd1a88f6d07022ac9d4ecb6c0632ec5ba49a457f))

## [0.0.4](https://github.com/nivalis-studio/e57-to-las/compare/v0.0.3..v0.0.4) - 2023-08-11

### 🐛 Bug Fixes

- Add default rgb to point without color - ([a154509](https://github.com/nivalis-studio/e57-to-las/commit/a15450956e34e277f492c3eb23d0fa6f55160bc3))

### 🚜 Refactor

- Make progress bar optional (-P or --progress) - ([90d2765](https://github.com/nivalis-studio/e57-to-las/commit/90d27658d6f64a24e5970cb95b41e34463020c7b))
- Create output sub dir to store generated las files - ([5b1e47c](https://github.com/nivalis-studio/e57-to-las/commit/5b1e47c8ed78c7362b8eb8b870a8df9db4f43c4c))
- Cleanup and renaming - ([7534c0e](https://github.com/nivalis-studio/e57-to-las/commit/7534c0e5dec64bf25e229bea815cc1eba3f67654))

### ⚙️ Miscellaneous Tasks

- Add github action to build and release on tag push - ([f02a118](https://github.com/nivalis-studio/e57-to-las/commit/f02a1186694e2cbc32c6c13147611473321438ea))
- Remove dbg! - ([e430ba9](https://github.com/nivalis-studio/e57-to-las/commit/e430ba985f7e084e7c05193eadf83e754ebf18f8))
- Add output cli arg and use it in las path constructor fn - ([a6ec55c](https://github.com/nivalis-studio/e57-to-las/commit/a6ec55ced5c46d464044a4b641730e39dca5fc91))
- Add progress bar to each pointcloud convertion - ([ce01eb0](https://github.com/nivalis-studio/e57-to-las/commit/ce01eb0340f4d5a8ac78b0ab3c4536deb67ceb96))
- Gitignore las files - ([ccbe34e](https://github.com/nivalis-studio/e57-to-las/commit/ccbe34e469a557c34526cc9c668da8d7a49d0f0e))
- Update las writer header to include colors - ([7dd0655](https://github.com/nivalis-studio/e57-to-las/commit/7dd06554674c4321deff4dcb9ad3ccc323b53187))
- Fix f32 to u16 rgb conversion - ([f0010e4](https://github.com/nivalis-studio/e57-to-las/commit/f0010e484391fdf2b3605d8d7599f28263a62500))

## [0.0.3](https://github.com/nivalis-studio/e57-to-las/compare/v0.0.2..v0.0.3) - 2023-08-09

## [0.0.2](https://github.com/nivalis-studio/e57-to-las/compare/v0.0.1..v0.0.2) - 2023-08-09

### ⛰️  Features

- Update binary upload - ([5262560](https://github.com/nivalis-studio/e57-to-las/commit/5262560dc3178efc86c6edde9940d7c297396ecc))

## [0.0.1] - 2023-08-09

### ⛰️  Features

- Add default transform - ([523feb5](https://github.com/nivalis-studio/e57-to-las/commit/523feb52353a26d161e429673aa3ab3a1de9a387))
- Basic cli to convert e57 to las - ([3cc2ba4](https://github.com/nivalis-studio/e57-to-las/commit/3cc2ba4699c7f5e85f44e544587ea010acd46af4))

### 🚜 Refactor

- Refactor - ([3324ef7](https://github.com/nivalis-studio/e57-to-las/commit/3324ef703855a656735361b3ac18430f8b31e1c2))
- Prefer early return - ([203d76b](https://github.com/nivalis-studio/e57-to-las/commit/203d76b03cd114a952acb92344916752ed2fe088))

### ⚙️ Miscellaneous Tasks

- Add basic gh action - ([ee49c75](https://github.com/nivalis-studio/e57-to-las/commit/ee49c75edae7307b5dfe0a019a367fcf84b0fe79))
- Cleanup - ([4f68c61](https://github.com/nivalis-studio/e57-to-las/commit/4f68c61927c9cfa9d94987e85bf4d907a9b5db86))
- Cleanup - ([26bd3dc](https://github.com/nivalis-studio/e57-to-las/commit/26bd3dccecff2649a6582b3c077da08058233ecd))
- Add gitignore - ([9f65cd5](https://github.com/nivalis-studio/e57-to-las/commit/9f65cd53345c9f9a4a01f7fd447139488137e1bd))
