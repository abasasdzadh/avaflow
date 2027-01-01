//! Native (mobile/desktop) connection via sqlite3_flutter_libs.

import "dart:io";

import "package:drift/drift.dart";
import "package:drift/native.dart";
import "package:path/path.dart" as p;
import "package:path_provider/path_provider.dart";

DatabaseConnection openConnection() {
  return DatabaseConnection.delayed(
    Future(() async {
      final support = await getApplicationSupportDirectory();
      final dir = Directory(p.join(support.path, "data"));
      await dir.create(recursive: true);
      final file = File(p.join(dir.path, "avaflow.sqlite"));
      final executor = NativeDatabase.createInBackground(file);
      return DatabaseConnection(executor);
    }),
  );
}
