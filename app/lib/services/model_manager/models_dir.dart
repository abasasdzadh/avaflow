//! Platform-abstracted models directory: real filesystem on mobile/desktop,
//! graceful "not available" on web (WASM engine + IndexedDB land in Phase 6).

import "models_dir_io.dart"
    if (dart.library.js_interop) "models_dir_web.dart"
    as impl;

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
