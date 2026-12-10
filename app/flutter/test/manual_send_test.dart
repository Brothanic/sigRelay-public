import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/main.dart';
import 'package:sigrelay_memory/network_session.dart';
import 'package:sigrelay_memory/session.dart';

class ManualBridge implements Bridge {
  NativeReply reply = const NativeReply(0, NativeEvent(2, 2, '', 9));
  Completer<NativeReply>? pending;
  bool throws = false;
  final operations = <String>[];
  @override
  Future<NativeReply> call(String operation, [String text = '']) async {
    operations.add(operation);
    if (operation == 'send') {
      if (throws) throw StateError('synthetic failure');
      return pending == null ? reply : pending!.future;
    }
    if (operation == 'history') return const NativeReply(0);
    return const NativeReply(0, NativeEvent(5, 0, '', 8));
  }
}

void main() {
  test(
    'counts each admitted manual completion once across Close/Open',
    () async {
      final b = ManualBridge();
      final s = NetworkSession(b);
      expect(s.manualSendStatus, contains('Sent: 0'));
      await s.run('send', 'synthetic');
      expect(s.admittedManualSends, 1);
      await s.run('fetch');
      await s.run('close');
      await s.run('open');
      expect(s.admittedManualSends, 1);
      await s.run('send', 'synthetic');
      expect(s.admittedManualSends, 2);
      s.dispose();
      final restarted = NetworkSession(ManualBridge());
      expect(restarted.admittedManualSends, 0);
      restarted.dispose();
    },
  );

  test(
    'admission completing during Close still counts without stale UI state',
    () async {
      final b = ManualBridge()..pending = Completer<NativeReply>();
      final s = NetworkSession(b);
      final sending = s.run('send', 'synthetic');
      await s.suspend();
      b.pending!.complete(const NativeReply(0, NativeEvent(2, 2, '', 9)));
      await sending;
      expect(s.admittedManualSends, 1);
      expect(s.connection, 'Closed');
      s.dispose();
    },
  );

  test(
    'unknown, rejected, unavailable and thrown sends never increment',
    () async {
      final b = ManualBridge();
      final s = NetworkSession(b);
      for (final outcome in [1, 3, 4, 5]) {
        b.reply = NativeReply(0, NativeEvent(2, outcome, '', 8));
        await s.run('send', 'synthetic');
        expect(
          s.manualSendStatus,
          contains(outcome == 5 ? 'still pending' : 'Send admission unknown'),
        );
        expect(s.admittedManualSends, 0);
      }
      for (final reply in [
        const NativeReply(9),
        const NativeReply(0),
        const NativeReply(0, NativeEvent(3, 2, 'synthetic', 8)),
      ]) {
        b.reply = reply;
        await s.run('send', 'synthetic');
        expect(s.admittedManualSends, 0);
        expect(s.manualSendStatus, contains('unknown or unavailable'));
      }
      b.throws = true;
      await s.run('send', 'synthetic');
      expect(s.admittedManualSends, 0);
      s.dispose();
    },
  );

  testWidgets('busy taps are visible and never enqueue another send', (
    tester,
  ) async {
    final b = ManualBridge()..pending = Completer<NativeReply>();
    final s = NetworkSession(b);
    await tester.pumpWidget(MemoryApp(session: s));
    await tester.tap(find.text('Send synthetic text'));
    await tester.pump();
    expect(find.textContaining('Sending; awaiting admission.'), findsOneWidget);
    await tester.tap(find.text('Send synthetic text'));
    await tester.pump();
    expect(
      find.textContaining('Already sending; nothing more queued'),
      findsOneWidget,
    );
    expect(b.operations.where((op) => op == 'send').length, 1);
    expect(s.admittedManualSends, 0);
    b.pending!.complete(const NativeReply(0, NativeEvent(2, 2, '', 9)));
    await tester.pump();
    expect(find.textContaining('Sent: 1'), findsOneWidget);
    await tester.pump(const Duration(seconds: 1));
    expect(b.operations.where((op) => op == 'send').length, 1);
    expect(tester.takeException(), isNull);
  });

  testWidgets('default entry point retains disabled buttons and no counter', (
    tester,
  ) async {
    final b = ManualBridge()..pending = Completer<NativeReply>();
    await tester.pumpWidget(MemoryApp(session: Session(b)));
    await tester.tap(find.text('Send synthetic text'));
    await tester.pump();
    expect(
      tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
      isNull,
    );
    expect(find.textContaining('Sent:'), findsNothing);
    expect(find.textContaining('Busy, try again'), findsNothing);
    b.pending!.complete(const NativeReply(0));
    await tester.pump();
  });
}
