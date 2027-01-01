import "package:flutter_test/flutter_test.dart";

import "package:avaflow/main.dart";

void main() {
  testWidgets("app boots and shows the brand", (tester) async {
    // SettingsScope holds a ChangeNotifier; avoid pumpAndSettle (the
    // placeholder spinner never settles before load completes).
    await tester.pump(const AvaFlowApp());
    await tester.pump(const Duration(seconds: 2));
    await tester.pump(const Duration(seconds: 1));

    expect(find.text("AvaFlow"), findsWidgets);
  });
}
