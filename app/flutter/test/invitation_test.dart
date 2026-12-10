import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import '../lib/bridge.dart';
import '../lib/invitation_failure.dart';

void main() {
  testWidgets('native invitation failure and local expiry hint', (
    tester,
  ) async {
    const neutral =
        'Invitation not found. It may have expired. Ask the person who shared it to send you a new one.';
    const hint =
        "If your phone's date and time are wrong, correct them and try again.";
    for (final (kind, outcome, flags, visible, clockHint) in [
      (6, 11, 0, true, false),
      (6, 11, 1, true, false),
      (6, 11, 4, true, true),
      (6, 10, 0, false, false),
      (1, 11, 4, false, false),
    ]) {
      final bytes = Uint8List(64);
      final data = ByteData.sublistView(bytes);
      data.setUint16(0, 2, Endian.little);
      data.setUint16(2, kind, Endian.little);
      data.setUint32(4, outcome, Endian.little);
      data.setUint32(60, flags, Endian.little);
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: InvitationFailure(event: NativeEvent.decode(bytes)),
          ),
        ),
      );
      expect(find.text(neutral), visible ? findsOneWidget : findsNothing);
      expect(find.text(hint), clockHint ? findsOneWidget : findsNothing);
    }
  });
}
