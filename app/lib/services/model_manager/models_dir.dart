//! Platform-abstracted models directory: real filesystem on mobile/desktop,
//! graceful "not available" on web (WASM engine + IndexedDB land in Phase 6).
//!
//! Standard Flutter conditional import: the stub is the default; on native
//! platforms `dart.library.io` is true so the io implementation is used.

import "models_dir_stub.dart"
    if (dart.library.io) "models_dir_io.dart" as impl;

/// Result of resolving the models directory.
/// [available] = false on web (native plugins don't exist there).
class ModelsDirResult {
  ModelsDirResult({required this.available, this.path});
  final bool available;
  final String? path;
}

Future<ModelsDirResult> resolveModelsDir() async {
  final path = await impl.modelsDirPath();
  return ModelsDirResult(available: path != null, path: path);
}
