//! Native (mobile/desktop) models directory via path_provider.

import "dart:io";

import "package:path_provider/path_provider.dart";

Future<String?> modelsDirPath() async {
  final support = await getApplicationSupportDirectory();
  final d = Directory("${support.path}/models");
  await d.create(recursive: true);
  return d.path;
}
