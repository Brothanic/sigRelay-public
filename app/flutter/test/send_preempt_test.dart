import 'dart:async';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/network_session.dart';
import 'package:sigrelay_memory/session.dart';

import 'support/poll_bridge.dart' show PollBridge, admitted, idle;

void main() {
  testWidgets(
    'one captured send follows the entire fetch before another poll',
    (tester) async {
      final b = PollBridge()..next = Completer<NativeReply>();
      final s = NetworkSession(b);
      await s.run('login');
      await tester.pump(Session.pollInterval);
      expect(b.operations, ['login', 'fetch']);
      await s.run('send', 'first synthetic text');
      expect(
        s.manualSendStatus,
        contains('Sending after the current check...'),
      );
      await s.run('send', 'second synthetic text');
      expect(
        s.manualSendStatus,
        contains('Already sending; nothing more queued'),
      );
      expect(b.sent, isEmpty);
      expect(s.admittedManualSends, 0);
      b.fetch.complete(
        const NativeReply(0, NativeEvent(3, 0, 'received', 9, 1, 1)),
      );
      await tester.pump();
      expect(b.operations, ['login', 'fetch', 'next']);
      expect(b.sent, isEmpty);
      b.next!.complete(idle);
      await tester.pump();
      expect(b.operations, ['login', 'fetch', 'next', 'send']);
      expect(b.sent, ['first synthetic text']);
      expect(s.messages, ['received']);
      expect(s.manualSendStatus, contains('Sending; awaiting admission.'));
      await s.run('send', 'third synthetic text');
      await tester.pump(const Duration(seconds: 1));
      expect(b.operations.where((op) => op == 'fetch').length, 1);
      expect(b.sent.length, 1);
      expect(s.admittedManualSends, 0);
      b.send.complete(admitted);
      await tester.pump();
      expect(s.admittedManualSends, 1);
      expect(s.manualSendStatus, contains('Admitted by relay'));
      expect(b.maxActive, 1);
      // Polling restarts only after admission completes.
      await tester.pump(Session.pollInterval);
      expect(b.operations.where((op) => op == 'fetch').length, 2);
      expect(b.sent.length, 1);
      s.dispose();
    },
  );

  for (final action in ['close', 'inactive', 'pause', 'detach', 'dispose']) {
    testWidgets('pending send is dropped on $action and never replayed', (
      tester,
    ) async {
      final b = PollBridge();
      final s = NetworkSession(b);
      await s.run('login');
      final checking = s.run('fetch');
      await s.run('send', 'synthetic');
      if (action == 'close') await s.run('close');
      if (action == 'inactive') s.pausePolling();
      if (action == 'pause' || action == 'detach') await s.suspend();
      if (action == 'dispose') s.dispose();
      if (action != 'dispose') {
        expect(
          s.manualSendStatus,
          contains(
            action == 'close'
                ? 'Closing after the current check'
                : 'Pending send dropped',
          ),
        );
      }
      // Resume before the old fetch completes must not restore its pending send.
      if (action != 'dispose') s.resume();
      b.fetch.complete(idle);
      await checking;
      await tester.pump(const Duration(seconds: 1));
      expect(b.sent, isEmpty);
      expect(s.admittedManualSends, 0);
      if (action != 'dispose') s.dispose();
    });
  }

  for (final failure in ['status', 'throw', 'next', 'unauthenticated', 'cap']) {
    testWidgets('pending send is dropped on fetch $failure', (tester) async {
      final b = PollBridge();
      final s = NetworkSession(b);
      await s.run('login');
      final checking = s.run('fetch');
      await s.run('send', 'synthetic');
      if (failure == 'throw') {
        b.fetch.completeError(StateError('synthetic failure'));
      } else if (failure == 'status') {
        b.fetch.complete(const NativeReply(9));
      } else if (failure == 'unauthenticated') {
        b.fetch.complete(const NativeReply(0, NativeEvent(5, 0, '', 8)));
      } else {
        b.next = Completer<NativeReply>();
        b.fetch.complete(
          const NativeReply(0, NativeEvent(3, 0, 'row', 9, 1, 1)),
        );
        b.next!.complete(
          failure == 'next'
              ? const NativeReply(9)
              : const NativeReply(0, NativeEvent(3, 0, 'row', 9, 1, 1)),
        );
      }
      await checking;
      expect(s.manualSendStatus, contains('Pending send dropped'));
      expect(b.sent, isEmpty);
      expect(s.admittedManualSends, 0);
      await tester.pump(const Duration(seconds: 1));
      expect(b.sent, isEmpty);
      s.dispose();
    });
  }

  for (final outcome in [1, 2, 5]) {
    testWidgets('queued send counts only admitted outcome $outcome', (
      tester,
    ) async {
      final b = PollBridge();
      final s = NetworkSession(b);
      await s.run('login');
      final checking = s.run('fetch');
      await s.run('send', 'synthetic');
      b.fetch.complete(idle);
      await tester.pump();
      b.send.complete(NativeReply(0, NativeEvent(2, outcome, '', 9)));
      await checking;
      expect(b.sent.length, 1);
      expect(s.admittedManualSends, outcome == 2 ? 1 : 0);
      expect(
        s.manualSendStatus,
        contains(
          outcome == 2
              ? 'Admitted'
              : outcome == 5
              ? 'still pending'
              : 'unknown',
        ),
      );
      s.dispose();
    });
  }

  testWidgets('busy Login still refuses send without queueing', (tester) async {
    final b = PollBridge()..login = Completer<NativeReply>();
    final s = NetworkSession(b);
    final loggingIn = s.run('login');
    await s.run('send', 'synthetic');
    expect(s.manualSendStatus, contains('Busy, try again. Nothing queued.'));
    b.login!.complete(idle);
    await loggingIn;
    expect(b.sent, isEmpty);
    s.dispose();
  });

  testWidgets('default Session never queues behind fetch', (tester) async {
    final b = PollBridge();
    final s = Session(b, network: true);
    await s.run('login');
    final checking = s.run('fetch');
    await s.run('send', 'synthetic');
    b.fetch.complete(idle);
    await checking;
    expect(b.sent, isEmpty);
    expect(s.manualSendStatus, isEmpty);
    s.dispose();
  });
}
