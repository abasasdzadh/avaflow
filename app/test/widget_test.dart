import "package:flutter_test/flutter_test.dart";

import "package:avaflow/main.dart";

void main() {
  testWidgets("app boots and shows the brand + offline badge", (tester) async {
    await tester.pumpWidget(const AvaFlowApp());
    await tester.pumpAndSettle();

    expect(find.text("AvaFlow"), findsWidgets);
    expect(find.textContaining("Offline"), findsWidgets);
  });
}
