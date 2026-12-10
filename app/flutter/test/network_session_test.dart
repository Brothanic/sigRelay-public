import 'dart:async';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/session.dart';
import 'package:sigrelay_memory/network_session.dart';

class NetworkBridge implements Bridge {
  final operations = <String>[];
  bool authenticated = false;
  Completer<NativeReply>? fetch;
  bool failLogin = false;
  bool endlessMessages = false;
  @override
  Future<NativeReply> call(String op, [String text = '']) async {
    operations.add(op);
    if (op == 'open' || op == 'create' || op == 'close') {
      authenticated = false;
      return const NativeReply(0);
    }
    if (op == 'history' || op == 'pending') {
      return const NativeReply(0, NativeEvent(5, 0, '', 72));
    }
    if (op == 'login') {
      if (failLogin) return const NativeReply(9);
      authenticated = true;
    }
    if (op == 'reconnect' || op == 'cancel') authenticated = false;
    if (endlessMessages && (op == 'fetch' || op == 'next'))
      return const NativeReply(0, NativeEvent(3, 6, 'synthetic', 9, 1, 1));
    if (op == 'fetch' && fetch != null) return fetch!.future;
    return NativeReply(0, NativeEvent(5, 0, '', authenticated ? 73 : 72));
  }
}

void main() {
  testWidgets('receive cap labels polling paused and cancels timer', (
    tester,
  ) async {
    final b = NetworkBridge();
    final s = Session(b);
    await s.run('open');
    await s.run('login');
    b.endlessMessages = true;
    await s.run('fetch');
    expect(s.connection, 'Development network account / polling paused');
    final count = b.operations.length;
    await tester.pump(const Duration(seconds: 1));
    expect(b.operations.length, count);
    s.dispose();
  });
  testWidgets('inactive only pauses scheduling and resumed keeps the host', (
    tester,
  ) async {
    final b = NetworkBridge();
    final s = Session(b);
    await s.run('open');
    await s.run('login');
    s.pausePolling();
    final before = b.operations.length;
    await tester.pump(const Duration(seconds: 1));
    expect(b.operations.length, before);
    expect(b.operations.contains('close'), isFalse);
    s.resume();
    await tester.pump();
    await tester.pump(Session.pollInterval);
    expect(b.operations.sublist(b.operations.length - 2), ['fetch', 'history']);
    await s.suspend();
    expect(b.operations.last, 'close');
    s.dispose();
  });
  testWidgets(
    'Open never logs in; foreground 100ms polling is bounded by completion',
    (tester) async {
      final bridge = NetworkBridge();
      final s = NetworkSession(bridge);
      await s.run('open');
      expect(s.connection, 'Development network account / not authenticated');
      await tester.pump(const Duration(seconds: 1));
      expect(bridge.operations, ['open', 'history', 'status', 'pending']);
      await s.run('login');
      bridge.fetch = Completer<NativeReply>();
      await tester.pump(Session.pollInterval);
      expect(bridge.operations.last, 'fetch');
      await tester.pump(const Duration(seconds: 1));
      expect(bridge.operations.where((v) => v == 'fetch').length, 1);
      // A manual send waits for this receive and is dropped by suspension.
      await s.run('send', 'synthetic');
      expect(bridge.operations.contains('send'), isFalse);
      expect(
        s.manualSendStatus,
        contains('Sending after the current check...'),
      );
      expect(s.admittedManualSends, 0);
      await s.suspend();
      bridge.fetch!.complete(
        const NativeReply(0, NativeEvent(3, 6, 'stale', 9, 1, 1)),
      );
      await tester.pump();
      expect(s.messages, isEmpty);
      expect(s.connection, 'Closed');
      await tester.pump(const Duration(seconds: 1));
      expect(bridge.operations.last, 'close');
      s.resume();
      await tester.pump(const Duration(seconds: 1));
      expect(bridge.operations.last, 'close');
      s.dispose();
    },
  );
  testWidgets(
    'failed Login stays unauthenticated without automatic reconnect or fallback',
    (tester) async {
      final b = NetworkBridge()..failLogin = true;
      final s = Session(b);
      await s.run('open');
      await s.run('login');
      await tester.pump(const Duration(seconds: 1));
      expect(s.connection, 'Development network account / not authenticated');
      expect(b.operations, [
        'open',
        'history',
        'status',
        'pending',
        'login',
        'history',
      ]);
      b.failLogin = false;
      await s.run('login');
      expect(s.connection, 'Development network account / authenticated');
      await s.run('close');
      await tester.pump(const Duration(seconds: 1));
      expect(b.operations.last, 'close');
      s.dispose();
    },
  );
}
