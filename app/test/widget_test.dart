import "package:flutter_test/flutter_test.dart";
import "package:shared_preferences/shared_preferences.dart";

import "package:avaflow/main.dart";

void main() {
  testWidgets("app boots and shows the dictate view", (tester) async {
    SharedPreferences.setMockInitialValues({});
    await tester.pumpWidget(const AvaFlowApp());
    await tester.pump(const Duration(seconds: 2));
    await tester.pump(const Duration(seconds: 1));

    expect(find.text("Dictate"), findsWidgets);
  });
}
