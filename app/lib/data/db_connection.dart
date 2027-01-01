//! Platform-specific database connection, selected via conditional import.

import "package:drift/drift.dart";

import "db_connection_io.dart"
    if (dart.library.js_interop) "db_connection_web.dart"
    as impl;

DatabaseConnection openConnection() => impl.openConnection();
